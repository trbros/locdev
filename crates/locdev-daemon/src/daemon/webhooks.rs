//! Webhooks each site received: the proxy hands them over (from the site's
//! public address or from this computer), and they can be sent again, edited
//! or made up from a sample. Signing secrets are read from the site's own
//! environment when needed and never kept.

use std::collections::BTreeMap;
use std::sync::Arc;

use locdev_core::model::{ProcessRole, Project, now_ms};
use locdev_core::protocol::{Request, Response};
use locdev_core::webhooks::{
    SignatureCheck, SignatureState, WebhookDelivery, WebhookDetail, WebhookProvider, WebhookSecret,
    WebhookSettings, WebhookSite, WebhookSource, WebhookStatus, check_path,
};
use locdev_core::{AppError, ErrorCode};
use locdev_proxy::hooks::{self, Answer, HeaderMap, Inspector, Method, Received};
use locdev_webhooks::store::{Store, Webhook};
use locdev_webhooks::{event, header, samples, sign};
use tracing::warn;

use super::Daemon;

/// What the proxy talks to.
#[derive(Debug)]
struct Recorder(Arc<Store>);

fn delivery(at: u64, answer: Answer) -> WebhookDelivery {
    WebhookDelivery {
        at,
        replay: false,
        signed: false,
        status: answer.status,
        ms: answer.ms,
        error: answer.error,
        headers: answer.headers,
        body: String::from_utf8_lossy(&answer.body).into_owned(),
        truncated: answer.truncated,
    }
}

impl Inspector for Recorder {
    fn wants(&self, method: &Method, path: &str, headers: &HeaderMap, paths: &[String]) -> bool {
        if method == Method::OPTIONS || method == Method::HEAD {
            return false;
        }
        let path = path.split('?').next().unwrap_or(path);
        let path = check_path(path).unwrap_or_default();
        paths.contains(&path)
            || (method == Method::POST && event::provider(&hooks::plain(headers)).is_some())
    }

    fn received(&self, hook: Received<'_>) -> Option<String> {
        let mut headers = hooks::plain(hook.headers);
        // A browser's session on this computer isn't part of a webhook.
        headers.retain(|(name, _)| name != "cookie");
        let provider = event::provider(&headers).unwrap_or(WebhookProvider::Other);
        let (event, event_id) = event::describe(provider, &headers, hook.body);
        let at = now_ms();
        let kept = self.0.add(Webhook {
            id: String::new(),
            site: hook.site.to_string(),
            at,
            provider,
            event,
            event_id,
            method: hook.method.to_string(),
            path: hook.path.to_string(),
            headers,
            body: hook.body.to_vec(),
            source: if hook.tunnel {
                WebhookSource::Tunnel
            } else {
                WebhookSource::Local
            },
            of: None,
            deliveries: vec![delivery(at, Answer::default())],
        });
        kept.inspect_err(|error| warn!(%error, "webhook not kept"))
            .ok()
    }

    fn answered(&self, site: &str, id: &str, answer: Answer) {
        let started = self
            .0
            .get(site, id)
            .ok()
            .and_then(|hook| hook.deliveries.first().map(|d| d.at));
        // Deleted while the site was answering.
        let Some(at) = started else { return };
        if let Err(error) = self.0.deliver(site, id, delivery(at, answer)) {
            warn!(%error, "webhook answer not kept");
        }
    }
}

/// Shown as dots: they open something.
fn masked(name: &str) -> bool {
    matches!(
        name,
        "authorization" | "proxy-authorization" | "x-api-key" | "set-cookie"
    )
}

fn mask(headers: &mut [(String, String)]) {
    for (name, value) in headers {
        if masked(name) {
            *value = "••••••".into();
        }
    }
}

/// Name and value of the variables that may hold a provider's secret.
type Secrets = Vec<(String, String)>;

