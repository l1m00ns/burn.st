//! Bookmarks: a small, well-behaved store shared by the chrome, the start
//! page widgets, the CLI and the Servoshell port.

use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: u64,
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub folder: String,
    pub added_at: u64,
    #[serde(default)]
    pub pinned: bool,
}

impl Bookmark {
    pub fn display_title(&self) -> String {
        let title = self.title.trim();
        if !title.is_empty() {
            title.to_string()
        } else {
            burnst_host(&self.url).unwrap_or_else(|| self.url.clone())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookmarkStore {
    pub version: u32,
    pub bookmarks: Vec<Bookmark>,
    pub folders: Vec<String>,
    pub next_id: u64,
}

impl Default for BookmarkStore {
    fn default() -> Self {
        Self {
            version: 1,
            bookmarks: Vec::new(),
            folders: vec!["Favoris".into(), "Lecture".into(), "Travail".into()],
            next_id: 1,
        }
    }
}

impl BookmarkStore {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut store: BookmarkStore = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        store.normalize();
        Ok(store)
    }

    /// Load an existing file or fall back to an empty store (missing file is not an error).
    pub fn load_or_default(path: &Path) -> Self {
        if path.is_file() {
            Self::load(path).unwrap_or_default()
        } else {
            Self::default()
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| format!("{}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(())
    }

    pub fn normalize(&mut self) {
        self.version = 1;
        let mut seen = std::collections::BTreeSet::new();
        self.bookmarks.retain_mut(|b| {
            b.url = b.url.trim().to_string();
            if b.url.is_empty() || !seen.insert(b.url.clone()) {
                return false;
            }
            b.title = b.title.trim().to_string();
            if b.folder.trim().is_empty() {
                b.folder = "Favoris".into();
            }
            true
        });
        let mut folders = Vec::new();
        for f in self.folders.drain(..) {
            let f = f.trim().to_string();
            if !f.is_empty() && !folders.contains(&f) {
                folders.push(f);
            }
        }
        for b in &self.bookmarks {
            if !folders.contains(&b.folder) {
                folders.push(b.folder.clone());
            }
        }
        if folders.is_empty() {
            folders.push("Favoris".into());
        }
        self.folders = folders;
        let max_id = self.bookmarks.iter().map(|b| b.id).max().unwrap_or(0);
        self.next_id = self.next_id.max(max_id + 1).max(1);
    }

    pub fn contains(&self, url: &str) -> bool {
        let url = url.trim();
        !url.is_empty() && self.bookmarks.iter().any(|b| b.url == url)
    }

    /// Add a bookmark; an existing URL is updated in place instead of duplicated.
    pub fn add(&mut self, title: &str, url: &str, folder: &str) -> Option<Bookmark> {
        let url = url.trim();
        if url.is_empty() {
            return None;
        }
        let title = title.trim();
        if let Some(existing) = self.bookmarks.iter_mut().find(|b| b.url == url) {
            if !title.is_empty() {
                existing.title = title.to_string();
            }
            if !folder.trim().is_empty() {
                existing.folder = folder.trim().to_string();
                if !self.folders.iter().any(|f| f == &existing.folder) {
                    self.folders.push(existing.folder.clone());
                }
            }
            return Some(existing.clone());
        }
        let folder = if folder.trim().is_empty() { "Favoris" } else { folder.trim() };
        if !self.folders.iter().any(|f| f == folder) {
            self.folders.push(folder.to_string());
        }
        let bookmark = Bookmark {
            id: self.next_id,
            title: title.to_string(),
            url: url.to_string(),
            folder: folder.to_string(),
            added_at: unix_now(),
            pinned: false,
        };
        self.next_id += 1;
        self.bookmarks.push(bookmark.clone());
        Some(bookmark)
    }

    pub fn remove_url(&mut self, url: &str) -> bool {
        let url = url.trim();
        let before = self.bookmarks.len();
        self.bookmarks.retain(|b| b.url != url);
        before != self.bookmarks.len()
    }

    pub fn remove_id(&mut self, id: u64) -> bool {
        let before = self.bookmarks.len();
        self.bookmarks.retain(|b| b.id != id);
        before != self.bookmarks.len()
    }

    pub fn toggle(&mut self, title: &str, url: &str) -> bool {
        if self.contains(url) {
            self.remove_url(url);
            false
        } else {
            self.add(title, url, "Favoris");
            true
        }
    }

    pub fn set_pinned(&mut self, id: u64, pinned: bool) -> bool {
        if let Some(b) = self.bookmarks.iter_mut().find(|b| b.id == id) {
            b.pinned = pinned;
            true
        } else {
            false
        }
    }

    /// Case-insensitive search over title, URL and folder.
    pub fn search(&self, query: &str) -> Vec<&Bookmark> {
        let q = query.trim().to_lowercase();
        let mut out: Vec<&Bookmark> = self
            .bookmarks
            .iter()
            .filter(|b| {
                q.is_empty()
                    || b.title.to_lowercase().contains(&q)
                    || b.url.to_lowercase().contains(&q)
                    || b.folder.to_lowercase().contains(&q)
            })
            .collect();
        self.sort_for_display(&mut out);
        out
    }

    /// Most recent bookmarks, pinned items first.
    pub fn recent(&self, limit: usize) -> Vec<&Bookmark> {
        let mut out: Vec<&Bookmark> = self.bookmarks.iter().collect();
        self.sort_for_display(&mut out);
        out.truncate(limit);
        out
    }

    fn sort_for_display<'a>(&self, items: &mut Vec<&'a Bookmark>) {
        items.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| b.added_at.cmp(&a.added_at))
                .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
        });
    }
}

