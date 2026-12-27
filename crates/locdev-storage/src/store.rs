//! Buckets and files on disk. A file's name on disk is the hash of its key:
//! keys can be anything (`a//b`, `CON`, two that differ only in case), and
//! none of that has to mean something to the file system.
//!
//! ```text
//! <root>/<bucket>/bucket.json          owner, public
//! <root>/<bucket>/files/<hash>.json    key, type, size…
//! <root>/<bucket>/files/<hash>.data    the bytes
//! <root>/<bucket>/uploads/<id>/        multipart uploads under way
//! ```

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use locdev_core::model::now_ms;
use serde::{Deserialize, Serialize};

use crate::sigv4::sha256_hex;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Object {
    pub key: String,
    pub size: u64,
    /// Without quotes.
    pub etag: String,
    pub modified: u64,
    pub content_type: String,
    /// `cache-control`, `content-disposition`, `x-amz-meta-*`…: sent back as they came.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub headers: BTreeMap<String, String>,
    /// Uploaded with the `public-read` ACL.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub public: bool,
}

/// What the client says about a file it sends.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Meta {
    pub content_type: Option<String>,
    pub headers: BTreeMap<String, String>,
    pub public: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BucketInfo {
    /// The site whose key opens it.
    owner: String,
    created: u64,
}

struct Bucket {
    info: BucketInfo,
    objects: BTreeMap<String, Object>,
}

pub struct Store {
    root: PathBuf,
    buckets: Mutex<BTreeMap<String, Bucket>>,
}

/// One page of a listing.
#[derive(Debug, Default)]
pub struct Listing {
    pub objects: Vec<Object>,
    pub prefixes: Vec<String>,
    /// The last key or prefix of the page, when there is more.
    pub next: Option<String>,
}

fn write_json(path: &Path, value: &impl Serialize) -> std::io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(&serde_json::to_vec(value)?)?;
    file.persist(path).map_err(|e| e.error)?;
    Ok(())
}

impl Store {
    pub fn open(root: &Path) -> std::io::Result<Self> {
        std::fs::create_dir_all(root)?;
        let mut buckets = BTreeMap::new();
        for entry in std::fs::read_dir(root)?.flatten() {
            let Ok(raw) = std::fs::read(entry.path().join("bucket.json")) else {
                continue;
            };
            let (Ok(info), Ok(name)) = (
                serde_json::from_slice(&raw),
                entry.file_name().into_string(),
            ) else {
                continue;
            };
            // Nobody finishes an upload from before a restart's temp files.
            let _ = std::fs::remove_dir_all(entry.path().join("tmp"));
            let mut objects = BTreeMap::new();
            for file in std::fs::read_dir(entry.path().join("files"))?.flatten() {
                let path = file.path();
                if path.extension().is_some_and(|e| e == "json")
                    && let Ok(raw) = std::fs::read(&path)
                    && let Ok(object) = serde_json::from_slice::<Object>(&raw)
                {
                    objects.insert(object.key.clone(), object);
                }
            }
            buckets.insert(name, Bucket { info, objects });
        }
        Ok(Self {
            root: root.to_path_buf(),
            buckets: Mutex::new(buckets),
        })
    }

    /// Creates the bucket, or `false` when it exists.
    pub fn create(&self, bucket: &str, owner: &str) -> std::io::Result<bool> {
        let mut buckets = self.buckets.lock().unwrap();
        if buckets.contains_key(bucket) {
            return Ok(false);
        }
        let dir = self.root.join(bucket);
        std::fs::create_dir_all(dir.join("files"))?;
        let info = BucketInfo {
            owner: owner.into(),
            created: now_ms(),
        };
        write_json(&dir.join("bucket.json"), &info)?;
        buckets.insert(
            bucket.into(),
            Bucket {
                info,
                objects: BTreeMap::new(),
            },
        );
        Ok(true)
    }

    pub fn owner(&self, bucket: &str) -> Option<String> {
        let buckets = self.buckets.lock().unwrap();
        buckets.get(bucket).map(|b| b.info.owner.clone())
    }

