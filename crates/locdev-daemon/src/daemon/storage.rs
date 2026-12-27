//! File storage: LocDev's S3-compatible server on loopback, the accounts at
//! real services (keys in the vault), what each site's processes get, and
//! the site's files. The project's files change only through the reviewed
//! `setup` plan.

use std::collections::{BTreeSet, HashMap};
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use base64::Engine;
use locdev_core::model::{ProcessRole, Project, ProjectKind};
use locdev_core::packages::Registry;
use locdev_core::protocol::{Request, Response};
use locdev_core::storage::{
    StorageConnection, StorageProvider, StorageSettings, StorageSite, StorageStatus, check_bucket,
    default_bucket,
};
use locdev_core::{AppError, ErrorCode};
use locdev_storage::client::Client;
use locdev_storage::server::{Account, Accounts, LOCAL_KEY, Server, local_keys};
use locdev_storage::store::Store;
use locdev_storage::{kit, provider};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use super::Daemon;

/// What fits in one answer to the app, with room for base64.
const PREVIEW: u64 = 5 * 1024 * 1024;
/// SigV4's limit for a signed link.
const WEEK: u64 = 7 * 24 * 3600;

pub struct StorageState {
    file: PathBuf,
    connections: Mutex<Vec<StorageConnection>>,
    root: OnceLock<Vec<u8>>,
    server: OnceLock<Arc<Server>>,
    listening: Mutex<(Option<u16>, Option<String>)>,
    /// What each running site started with.
    applied: Mutex<HashMap<String, Vec<(String, String)>>>,
}

#[derive(Default, Serialize, Deserialize)]
struct File {
    #[serde(default)]
    connections: Vec<StorageConnection>,
}

/// Any site may have keys; what they open is decided by the bucket's owner.
struct Sites(Vec<u8>);

impl Accounts for Sites {
    fn find(&self, access_key: &str) -> Option<Account> {
        let site = access_key.strip_prefix(LOCAL_KEY)?;
        Some(Account {
            site: site.into(),
            secret: local_keys(&self.0, site).1,
        })
    }
}

fn private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    crate::fsutil::write_atomic(path, bytes).map_err(|e| std::io::Error::other(e.message))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

/// The random value LocDev's own keys come from, made on the first start.
fn root_key(path: &Path) -> std::io::Result<Vec<u8>> {
    match std::fs::read(path) {
        Ok(key) if key.len() == 32 => return Ok(key),
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let key = locdev_storage::server::random_key()?;
    private(path, &key)?;
    Ok(key)
}

impl StorageState {
    pub fn load(config_dir: &Path) -> Result<Self, String> {
        let file = config_dir.join("storage.toml");
        let saved: File = match std::fs::read_to_string(&file) {
            Ok(text) => toml::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => File::default(),
            Err(e) => return Err(format!("{}: {e}", file.display())),
        };
        Ok(Self {
            file,
            connections: Mutex::new(saved.connections),
            root: OnceLock::new(),
            server: OnceLock::new(),
            listening: Mutex::default(),
            applied: Mutex::default(),
        })
    }

    fn save(&self, connections: Vec<StorageConnection>) -> Result<(), AppError> {
        let file = File { connections };
        let text = toml::to_string_pretty(&file).map_err(|e| AppError::internal(e.to_string()))?;
        let header = "# Accounts at storage services (managed by LocDev).\n# The secret keys are not here: they are encrypted in the LocDev vault.\n\n";
        crate::fsutil::write_atomic(&self.file, format!("{header}{text}").as_bytes())?;
        *self.connections.lock().unwrap() = file.connections;
        Ok(())
    }

    fn connection(&self, id: &str) -> Option<StorageConnection> {
        let connections = self.connections.lock().unwrap();
        connections.iter().find(|c| c.id == id).cloned()
    }

    fn port(&self) -> Result<u16, String> {
        let (port, error) = self.listening.lock().unwrap().clone();
        port.ok_or_else(|| {
            let why = error.unwrap_or_else(|| "it is off in config.toml".into());
            format!("LocDev's storage server isn't running: {why}")
        })
    }
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, AppError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| AppError::internal(e.to_string()))?
        .map_err(|e| AppError::new(ErrorCode::Remote, e))
}

fn vault_id(connection: &str) -> String {
    format!("storage/{connection}")
}

fn conflict(message: impl Into<String>) -> AppError {
    AppError::new(ErrorCode::Conflict, message)
}

