//! The webhooks each site received, one file each, readable only by the user
//! (they carry customers' data). The list is in memory; bodies are read when
//! asked for.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use locdev_core::webhooks::{WebhookDelivery, WebhookProvider, WebhookSource, WebhookSummary};
use serde::{Deserialize, Serialize};

use crate::Headers;

/// The oldest of a site go first beyond this.
pub const KEEP: usize = 200;
/// Deliveries kept of one webhook: the first and the newest ones.
const DELIVERIES: usize = 20;

/// A webhook as it arrived: the body's exact bytes, which are what was signed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Webhook {
    pub id: String,
    pub site: String,
    pub at: u64,
    pub provider: WebhookProvider,
    #[serde(default)]
    pub event: Option<String>,
    #[serde(default)]
    pub event_id: Option<String>,
    pub method: String,
    pub path: String,
    pub headers: Headers,
    #[serde(with = "bytes")]
    pub body: Vec<u8>,
    pub source: WebhookSource,
    #[serde(default)]
    pub of: Option<String>,
    /// Oldest first.
    #[serde(default)]
    pub deliveries: Vec<WebhookDelivery>,
}

mod bytes {
    use super::*;

    pub fn serialize<S: serde::Serializer>(v: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&BASE64.encode(v))
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        let text = String::deserialize(d)?;
        BASE64.decode(text).map_err(serde::de::Error::custom)
    }
}

impl Webhook {
    pub fn summary(&self) -> WebhookSummary {
        let last = self.deliveries.last();
        WebhookSummary {
            id: self.id.clone(),
            site: self.site.clone(),
            at: self.at,
            provider: self.provider,
            event: self.event.clone(),
            method: self.method.clone(),
            path: self.path.clone(),
            size: self.body.len() as u64,
            source: self.source,
            deliveries: self.deliveries.len(),
            status: last.and_then(|d| d.status),
            error: last.and_then(|d| d.error.clone()),
        }
    }
}

type Index = BTreeMap<String, BTreeMap<String, WebhookSummary>>;

#[derive(Debug)]
pub struct Store {
    dir: PathBuf,
    /// By site, then by id (in the order they arrived).
    index: Mutex<Index>,
}

/// Site names are checked when a site is added; this is the last line.
fn plain(name: &str) -> bool {
    let ok = |b: u8| b.is_ascii_alphanumeric() || b"-_.".contains(&b);
    !name.is_empty() && !name.starts_with('.') && name.bytes().all(ok)
}

fn refused(name: &str) -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!("there is no webhook {name}"),
    )
}

fn private_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

impl Store {
    pub fn open(dir: &Path) -> std::io::Result<Self> {
        private_dir(dir)?;
        let mut index = Index::new();
        for site in std::fs::read_dir(dir)?.flatten() {
            let name = site.file_name().to_string_lossy().into_owned();
            let files = std::fs::read_dir(site.path()).into_iter().flatten();
            for file in files.flatten() {
                // A file cut short by a crash is skipped, not fatal.
                if let Ok(bytes) = std::fs::read(file.path())
                    && let Ok(hook) = serde_json::from_slice::<Webhook>(&bytes)
                    && hook.site == name
                    && file.file_name().to_string_lossy() == format!("{}.json", hook.id)
                {
                    let hooks = index.entry(name.clone()).or_default();
                    hooks.insert(hook.id.clone(), hook.summary());
                }
            }
        }
        Ok(Self {
            dir: dir.to_path_buf(),
            index: Mutex::new(index),
        })
    }

    fn file(&self, site: &str, id: &str) -> std::io::Result<PathBuf> {
        if !plain(site) || !plain(id) {
            return Err(refused(id));
        }
        Ok(self.dir.join(site).join(format!("{id}.json")))
    }

    fn write(&self, hook: &Webhook) -> std::io::Result<()> {
        let file = self.file(&hook.site, &hook.id)?;
        let temporary = file.with_extension("tmp");
        std::fs::write(&temporary, serde_json::to_vec(hook)?)?;
        std::fs::rename(temporary, file)
    }

    /// Keeps `hook` under a new id, which it returns.
    pub fn add(&self, mut hook: Webhook) -> std::io::Result<String> {
        if !plain(&hook.site) {
            return Err(refused(&hook.site));
        }
        let mut index = self.index.lock().unwrap();
        let hooks = index.entry(hook.site.clone()).or_default();
        let mut n = hook.at;
        while hooks.contains_key(&format!("{n:013}")) {
            n += 1;
        }
        hook.id = format!("{n:013}");
        private_dir(&self.dir.join(&hook.site))?;
        self.write(&hook)?;
        hooks.insert(hook.id.clone(), hook.summary());
        while hooks.len() > KEEP
            && let Some((oldest, _)) = hooks.pop_first()
        {
            let _ = std::fs::remove_file(self.file(&hook.site, &oldest)?);
        }
        Ok(hook.id)
    }