    /// Name and creation time of what `owner` has.
    pub fn buckets_of(&self, owner: &str) -> Vec<(String, u64)> {
        let buckets = self.buckets.lock().unwrap();
        buckets
            .iter()
            .filter(|(_, b)| b.info.owner == owner)
            .map(|(name, b)| (name.clone(), b.info.created))
            .collect()
    }

    /// `false` when it still has files.
    pub fn remove_bucket(&self, bucket: &str) -> std::io::Result<bool> {
        let mut buckets = self.buckets.lock().unwrap();
        if buckets.get(bucket).is_some_and(|b| !b.objects.is_empty()) {
            return Ok(false);
        }
        std::fs::remove_dir_all(self.root.join(bucket))?;
        buckets.remove(bucket);
        Ok(true)
    }

    fn file(&self, bucket: &str, key: &str, extension: &str) -> PathBuf {
        let name = format!("{}.{extension}", sha256_hex(key.as_bytes()));
        self.root.join(bucket).join("files").join(name)
    }

    pub fn temp(&self, bucket: &str) -> std::io::Result<tempfile::NamedTempFile> {
        let dir = self.root.join(bucket).join("tmp");
        std::fs::create_dir_all(&dir)?;
        tempfile::NamedTempFile::new_in(dir)
    }

    /// Moves a received file into place.
    pub fn put(
        &self,
        bucket: &str,
        key: &str,
        data: tempfile::NamedTempFile,
        etag: String,
        meta: Meta,
    ) -> std::io::Result<Object> {
        let object = Object {
            key: key.into(),
            size: data.as_file().metadata()?.len(),
            etag,
            modified: now_ms(),
            content_type: meta
                .content_type
                .unwrap_or_else(|| "binary/octet-stream".into()),
            headers: meta.headers,
            public: meta.public,
        };
        let mut buckets = self.buckets.lock().unwrap();
        let entry = buckets
            .get_mut(bucket)
            .ok_or(std::io::ErrorKind::NotFound)?;
        data.persist(self.file(bucket, key, "data"))
            .map_err(|e| e.error)?;
        write_json(&self.file(bucket, key, "json"), &object)?;
        entry.objects.insert(key.into(), object.clone());
        Ok(object)
    }

    pub fn get(&self, bucket: &str, key: &str) -> Option<Object> {
        let buckets = self.buckets.lock().unwrap();
        buckets.get(bucket)?.objects.get(key).cloned()
    }

    /// Opens the bytes of a file.
    pub fn data(&self, bucket: &str, key: &str) -> std::io::Result<std::fs::File> {
        std::fs::File::open(self.file(bucket, key, "data"))
    }

    pub fn set_public(&self, bucket: &str, key: &str, public: bool) -> std::io::Result<()> {
        let mut buckets = self.buckets.lock().unwrap();
        let object = buckets
            .get_mut(bucket)
            .and_then(|b| b.objects.get_mut(key))
            .ok_or(std::io::ErrorKind::NotFound)?;
        object.public = public;
        write_json(&self.file(bucket, key, "json"), object)
    }

    pub fn delete(&self, bucket: &str, key: &str) -> std::io::Result<()> {
        let mut buckets = self.buckets.lock().unwrap();
        let removed = buckets.get_mut(bucket).and_then(|b| b.objects.remove(key));
        if removed.is_some() {
            std::fs::remove_file(self.file(bucket, key, "json"))?;
            std::fs::remove_file(self.file(bucket, key, "data"))?;
        }
        Ok(())
    }

