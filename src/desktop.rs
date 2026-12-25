use nexora::{navigation::is_web_url, vault::NexoraDatabase};
use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    io::Read,
    path::PathBuf,
    sync::{mpsc, Arc},
    time::Duration,
};
use tao::event_loop::EventLoopProxy;

#[cfg(target_os = "windows")]
use std::{path::Path, time::Instant};

use crate::commands::BrowserAction;

pub fn tab_title(url: &str) -> &str {
    match url {
        "nexora://home" => "Nexora Home",
        "nexora://history" => "History",
        "nexora://bookmarks" => "Bookmarks",
        "nexora://downloads" => "Downloads",
        "nexora://settings" => "Settings",
        "nexora://passwords" => "Password manager",
        _ => url,
    }
}

pub fn suggestion_worker(
    db: Arc<NexoraDatabase>,
    proxy: EventLoopProxy<BrowserAction>,
) -> mpsc::Sender<String> {
    let (sender, receiver) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(4))
            .redirects(0)
            .build();
        while let Ok(mut query) = receiver.recv() {
            while let Ok(next) = receiver.recv_timeout(Duration::from_millis(280)) {
                query = next;
            }
            if !nexora::navigation::allow_suggestions(
                &query,
                db.get_setting("online_suggestions", "false") == "true",
                false,
            ) {
                continue;
            }
            let Ok(response) = agent
                .get("https://duckduckgo.com/ac/")
                .query("q", &query)
                .query("type", "list")
                .call()
            else {
                continue;
            };
            let Ok((original, terms)) = serde_json::from_reader::<_, (String, Vec<String>)>(
                response.into_reader().take(32768),
            ) else {
                continue;
            };
            if original == query {
                let terms = terms
                    .into_iter()
                    .filter(|term| term.len() <= 256 && !term.contains(char::is_control))
                    .take(4)
                    .collect();
                if proxy
                    .send_event(BrowserAction::Suggestions(query, terms))
                    .is_err()
                {
                    break;
                }
            }
        }
    });
    sender
}

pub fn browsing_context(db: &NexoraDatabase, profile: &str, private: bool) -> wry::WebContext {
    use sha2::{Digest, Sha256};
    let path = if private {
        None
    } else {
        db.db_path.parent().map(|dir| {
            dir.join("sites")
                .join(format!("{:x}", Sha256::digest(profile)))
        })
    };
    wry::WebContext::new(path)
}

#[cfg(target_os = "windows")]
pub fn private_webview_data_dir() -> Result<PathBuf, Box<dyn Error>> {
    let path = std::env::temp_dir()
        .join("Nexora")
        .join("WebView2")
        .join(format!("private-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&path)?;
    Ok(path)
}

#[cfg(target_os = "windows")]
pub fn cleanup_private_webview_data_dir(path: &Path) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match std::fs::remove_dir_all(path) {
            Ok(()) => return true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return true,
            Err(_) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(100)),
            Err(_) => return false,
        }
    }
}

pub fn valid_setting(key: &str, value: &str, private: bool) -> bool {
    match key {
        "search_engine" => matches!(value, "google" | "duckduckgo" | "brave" | "bing"),
        "theme" => matches!(value, "system" | "light" | "dark"),
        "accent" => matches!(
            value,
            "blue"
                | "teal"
                | "green"
                | "olive"
                | "amber"
                | "orange"
                | "red"
                | "rose"
                | "purple"
                | "indigo"
        ),
        "home_page" => valid_start_page(value),
        "download_directory" => {
            value.is_empty()
                || (value.len() <= 4096 && {
                    let path = std::path::Path::new(value);
                    path.is_absolute() && path.is_dir()
                })
        }
        "startup_pages" => !private && parse_start_pages(value).is_some(),
        "startup" => !private && matches!(value, "home" | "restore" | "pages"),
        "online_suggestions" if private => false,
        "online_reputation" => {
            cfg!(target_os = "windows") && !private && matches!(value, "true" | "false")
        }
        "shield_enabled" | "https_only" | "show_bookmarks_bar" | "show_home_button"
        | "online_suggestions" | "memory_saver" | "show_landscape" => {
            matches!(value, "true" | "false")
        }
        _ => false,
    }
}

fn valid_start_page(value: &str) -> bool {
    value == "nexora://home"
        || (value.len() <= 2048
            && url::Url::parse(value).is_ok_and(|url| {
                matches!(url.scheme(), "http" | "https")
                    && url.has_host()
                    && url.username().is_empty()
                    && url.password().is_none()
            }))
}

pub fn parse_start_pages(value: &str) -> Option<Vec<String>> {
    if value.len() > 42000 {
        return None;
    }
    let pages: Vec<String> = serde_json::from_str(value).ok()?;
    (!pages.is_empty() && pages.len() <= 20 && pages.iter().all(|p| valid_start_page(p)))
        .then_some(pages)
}

pub fn startup_pages(db: &NexoraDatabase, primary: bool) -> Vec<String> {
    if !primary || db.get_setting("startup", "restore") != "pages" {
        return Vec::new();
    }
    parse_start_pages(&db.get_setting("startup_pages", "[\"nexora://home\"]")).unwrap_or_default()
}

pub fn zoom_key(url: &str) -> Option<String> {
    if !is_web_url(url) {
        return None;
    }
    Some(format!(
        "zoom:{}",
        url::Url::parse(url).ok()?.origin().ascii_serialization()
    ))
}

pub fn site_zoom(db: &NexoraDatabase, url: &str) -> u32 {
    zoom_key(url)
        .and_then(|key| db.get_setting(&key, "100").parse().ok())
        .filter(|v| (25..=500).contains(v))
        .unwrap_or(100)
}