fn check_key(key: &str) -> Result<(), AppError> {
    let ok = !key.is_empty()
        && key.len() <= 1024
        && !key.starts_with('/')
        && !key.chars().any(char::is_control)
        && key.split('/').all(|part| part != "." && part != "..");
    ok.then_some(())
        .ok_or_else(|| AppError::invalid(format!("`{key}` isn't a file name LocDev can use")))
}

/// The packages the project has, by their registry's rules.
fn declared(root: &Path) -> impl Fn(Registry) -> Vec<String> + '_ {
    move |registry| {
        locdev_deps::add::declared(root, registry)
            .iter()
            .map(|name| match registry {
                Registry::Pypi => locdev_deps::add::normal(name),
                _ => name.clone(),
            })
            .collect()
    }
}

impl Daemon {
    /// Binds the storage server (the configured port or the next nine).
    pub async fn start_storage(&self) {
        let state = &self.storage;
        let config = self.config.storage;
        if !config.enabled {
            return;
        }
        let dir = self.paths.data_dir.join("storage");
        let fail = |error: String| state.listening.lock().unwrap().1 = Some(error);
        let opened = Store::open(&dir.join("buckets"))
            .and_then(|store| Ok((store, root_key(&dir.join("root.key"))?)));
        let (store, root) = match opened {
            Ok(opened) => opened,
            Err(error) => return fail(format!("{}: {error}", dir.display())),
        };
        let ports = match config.port {
            0 => 0..=0,
            port => port..=port.saturating_add(9),
        };
        let mut last = "no port to listen on".to_string();
        for port in ports {
            let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
            match tokio::net::TcpListener::bind(address).await {
                Ok(listener) => {
                    let port = listener.local_addr().map_or(port, |a| a.port());
                    let server = Arc::new(Server::new(store, Box::new(Sites(root.clone()))));
                    let _ = state.root.set(root);
                    let _ = state.server.set(server.clone());
                    state.listening.lock().unwrap().0 = Some(port);
                    info!(port, "storage server listening");
                    tokio::spawn(server.serve(listener));
                    return;
                }
                Err(error) => last = format!("{address}: {error}"),
            }
        }
        fail(last);
    }

    /// A client with a site's account, and the connection when it's a real one.
    fn storage_client(
        &self,
        site: &str,
        settings: &StorageSettings,
    ) -> Result<(Client, Option<StorageConnection>), String> {
        let state = &self.storage;
        let Some(id) = &settings.connection else {
            let port = state.port()?;
            let root = state.root.get().ok_or("the storage server has no key")?;
            let (key, secret) = local_keys(root, site);
            return Ok((provider::local(port, &key, &secret), None));
        };
        let connection = state
            .connection(id)
            .ok_or_else(|| format!("there is no storage account named {id}"))?;
        Ok((self.connection_client(&connection)?, Some(connection)))
    }

    fn connection_client(&self, connection: &StorageConnection) -> Result<Client, String> {
        let id = &connection.id;
        let secret = self
            .env_store()
            .vault
            .get(&vault_id(id))
            .map_err(|e| format!("the vault didn't open: {}", e.0))?
            .ok_or_else(|| format!("the secret key of {id} isn't in the vault; save it again"))?;
        Ok(provider::client(connection, &secret))
    }

    fn storage_vars(&self, project: &Project) -> Result<Vec<(String, String)>, String> {
        let Some(settings) = &project.storage else {
            return Ok(Vec::new());
        };
        let (client, connection) = self.storage_client(&project.name, settings)?;
        let laravel = self.stack_of(project).kind == ProjectKind::Laravel;
        Ok(provider::env(
            connection.as_ref(),
            &client,
            &settings.bucket,
            laravel,
        ))
    }

    /// What every process of the site gets.
    pub(super) fn storage_env(&self, project: &Project) -> Vec<(String, String)> {
        self.storage_vars(project).unwrap_or_else(|error| {
            warn!(site = %project.name, %error, "the site starts without its storage settings");
            Vec::new()
        })
    }

    /// The main process is starting: remembers what it gets.
    pub(super) fn storage_applied(&self, project: &Project) {
        let env = self.storage_vars(project).unwrap_or_default();
        let mut applied = self.storage.applied.lock().unwrap();
        applied.insert(project.name.clone(), env);
    }

    /// The site is gone; its files stay until the user deletes them.
    pub(super) fn storage_forget(&self, name: &str) {
        self.storage.applied.lock().unwrap().remove(name);
    }