fn secrets_of(
    provider: WebhookProvider,
    settings: &WebhookSettings,
    env: &BTreeMap<String, String>,
) -> Secrets {
    let named = settings.secrets.get(&provider);
    let names: Vec<&str> = match named {
        Some(name) => vec![name.as_str()],
        None => sign::usual_variables(provider).to_vec(),
    };
    names
        .into_iter()
        .filter_map(|name| Some((name.to_string(), env.get(name)?.trim().to_string())))
        .filter(|(_, value)| !value.is_empty())
        .collect()
}

fn checked(hook: &Webhook, secrets: &Secrets) -> SignatureCheck {
    let check = |secret| sign::check(hook.provider, &hook.path, &hook.headers, &hook.body, secret);
    let valid = secrets
        .iter()
        .find(|(_, secret)| check(Some(secret)) == SignatureState::Valid);
    let used = valid.or(secrets.first());
    let state = check(used.map(|(_, secret)| secret.as_str()));
    SignatureCheck {
        variable: used
            .filter(|_| matches!(state, SignatureState::Valid | SignatureState::Invalid))
            .map(|(name, _)| name.clone()),
        state,
    }
}

/// `/hook?a=1`: a path of the site, never another address.
fn target(path: &str) -> Result<String, AppError> {
    let path = path.trim();
    let ok = path.starts_with('/')
        && path.len() <= 4000
        && path.bytes().all(|b| b.is_ascii_graphic())
        && !path.contains('#');
    ok.then(|| path.to_string())
        .ok_or_else(|| AppError::invalid(format!("'{path}' isn't a path of the site (/webhook)")))
}

impl Daemon {
    /// Opens the store and lets the proxy fill it.
    pub fn start_webhooks(&self) {
        match Store::open(&self.paths.data_dir.join("webhooks")) {
            Ok(store) => {
                let store = Arc::new(store);
                let _ = self.webhooks.set(store.clone());
                let _ = self.routes.inspector.set(Arc::new(Recorder(store)));
            }
            Err(error) => warn!(%error, "webhooks won't be kept"),
        }
    }

    fn webhook_store(&self) -> Result<Arc<Store>, AppError> {
        self.webhooks
            .get()
            .cloned()
            .ok_or_else(|| AppError::internal("webhooks aren't available: see the daemon's log"))
    }

    pub(super) fn webhooks_forget(&self, site: &str) {
        if let Some(store) = self.webhooks.get()
            && let Err(error) = store.remove(site, None)
        {
            warn!(site, %error, "webhooks not removed");
        }
    }

    /// The variables the site's code sees.
    fn site_env(&self, project: &Project) -> BTreeMap<String, String> {
        let resolved = self.env_resolve(project, ProcessRole::Main).resolution;
        let shared = resolved.env.into_iter().collect();
        locdev_db::detect::project_env(&project.path, &shared)
    }

    async fn webhook_status(&self) -> Result<WebhookStatus, AppError> {
        let store = self.webhook_store()?;
        let projects: Vec<Project> = self.registry.lock().await.all().to_vec();
        let mut sites = Vec::new();
        for project in projects.iter().filter(|p| p.port.is_some()) {
            let env = self.site_env(project);
            let settings = project.webhooks.clone();
            let secrets = WebhookProvider::ALL
                .into_iter()
                .filter_map(|provider| {
                    let found = secrets_of(provider, &settings, &env).into_iter().next();
                    let named = settings.secrets.get(&provider).cloned();
                    Some(WebhookSecret {
                        provider,
                        found: found.is_some(),
                        variable: found.map(|(name, _)| name).or(named)?,
                    })
                })
                .collect();
            let list = store.list(&project.name);
            let mut paths = BTreeMap::new();
            for hook in &list {
                let path = hook.path.split('?').next().unwrap_or("/").to_string();
                paths.entry(hook.provider).or_insert(path);
            }
            let tunnel = self.tunnel_view(&project.name).await;
            sites.push(WebhookSite {
                name: project.name.clone(),
                url: self.urls(&project.name).0.unwrap_or_default(),
                running: self
                    .supervisor
                    .is_active(&ProcessRole::Main.id(&project.name)),
                settings,
                secrets,
                count: list.len(),
                paths,
                public_blocked: tunnel.as_ref().is_some_and(|t| !t.allowed.is_empty()),
                public_url: tunnel.and_then(|t| t.url),
            });
        }
        Ok(WebhookStatus {
            sites,
            samples: samples::all(now_ms() / 1000),
        })
    }