#[derive(Serialize, Deserialize)]
struct BookmarkFile {
    version: u8,
    bookmarks: Vec<PortableBookmark>,
}

#[derive(Serialize, Deserialize)]
struct PortableBookmark {
    url: String,
    title: String,
    folder: String,
}

pub fn export_bookmarks(db: &NexoraDatabase) -> Result<PathBuf, Box<dyn Error>> {
    use std::io::Write;
    let bookmarks = db
        .get_bookmarks()?
        .into_iter()
        .filter(|b| is_web_url(&b.url))
        .map(|b| PortableBookmark {
            url: b.url,
            title: b.title,
            folder: b.folder,
        })
        .collect();
    let data = serde_json::to_vec_pretty(&BookmarkFile {
        version: 1,
        bookmarks,
    })?;
    if data.len() > 750_000 {
        return Err("Bookmark file exceeds the import limit".into());
    }
    let path = crate::downloads::unique_download(
        &crate::downloads::download_dir(db),
        "Nexora-bookmarks.json",
    );
    let mut file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path)?;
    if let Err(error) = file.write_all(&data).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = std::fs::remove_file(&path);
        return Err(error.into());
    }
    Ok(path)
}

pub fn import_bookmarks(raw: &str, db: &NexoraDatabase) -> Result<usize, Box<dyn Error>> {
    if raw.len() > 750_000 {
        return Err("Bookmark file exceeds 750 KB".into());
    }
    let file: BookmarkFile = serde_json::from_str(raw)?;
    if file.version != 1 {
        return Err("Unsupported bookmark format".into());
    }
    let mut rows = Vec::new();
    for item in file.bookmarks {
        if !is_web_url(&item.url) || item.title.len() > 4096 || item.folder.len() > 1024 {
            return Err("Bookmark file contains an invalid entry".into());
        }
        rows.push((item.url, item.title, item.folder));
    }
    Ok(db.import_bookmarks(&rows)?)
}

#[derive(Default)]
pub struct PageHistory {
    entries: Vec<String>,
    cursor: usize,
    loading: bool,
}

impl PageHistory {
    pub fn begin(&mut self, url: &str) {
        if self
            .entries
            .get(self.cursor)
            .is_some_and(|entry| entry == url)
        {
            return;
        }
        if self.loading && !self.entries.is_empty() {
            self.entries[self.cursor] = url.to_owned();
        } else {
            if !self.entries.is_empty() {
                self.entries.truncate(self.cursor + 1);
            }
            self.entries.push(url.to_owned());
            if self.entries.len() > 256 {
                self.entries.remove(0);
            }
            self.cursor = self.entries.len() - 1;
        }
        self.loading = is_web_url(url);
    }

    pub fn finish(&mut self, url: &str) {
        self.begin(url);
        self.loading = false;
    }

    pub fn step(&mut self, forward: bool) -> Option<String> {
        let next = if forward {
            self.cursor + 1
        } else {
            self.cursor.checked_sub(1)?
        };
        let url = self.entries.get(next)?.clone();
        self.cursor = next;
        self.loading = false;
        Some(url)
    }

    pub fn directions(&self) -> (bool, bool) {
        (self.cursor > 0, self.cursor + 1 < self.entries.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_pages_have_readable_tab_titles() {
        assert_eq!(tab_title("nexora://home"), "Nexora Home");
        assert_eq!(tab_title("nexora://history"), "History");
        assert_eq!(tab_title("nexora://bookmarks"), "Bookmarks");
        assert_eq!(tab_title("https://example.org/"), "https://example.org/");
    }

    #[test]
    fn navigation_handles_redirects_and_branches() {
        let mut history = PageHistory::default();
        history.finish("nexora://home");
        history.begin("https://a.test/");
        history.finish("https://a.test/final");
        history.begin("https://b.test/");
        history.finish("https://b.test/");
        assert_eq!(history.step(false).as_deref(), Some("https://a.test/final"));
        history.finish("nexora://history");
        assert_eq!(history.directions(), (true, false));
        assert_eq!(history.step(false).as_deref(), Some("https://a.test/final"));
    }

    #[test]
    fn settings_reject_unsafe_values() {
        assert!(valid_setting("accent", "teal", false));
        assert!(valid_setting("show_landscape", "true", false));
        assert!(!valid_setting("show_landscape", "invalid", false));
        assert!(!valid_setting("accent", "invalid", false));
        assert!(!valid_setting("home_page", "javascript:alert(1)", false));
        assert!(!valid_setting(
            "home_page",
            "https://user:secret@example.org/",
            false
        ));
        assert!(!valid_setting("startup", "restore", true));
        assert!(!valid_setting(
            "startup_pages",
            "[\"file:///secret\"]",
            false
        ));
    }

    #[test]
    fn bookmark_import_is_atomic_and_preserves_existing_entries() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        db.add_bookmark("https://example.org/", "Local", "Bar")
            .unwrap();
        let raw = r#"{"version":1,"bookmarks":[{"url":"https://example.org/","title":"Other","folder":"Other"},{"url":"https://example.net/","title":"New","folder":"Other"}]}"#;
        assert_eq!(import_bookmarks(raw, &db).unwrap(), 1);
        assert_eq!(import_bookmarks(raw, &db).unwrap(), 0);
        assert_eq!(
            db.get_bookmark("https://example.org/")
                .unwrap()
                .unwrap()
                .title,
            "Local"
        );
        let invalid = r#"{"version":1,"bookmarks":[{"url":"https://example.com/","title":"New","folder":"Bar"},{"url":"file:///secret","title":"Bad","folder":"Bar"}]}"#;
        assert!(import_bookmarks(invalid, &db).is_err());
        assert!(!db.is_bookmarked("https://example.com/"));
    }
}