    fn storage_site(&self, project: &Project) -> StorageSite {
        let vars = self.storage_vars(project);
        let own = Self::project_env_values(project);
        let running = self
            .supervisor
            .is_active(&ProcessRole::Main.id(&project.name));
        let applied = self.storage.applied.lock().unwrap();
        let applied = applied.get(&project.name).cloned().unwrap_or_default();
        let real = project
            .storage
            .as_ref()
            .is_some_and(|s| s.connection.is_some());
        let (env, error) = match vars {
            Ok(env) => (env, None),
            Err(error) => (Vec::new(), Some(error)),
        };
        StorageSite {
            name: project.name.clone(),
            settings: project.storage.clone(),
            default_bucket: default_bucket(&project.name),
            replaces: env
                .iter()
                .filter(|(k, v)| own.get(k).is_some_and(|o| !o.is_empty() && o != v))
                .map(|(k, _)| k.clone())
                .collect(),
            error,
            restart_needed: running && applied != env,
            env: provider::shown(env, real),
        }
    }

    async fn storage_status(&self) -> StorageStatus {
        let projects = self.registry.lock().await.all().to_vec();
        let (port, error) = self.storage.listening.lock().unwrap().clone();
        // Out of the literal below: a guard made in it lives until its end,
        // and each site takes this lock again.
        let connections = self.storage.connections.lock().unwrap().clone();
        StorageStatus {
            port,
            error,
            connections,
            providers: StorageProvider::ALL
                .into_iter()
                .map(provider::info)
                .collect(),
            sites: projects.iter().map(|p| self.storage_site(p)).collect(),
        }
    }

    /// The client and the bucket of a site that has its storage on.
    async fn site_bucket(&self, name: &str) -> Result<(Client, String), AppError> {
        let project = self.project(name).await?;
        let settings = project.storage.as_ref().ok_or_else(|| {
            conflict(format!(
                "{name} has no storage yet; choose where its files go first"
            ))
        })?;
        let (client, connection) = self.storage_client(name, settings).map_err(conflict)?;
        if connection.is_some() {
            self.needs_network()?;
        }
        Ok((client, settings.bucket.clone()))
    }