    fn webhook_detail(&self, project: &Project, mut hook: Webhook) -> WebhookDetail {
        let env = self.site_env(project);
        let secrets = secrets_of(hook.provider, &project.webhooks, &env);
        let signature = checked(&hook, &secrets);
        let summary = hook.summary();
        mask(&mut hook.headers);
        hook.deliveries.reverse();
        for delivery in &mut hook.deliveries {
            mask(&mut delivery.headers);
        }
        WebhookDetail {
            summary,
            event_id: hook.event_id,
            of: hook.of,
            headers: hook.headers,
            body: String::from_utf8(hook.body).ok(),
            signature,
            deliveries: hook.deliveries,
        }
    }

    /// Sends a kept webhook to the site, signed as if it were new unless
    /// `original`, and notes the answer.
    async fn webhook_deliver(
        &self,
        project: &Project,
        id: &str,
        original: bool,
        replay: bool,
    ) -> Result<WebhookDetail, AppError> {
        let store = self.webhook_store()?;
        let hook = store.get(&project.name, id)?;
        let port = project
            .port
            .ok_or_else(|| AppError::invalid(format!("{} has no port", project.name)))?;
        let env = self.site_env(project);
        let mut secrets = secrets_of(hook.provider, &project.webhooks, &env);
        // The one that made the first signature, when several could.
        if let Some(name) = checked(&hook, &secrets).variable {
            secrets.sort_by_key(|(variable, _)| *variable != name);
        }
        let at = now_ms();
        let mut headers = hook.headers.clone();
        let signed = !original
            && secrets.iter().any(|(_, secret)| {
                sign::sign(
                    hook.provider,
                    &hook.path,
                    &mut headers,
                    &hook.body,
                    secret,
                    at / 1000,
                )
            });
        let answer = hooks::deliver(
            port,
            &project.domain,
            &hook.method,
            &hook.path,
            &headers,
            hook.body,
        )
        .await;
        store.deliver(
            &project.name,
            id,
            WebhookDelivery {
                replay,
                signed,
                ..delivery(at, answer)
            },
        )?;
        Ok(self.webhook_detail(project, store.get(&project.name, id)?))
    }

    async fn webhook_replay(
        &self,
        site: &str,
        id: &str,
        path: Option<String>,
        body: Option<String>,
        original: bool,
    ) -> Result<WebhookDetail, AppError> {
        let project = self.project(site).await?;
        let store = self.webhook_store()?;
        let hook = store.get(site, id)?;
        let path = path.map(|p| target(&p)).transpose()?;
        let path = path.filter(|p| *p != hook.path);
        let body = body.map(String::into_bytes).filter(|b| *b != hook.body);
        if path.is_none() && body.is_none() {
            return self.webhook_deliver(&project, id, original, true).await;
        }
        // The one that arrived stays as it was; this is another.
        let body = body.unwrap_or(hook.body);
        check_size(&body)?;
        let (event, event_id) = event::describe(hook.provider, &hook.headers, &body);
        let id = store.add(Webhook {
            at: now_ms(),
            path: path.unwrap_or(hook.path),
            event,
            event_id,
            body,
            source: WebhookSource::Edited,
            of: Some(hook.id.clone()),
            deliveries: Vec::new(),
            ..hook
        })?;
        self.webhook_deliver(&project, &id, original, false).await
    }

