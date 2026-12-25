//! The README on a site's overview: found in the site's folder (never
//! outside it, links included) and read up to a limit.

use std::io::Read;
use std::path::Path;

use locdev_core::protocol::Response;
use locdev_core::readme::Readme;
use locdev_core::{AppError, ErrorCode};

use super::Daemon;

const LIMIT: u64 = 256 * 1024;

impl Daemon {
    pub(super) async fn site_readme(&self, site: &str) -> Result<Response, AppError> {
        let path = self.project(site).await?.path;
        let readme = tokio::task::spawn_blocking(move || find(&path))
            .await
            .map_err(|e| AppError::new(ErrorCode::Internal, e.to_string()))?;
        Ok(Response::Readme { readme })
    }
}

/// Where GitHub looks, the project's root first; Markdown before others.
fn find(root: &Path) -> Option<Readme> {
    let real_root = root.canonicalize().ok()?;
    ["", ".github", "docs"].into_iter().find_map(|folder| {
        let mut names: Vec<(u8, String)> = std::fs::read_dir(root.join(folder))
            .ok()?
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter_map(|name| Some((rank(&name)?, name)))
            .collect();
        names.sort();
        names.into_iter().find_map(|(rank, name)| {
            let real = root.join(folder).join(&name).canonicalize().ok()?;
            if !real.starts_with(&real_root) || !real.is_file() {
                return None;
            }
            let mut bytes = Vec::new();
            std::fs::File::open(&real)
                .ok()?
                .take(LIMIT + 1)
                .read_to_end(&mut bytes)
                .ok()?;
            let truncated = bytes.len() as u64 > LIMIT;
            bytes.truncate(LIMIT as usize);
            let text = String::from_utf8_lossy(&bytes);
            // A cut can leave half a character at the end.
            let text = text.trim_start_matches('\u{feff}');
            let text = if truncated {
                text.trim_end_matches('\u{fffd}')
            } else {
                text
            };
            (!text.trim().is_empty()).then(|| Readme {
                file: if folder.is_empty() {
                    name.clone()
                } else {
                    format!("{folder}/{name}")
                },
                markdown: rank < 3,
                text: text.to_string(),
                truncated,
            })
        })
    })
}

fn rank(name: &str) -> Option<u8> {
    match name.to_ascii_lowercase().as_str() {
        "readme.md" => Some(0),
        "readme.markdown" => Some(1),
        "readme.mdx" => Some(2),
        "readme" => Some(3),
        "readme.txt" => Some(4),
        "readme.rst" => Some(5),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_readme_of_the_project() {
        let dir = tempfile::tempdir().unwrap();
        let site = dir.path().join("site");
        std::fs::create_dir_all(site.join("docs")).unwrap();
        assert_eq!(find(&site), None);

        std::fs::write(site.join("docs/README.md"), "# Docs").unwrap();
        assert_eq!(find(&site).unwrap().file, "docs/README.md");
        std::fs::write(site.join("readme.txt"), "plain").unwrap();
        let plain = find(&site).unwrap();
        assert_eq!((plain.file.as_str(), plain.markdown), ("readme.txt", false));
        std::fs::write(site.join("README.md"), "\u{feff}# Shop\n").unwrap();
        let readme = find(&site).unwrap();
        assert_eq!((readme.text.as_str(), readme.markdown), ("# Shop\n", true));

        std::fs::write(site.join("README.md"), "é".repeat(LIMIT as usize)).unwrap();
        let long = find(&site).unwrap();
        assert!(long.truncated && long.text.chars().all(|c| c == 'é'));

        // A blank one is as good as none, and a link out of the folder too.
        std::fs::write(site.join("README.md"), "  \n").unwrap();
        assert_eq!(find(&site).unwrap().file, "readme.txt");
        #[cfg(unix)]
        {
            std::fs::write(dir.path().join("secret"), "secret").unwrap();
            std::fs::remove_file(site.join("README.md")).unwrap();
            std::os::unix::fs::symlink(dir.path().join("secret"), site.join("README.md")).unwrap();
            assert_eq!(find(&site).unwrap().file, "readme.txt");
        }
    }
}