    fn storage_connect(
        &self,
        connection: StorageConnection,
        secret: Option<String>,
    ) -> Result<(), AppError> {
        let connection = provider::check(connection).map_err(AppError::invalid)?;
        let id = vault_id(&connection.id);
        let store = self.env_store();
        let vault = |e: locdev_env::vault::VaultError| conflict(format!("the vault: {}", e.0));
        match secret.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(secret) if secret.chars().any(|c| c.is_control() || c.is_whitespace()) => {
                return Err(AppError::invalid(
                    "the secret key has characters it can't have",
                ));
            }
            Some(secret) => store.vault.set(&id, secret).map_err(vault)?,
            None if store.vault.get(&id).map_err(vault)?.is_none() => {
                return Err(AppError::invalid("the secret key is missing"));
            }
            None => {}
        }
        drop(store);
        let mut connections = self.storage.connections.lock().unwrap().clone();
        match connections.iter_mut().find(|c| c.id == connection.id) {
            Some(saved) => *saved = connection,
            None => connections.push(connection),
        }
        self.storage.save(connections)
    }

    async fn storage_disconnect(&self, id: &str) -> Result<(), AppError> {
        let users: Vec<String> = self
            .registry
            .lock()
            .await
            .all()
            .iter()
            .filter(|p| {
                p.storage
                    .as_ref()
                    .is_some_and(|s| s.connection.as_deref() == Some(id))
            })
            .map(|p| p.name.clone())
            .collect();
        if !users.is_empty() {
            return Err(conflict(format!(
                "{id} is used by {}; choose another storage for it first",
                users.join(", ")
            )));
        }
        let mut connections = self.storage.connections.lock().unwrap().clone();
        let before = connections.len();
        connections.retain(|c| c.id != id);
        if connections.len() == before {
            return Err(AppError::not_found(format!(
                "there is no storage account named {id}"
            )));
        }
        self.env_store()
            .vault
            .remove(&vault_id(id))
            .map_err(|e| conflict(format!("the vault: {}", e.0)))?;
        self.storage.save(connections)
    }

    async fn storage_use(
        &self,
        name: &str,
        settings: Option<StorageSettings>,
    ) -> Result<(), AppError> {
        self.project(name).await?;
        if let Some(settings) = &settings {
            check_bucket(&settings.bucket).map_err(AppError::invalid)?;
            self.storage_client(name, settings).map_err(conflict)?;
            // Real buckets are made by the user, at the service.
            if settings.connection.is_none()
                && let Some(server) = self.storage.server.get()
            {
                let bucket = &settings.bucket;
                let made = server.store.create(bucket, name);
                made.map_err(|e| AppError::new(ErrorCode::Io, format!("{bucket}: {e}")))?;
                match server.store.owner(bucket) {
                    Some(owner) if owner != name => {
                        return Err(conflict(format!("the bucket {bucket} belongs to {owner}")));
                    }
                    _ => {}
                }
            }
        }
        let mut registry = self.registry.lock().await;
        registry.get_mut(name)?.storage = settings;
        self.commit(&registry)?;
        info!(site = %name, "storage changed");
        Ok(())
    }

    pub(super) async fn storage_request(&self, request: Request) -> Result<Response, AppError> {
        match request {
            Request::StorageStatus => {}
            Request::StorageConnect { connection, secret } => {
                self.storage_connect(connection, secret)?;
            }
            Request::StorageDisconnect { id } => self.storage_disconnect(&id).await?,
            Request::StorageUse { name, settings } => self.storage_use(&name, settings).await?,
            Request::StorageTest { id, bucket } => {
                self.needs_network()?;
                check_bucket(&bucket).map_err(AppError::invalid)?;
                let connection = self.storage.connection(&id).ok_or_else(|| {
                    AppError::not_found(format!("there is no storage account named {id}"))
                })?;
                let client = self.connection_client(&connection).map_err(conflict)?;
                blocking(move || client.list(&bucket, "", None, 1)).await?;
                return Ok(Response::Ok);
            }
            Request::StorageFiles { name, prefix, next } => {
                let (client, bucket) = self.site_bucket(&name).await?;
                let page =
                    blocking(move || client.list(&bucket, &prefix, next.as_deref(), 200)).await?;
                return Ok(Response::StorageFiles(page));
            }
            Request::StorageRead { name, key } => {
                let (client, bucket) = self.site_bucket(&name).await?;
                let content = blocking(move || client.read(&bucket, &key, PREVIEW)).await?;
                return Ok(Response::StorageContent {
                    content_type: content.content_type,
                    base64: base64::engine::general_purpose::STANDARD.encode(&content.bytes),
                    truncated: content.truncated,
                });
            }
            Request::StorageUpload { name, key, path } => {
                check_key(&key)?;
                if !path.is_absolute() || !path.is_file() {
                    return Err(AppError::invalid(format!(
                        "{} isn't a file",
                        path.display()
                    )));
                }
                let (client, bucket) = self.site_bucket(&name).await?;
                let kind = locdev_proxy::files::mime(&path);
                blocking(move || client.upload(&bucket, &key, &path, kind)).await?;
                return Ok(Response::Ok);
            }
            Request::StorageDelete { name, keys } => {
                let (client, bucket) = self.site_bucket(&name).await?;
                let unique: BTreeSet<String> = keys.into_iter().collect();
                info!(site = %name, files = unique.len(), "deleting stored files");
                blocking(move || {
                    unique
                        .iter()
                        .try_for_each(|key| client.delete(&bucket, key))
                })
                .await?;
                return Ok(Response::Ok);
            }
            Request::StorageLink {
                name,
                key,
                expires,
                download,
            } => {
                if !(1..=WEEK).contains(&expires) {
                    return Err(AppError::invalid("a link lasts from 1 second to 7 days"));
                }
                let (client, bucket) = self.site_bucket(&name).await?;
                let url = client.url(&bucket, &key, expires, download);
                return Ok(Response::StorageLink { url });
            }
            Request::StorageRequests { name } => {
                self.project(&name).await?;
                let server = self.storage.server.get();
                let requests = server.map_or_else(Vec::new, |s| s.requests(Some(&name)));
                return Ok(Response::StorageRequests { requests });
            }
            Request::StorageSetup { name } => {
                let project = self.project(&name).await?;
                let stack = self.stack_of(&project);
                let plan = tokio::task::spawn_blocking(move || {
                    kit::plan(&project.path, &stack, declared(&project.path))
                });
                let plan = plan.await.map_err(|e| AppError::internal(e.to_string()))?;
                return Ok(Response::StorageSetup(plan.map_err(conflict)?));
            }
            Request::StorageSetupApply { name, hash } => {
                let project = self.project(&name).await?;
                let stack = self.stack_of(&project);
                let plan = tokio::task::spawn_blocking(move || {
                    kit::apply(&project.path, &stack, declared(&project.path), &hash)
                });
                let plan = plan.await.map_err(|e| AppError::internal(e.to_string()))?;
                info!(site = %name, "storage code written");
                return Ok(Response::StorageSetup(plan.map_err(conflict)?));
            }
            _ => unreachable!("not a storage request"),
        }
        Ok(Response::StorageStatus(self.storage_status().await))
    }
}