pub fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Extract the host of an http(s) URL without pulling in a URL crate.
pub fn burnst_host(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let authority = authority.rsplit('@').next().unwrap_or(authority);
    let host = if let Some(stripped) = authority.strip_prefix('[') {
        stripped.split(']').next().unwrap_or("")
    } else {
        authority.split(':').next().unwrap_or("")
    };
    let host = host.trim_end_matches('.').to_lowercase();
    if host.is_empty() || host.contains(' ') {
        None
    } else {
        Some(host)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_dedupe_and_toggle() {
        let mut store = BookmarkStore::default();
        let b = store.add("", "https://example.com/a", "").unwrap();
        assert_eq!(b.folder, "Favoris");
        assert!(store.contains("https://example.com/a"));
        // Same URL updates the title instead of duplicating.
        store.add("Exemple", "https://example.com/a", "Lecture").unwrap();
        assert_eq!(store.bookmarks.len(), 1);
        assert_eq!(store.bookmarks[0].title, "Exemple");
        assert_eq!(store.bookmarks[0].folder, "Lecture");
        assert!(store.toggle("Exemple", "https://example.com/a") == false);
        assert!(!store.contains("https://example.com/a"));
        assert!(store.toggle("Exemple", "https://example.com/a"));
        assert!(store.contains("https://example.com/a"));
    }

    #[test]
    fn search_and_order() {
        let mut store = BookmarkStore::default();
        store.add("Le Monde", "https://www.lemonde.fr", "Lecture");
        store.add("GitHub", "https://github.com", "Travail");
        let id = store.bookmarks[0].id;
        store.set_pinned(id, true);
        let all = store.search("");
        assert_eq!(all[0].title, "Le Monde");
        let work = store.search("travail");
        assert_eq!(work.len(), 1);
        assert_eq!(work[0].title, "GitHub");
        assert_eq!(store.recent(1).len(), 1);
    }

    #[test]
    fn roundtrip_and_normalize() {
        let dir = std::env::temp_dir().join(format!("burnst-bm-test-{}", std::process::id()));
        let path = dir.join("bookmarks.json");
        let _ = std::fs::remove_dir_all(&dir);
        let mut store = BookmarkStore::default();
        store.add("Ex", "https://example.com", "");
        store.save(&path).unwrap();
        let loaded = BookmarkStore::load(&path).unwrap();
        assert_eq!(loaded.bookmarks.len(), 1);
        assert_eq!(loaded.bookmarks[0].id, 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn host_extraction() {
        assert_eq!(burnst_host("https://www.example.com:8443/x?y=1").as_deref(), Some("www.example.com"));
        assert_eq!(burnst_host("https://user@evil.example/").as_deref(), Some("evil.example"));
        assert_eq!(burnst_host("pas une url"), None);
    }
}
