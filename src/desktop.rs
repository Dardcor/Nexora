use nexora::{navigation::is_web_url, vault::NexoraDatabase};
use serde::{Deserialize, Serialize};
#[cfg(target_os = "windows")]
use std::path::Path;
use std::{
    error::Error,
    io::Read,
    path::PathBuf,
    sync::{mpsc, Arc},
    time::Duration,
};
use tao::event_loop::EventLoopProxy;

use crate::commands::BrowserAction;

pub fn tab_title(url: &str) -> &str {
    match url {
        "nexora://home" => "Nexora Home",
        "nexora://history" => "History",
        "nexora://bookmarks" => "Bookmarks",
        "nexora://downloads" => "Downloads",
        "nexora://settings" => "Settings",
        "nexora://passwords" => "Password manager",
        "nexora://extensions" => "Extensions",
        "nexora://about" => "About Nexora",
        "nexora://help" => "Help and feedback",
        "nexora://shortcuts" => "Keyboard shortcuts",
        _ => url,
    }
}

pub fn suggestion_worker(
    db: Arc<NexoraDatabase>,
    proxy: EventLoopProxy<BrowserAction>,
) -> mpsc::Sender<String> {
    let (sender, receiver) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        let agent = ureq::Agent::new_with_config(
            ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(4)))
                .max_redirects(0)
                .build(),
        );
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
                response.into_parts().1.into_reader().take(32768),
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

pub fn browsing_context(
    db: &NexoraDatabase,
    profile: &str,
    private: bool,
) -> Result<
    (
        wry::WebContext,
        Option<nexora::vault::storage::ProfileSiteLease>,
    ),
    Box<dyn Error>,
> {
    let path = if private {
        None
    } else {
        Some(nexora::vault::storage::acquire_profile_site_storage(
            &db.db_path,
            profile,
        )?)
    };
    let (path, lease) = path.map_or((None, None), |(path, lease)| (Some(path), Some(lease)));
    Ok((wry::WebContext::new(path), lease))
}

#[cfg(target_os = "windows")]
pub fn private_webview_data_dir() -> Result<PathBuf, Box<dyn Error>> {
    nexora::vault::storage::private_webview_data_dir()
}

#[cfg(target_os = "windows")]
pub fn cleanup_private_webview_data_dir(path: &Path) -> bool {
    nexora::vault::storage::cleanup_private_webview_data_dir(path)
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
        "default_zoom" => value
            .parse::<u32>()
            .is_ok_and(|zoom| (25..=500).contains(&zoom)),
        "custom_ntp_image" => {
            value.is_empty()
                || (value.len() <= 4096 && {
                    let path = std::path::Path::new(value);
                    let ext = path
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    path.is_absolute() && path.is_file() && matches!(ext.as_str(), "png")
                })
        }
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
    let fallback = db
        .get_setting("default_zoom", "100")
        .parse::<u32>()
        .ok()
        .filter(|v| (25..=500).contains(v))
        .unwrap_or(100);
    zoom_key(url)
        .and_then(|key| db.get_setting(&key, "").parse().ok())
        .filter(|v| (25..=500).contains(v))
        .unwrap_or(fallback)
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

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn unescape_html(value: &str) -> String {
    value
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

pub fn export_bookmarks_html(db: &NexoraDatabase) -> Result<PathBuf, Box<dyn Error>> {
    use std::collections::BTreeMap;
    use std::io::Write;
    let mut grouped: BTreeMap<String, Vec<nexora::vault::BookmarkRecord>> = BTreeMap::new();
    for item in db.get_bookmarks()? {
        if is_web_url(&item.url) {
            grouped.entry(item.folder.clone()).or_default().push(item);
        }
    }
    let mut html = String::from(
        "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n<TITLE>Bookmarks</TITLE>\n<H1>Bookmarks</H1>\n<DL><p>\n",
    );
    for (folder, items) in grouped {
        let is_bar = folder.eq_ignore_ascii_case(nexora::vault::BOOKMARKS_BAR_FOLDER);
        if is_bar {
            html.push_str(
                "    <DT><H3 PERSONAL_TOOLBAR_FOLDER=\"true\">Bookmarks Bar</H3>\n    <DL><p>\n",
            );
        } else {
            html.push_str(&format!(
                "    <DT><H3>{}</H3>\n    <DL><p>\n",
                escape_html(&folder)
            ));
        }
        for item in items {
            let added = item.created_at / 1000;
            html.push_str(&format!(
                "        <DT><A HREF=\"{}\" ADD_DATE=\"{}\">{}</A>\n",
                escape_html(&item.url),
                added,
                escape_html(&item.title)
            ));
        }
        html.push_str("    </DL><p>\n");
    }
    html.push_str("</DL><p>\n");
    let path = crate::downloads::unique_download(
        &crate::downloads::download_dir(db),
        "Nexora-bookmarks.html",
    );
    let mut file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path)?;
    if let Err(error) = file
        .write_all(html.as_bytes())
        .and_then(|_| file.sync_all())
    {
        drop(file);
        let _ = std::fs::remove_file(&path);
        return Err(error.into());
    }
    Ok(path)
}

pub fn import_bookmarks_html(raw: &str, db: &NexoraDatabase) -> Result<usize, Box<dyn Error>> {
    use regex::Regex;
    if raw.len() > 2_000_000 {
        return Err("Bookmark HTML file exceeds 2 MB".into());
    }
    let folder_re = Regex::new(r"(?is)<H3\b[^>]*>(.*?)</H3>")?;
    let link_re = Regex::new(r#"(?is)<A\b[^>]*HREF\s*=\s*"([^"]+)"[^>]*>(.*?)</A>"#)?;
    let dl_close_re = Regex::new(r"(?is)</DL>")?;
    let mut stack: Vec<String> = vec![nexora::vault::BOOKMARKS_BAR_FOLDER.to_owned()];
    let mut rows = Vec::new();
    for line in raw.lines() {
        if let Some(caps) = folder_re.captures(line) {
            let name = unescape_html(caps[1].trim());
            let clean = if name.is_empty() {
                "Imported".to_owned()
            } else {
                name.chars().take(1024).collect()
            };
            stack.push(clean);
            continue;
        }
        if let Some(caps) = link_re.captures(line) {
            let url = unescape_html(caps[1].trim());
            let title = unescape_html(caps[2].trim());
            if is_web_url(&url) && title.len() <= 4096 {
                let folder = stack
                    .last()
                    .cloned()
                    .unwrap_or_else(|| nexora::vault::BOOKMARKS_BAR_FOLDER.to_owned());
                let title = if title.is_empty() { url.clone() } else { title };
                rows.push((url, title, folder));
            }
            continue;
        }
        if dl_close_re.is_match(line) && stack.len() > 1 {
            stack.pop();
        }
    }
    Ok(db.import_bookmarks(&rows)?)
}

pub fn import_bookmarks_auto(raw: &str, db: &NexoraDatabase) -> Result<usize, Box<dyn Error>> {
    let trimmed = raw.trim_start();
    if trimmed.starts_with('{') {
        import_bookmarks(raw, db)
    } else if trimmed.starts_with('<') {
        import_bookmarks_html(raw, db)
    } else {
        Err("Unsupported bookmark file format".into())
    }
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