    pub fn list(
        &self,
        bucket: &str,
        prefix: &str,
        delimiter: Option<&str>,
        after: Option<&str>,
        limit: usize,
    ) -> Listing {
        let mut out = Listing::default();
        let buckets = self.buckets.lock().unwrap();
        let Some(bucket) = buckets.get(bucket) else {
            return out;
        };
        let mut last: Option<String> = None;
        for (key, object) in bucket.objects.range(prefix.to_string()..) {
            if !key.starts_with(prefix) {
                break;
            }
            let group = delimiter.filter(|d| !d.is_empty()).and_then(|d| {
                let end = key[prefix.len()..].find(d)? + prefix.len() + d.len();
                Some(&key[..end])
            });
            let name = group.unwrap_or(key);
            if after.is_some_and(|a| name <= a) || out.prefixes.last().is_some_and(|p| p == name) {
                continue;
            }
            if out.objects.len() + out.prefixes.len() == limit {
                out.next = last;
                break;
            }
            last = Some(name.to_string());
            match group {
                Some(prefix) => out.prefixes.push(prefix.into()),
                None => out.objects.push(object.clone()),
            }
        }
        out
    }

    // Multipart uploads.

    fn upload_dir(&self, bucket: &str, id: &str) -> Option<PathBuf> {
        let ok = id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit());
        let dir = self.root.join(bucket).join("uploads").join(id);
        (ok && dir.is_dir()).then_some(dir)
    }

    pub fn start_upload(&self, bucket: &str, key: &str, meta: &Meta) -> std::io::Result<String> {
        use ring::rand::SecureRandom;
        let mut raw = [0; 16];
        ring::rand::SystemRandom::new()
            .fill(&mut raw)
            .map_err(|_| std::io::Error::other("no randomness"))?;
        let id = crate::sigv4::hex(&raw);
        let dir = self.root.join(bucket).join("uploads").join(&id);
        std::fs::create_dir_all(&dir)?;
        write_json(&dir.join("upload.json"), &(key, meta))?;
        Ok(id)
    }

    /// The key it is for and what the file will be.
    pub fn upload(&self, bucket: &str, id: &str) -> Option<(String, Meta)> {
        let raw = std::fs::read(self.upload_dir(bucket, id)?.join("upload.json")).ok()?;
        serde_json::from_slice(&raw).ok()
    }

    pub fn put_part(
        &self,
        bucket: &str,
        id: &str,
        number: u32,
        data: tempfile::NamedTempFile,
        etag: &str,
    ) -> std::io::Result<()> {
        let dir = self
            .upload_dir(bucket, id)
            .ok_or(std::io::ErrorKind::NotFound)?;
        data.persist(dir.join(format!("{number}.part")))
            .map_err(|e| e.error)?;
        write_json(&dir.join(format!("{number}.json")), &etag)
    }

    /// Number, ETag and size of each part received.
    pub fn parts(&self, bucket: &str, id: &str) -> Vec<(u32, String, u64)> {
        let Some(dir) = self.upload_dir(bucket, id) else {
            return Vec::new();
        };
        let mut out: Vec<(u32, String, u64)> = std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|f| {
                let path = f.path();
                let number = path.file_stem()?.to_str()?.parse().ok()?;
                (path.extension()? == "part").then_some(())?;
                let etag = std::fs::read(path.with_extension("json")).ok()?;
                Some((
                    number,
                    serde_json::from_slice(&etag).ok()?,
                    f.metadata().ok()?.len(),
                ))
            })
            .collect();
        out.sort();
        out
    }

    /// Joins the chosen parts into one file.
    pub fn join(
        &self,
        bucket: &str,
        id: &str,
        numbers: &[u32],
    ) -> std::io::Result<tempfile::NamedTempFile> {
        let dir = self
            .upload_dir(bucket, id)
            .ok_or(std::io::ErrorKind::NotFound)?;
        let mut out = self.temp(bucket)?;
        for number in numbers {
            let mut part = std::fs::File::open(dir.join(format!("{number}.part")))?;
            std::io::copy(&mut part, &mut out)?;
        }
        Ok(out)
    }

    pub fn abort_upload(&self, bucket: &str, id: &str) -> std::io::Result<()> {
        match self.upload_dir(bucket, id) {
            Some(dir) => std::fs::remove_dir_all(dir),
            None => Ok(()),
        }
    }
}