    async fn webhook_send(
        &self,
        site: &str,
        provider: WebhookProvider,
        name: &str,
        path: &str,
        body: String,
    ) -> Result<WebhookDetail, AppError> {
        let project = self.project(site).await?;
        let body = body.into_bytes();
        check_size(&body)?;
        let path = samples::path(provider, &target(path)?, &body);
        let at = now_ms();
        let mut headers = samples::headers(provider, name, &format!("locdev-{at}"), &body);
        if project.secure {
            headers.push(("x-forwarded-proto".into(), "https".into()));
            headers.push(("x-forwarded-host".into(), project.domain.clone()));
        }
        let (event, event_id) = event::describe(provider, &headers, &body);
        // Kept signed, so that it's shown and recognized as the service's.
        let env = self.site_env(&project);
        for (_, secret) in secrets_of(provider, &project.webhooks, &env) {
            if sign::sign(provider, &path, &mut headers, &body, &secret, at / 1000) {
                break;
            }
        }
        debug_assert!(header(&headers, "content-type").is_some());
        let id = self.webhook_store()?.add(Webhook {
            id: String::new(),
            site: site.to_string(),
            at,
            provider,
            event: event.or_else(|| Some(name.to_string()).filter(|n| !n.is_empty())),
            event_id,
            method: "POST".into(),
            path,
            headers,
            body,
            source: WebhookSource::Sample,
            of: None,
            deliveries: Vec::new(),
        })?;
        self.webhook_deliver(&project, &id, false, false).await
    }

    async fn webhook_settings(
        &self,
        site: &str,
        settings: WebhookSettings,
    ) -> Result<(), AppError> {
        let mut paths = Vec::new();
        for path in &settings.paths {
            let path = check_path(path).ok_or_else(|| {
                AppError::invalid(format!("'{path}' isn't a path of the site (/webhook)"))
            })?;
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
        for name in settings.secrets.values() {
            let ok = !name.is_empty()
                && !name.starts_with(|c: char| c.is_ascii_digit())
                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
            // Someone may paste the secret itself: don't repeat it.
            if !ok {
                return Err(AppError::invalid(
                    "give the variable's name (STRIPE_WEBHOOK_SECRET), not the secret",
                ));
            }
        }
        let mut registry = self.registry.lock().await;
        registry.get_mut(site)?.webhooks = WebhookSettings { paths, ..settings };
        self.commit(&registry)
    }

    pub(super) async fn webhook_request(&self, request: Request) -> Result<Response, AppError> {
        Ok(match request {
            Request::WebhookStatus => Response::WebhookStatus(self.webhook_status().await?),
            Request::WebhookList { site } => {
                self.project(&site).await?;
                Response::Webhooks {
                    webhooks: self.webhook_store()?.list(&site),
                }
            }
            Request::WebhookGet { site, id } => {
                let project = self.project(&site).await?;
                let hook = self.webhook_store()?.get(&site, &id)?;
                Response::Webhook(self.webhook_detail(&project, hook))
            }
            Request::WebhookReplay {
                site,
                id,
                path,
                body,
                original,
            } => Response::Webhook(
                self.webhook_replay(&site, &id, path, body, original)
                    .await?,
            ),
            Request::WebhookSend {
                site,
                provider,
                event,
                path,
                body,
            } => Response::Webhook(
                self.webhook_send(&site, provider, &event, &path, body)
                    .await?,
            ),
            Request::WebhookSettings { site, settings } => {
                self.webhook_settings(&site, settings).await?;
                Response::WebhookStatus(self.webhook_status().await?)
            }
            Request::WebhookClear { site, id } => {
                self.project(&site).await?;
                let store = self.webhook_store()?;
                store.remove(&site, id.as_deref())?;
                Response::Webhooks {
                    webhooks: store.list(&site),
                }
            }
            _ => return Err(AppError::internal("not a webhook request")),
        })
    }
}

fn check_size(body: &[u8]) -> Result<(), AppError> {
    if body.len() > hooks::MAX_BODY {
        return Err(AppError::new(
            ErrorCode::InvalidInput,
            "the body is bigger than 1 MB",
        ));
    }
    Ok(())
}