    /// A new delivery, or how the one that started at `delivery.at` ended.
    pub fn deliver(&self, site: &str, id: &str, delivery: WebhookDelivery) -> std::io::Result<()> {
        // Held while the file changes: two answers may come together.
        let mut index = self.index.lock().unwrap();
        let mut hook = self.read(site, id)?;
        let open = hook
            .deliveries
            .iter_mut()
            .find(|d| d.at == delivery.at && d.status.is_none() && d.error.is_none());
        match open {
            Some(open) => *open = delivery,
            None => hook.deliveries.push(delivery),
        }
        if hook.deliveries.len() > DELIVERIES {
            hook.deliveries.remove(1);
        }
        self.write(&hook)?;
        if let Some(hooks) = index.get_mut(site) {
            hooks.insert(id.to_string(), hook.summary());
        }
        Ok(())
    }

    fn read(&self, site: &str, id: &str) -> std::io::Result<Webhook> {
        let bytes = std::fs::read(self.file(site, id)?)?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    pub fn get(&self, site: &str, id: &str) -> std::io::Result<Webhook> {
        self.read(site, id).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => refused(id),
            _ => e,
        })
    }

    /// Newest first.
    pub fn list(&self, site: &str) -> Vec<WebhookSummary> {
        let index = self.index.lock().unwrap();
        let hooks = index.get(site).into_iter().flat_map(BTreeMap::values);
        hooks.rev().cloned().collect()
    }

    /// Deletes one, or all of the site's.
    pub fn remove(&self, site: &str, id: Option<&str>) -> std::io::Result<()> {
        let mut index = self.index.lock().unwrap();
        match id {
            Some(id) => {
                std::fs::remove_file(self.file(site, id)?)?;
                if let Some(hooks) = index.get_mut(site) {
                    hooks.remove(id);
                }
            }
            None if plain(site) => {
                index.remove(site);
                match std::fs::remove_dir_all(self.dir.join(site)) {
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
                    _ => {}
                }
            }
            None => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hook(at: u64) -> Webhook {
        Webhook {
            id: String::new(),
            site: "shop".into(),
            at,
            provider: WebhookProvider::Stripe,
            event: Some("a".into()),
            event_id: None,
            method: "POST".into(),
            path: "/hook".into(),
            headers: vec![("a".into(), "b".into())],
            body: vec![0, 159, 255],
            source: WebhookSource::Tunnel,
            of: None,
            deliveries: Vec::new(),
        }
    }

    fn delivery(at: u64, status: Option<u16>) -> WebhookDelivery {
        WebhookDelivery {
            at,
            replay: false,
            signed: false,
            status,
            ms: 1,
            error: None,
            headers: Vec::new(),
            body: String::new(),
            truncated: false,
        }
    }

    #[test]
    fn webhooks_survive_a_restart_byte_by_byte() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let first = store.add(hook(5)).unwrap();
        let second = store.add(hook(5)).unwrap();
        assert_ne!(first, second);
        store.deliver("shop", &first, delivery(9, None)).unwrap();
        store
            .deliver("shop", &first, delivery(9, Some(500)))
            .unwrap();
        store
            .deliver("shop", &first, delivery(12, Some(200)))
            .unwrap();

        let store = Store::open(dir.path()).unwrap();
        let list = store.list("shop");
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, second, "newest first");
        assert_eq!((list[1].deliveries, list[1].status), (2, Some(200)));
        assert_eq!(store.get("shop", &first).unwrap().body, [0, 159, 255]);

        store.remove("shop", Some(&first)).unwrap();
        assert!(store.get("shop", &first).is_err());
        store.remove("shop", None).unwrap();
        assert!(store.list("shop").is_empty());
        store.remove("shop", None).unwrap();
    }

    #[test]
    fn only_the_newest_stay_and_no_name_leaves_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("w")).unwrap();
        for at in 0..(KEEP as u64 + 3) {
            store.add(hook(at)).unwrap();
        }
        assert_eq!(store.list("shop").len(), KEEP);
        assert!(store.get("shop", "0000000000000").is_err());
        assert!(store.get("..", "x").is_err());
        assert!(store.get("shop", "../../x").is_err());
        let mut bad = hook(1);
        bad.site = "../out".into();
        assert!(store.add(bad).is_err());
    }
}
