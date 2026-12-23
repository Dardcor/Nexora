use jni::objects::{JClass, JString};
use jni::EnvUnowned;
use nexora::navigation::resolve_input;
use nexora::vault::{NexoraDatabase, OpenTabRecord};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use url::Url;
use uuid::Uuid;

const PROFILE: &str = "prof-default";
const ENGINES: &[&str] = &["google", "duckduckgo", "bing", "brave"];
const DB_ERROR: &str = "storage";

static BROWSER: Mutex<Option<Browser>> = Mutex::new(None);

struct Browser {
    db: NexoraDatabase,
    tabs: Vec<OpenTabRecord>,
    engine: String,
}

fn web_url(raw: &str) -> Result<String, &'static str> {
    let url = Url::parse(raw).map_err(|_| "address")?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("address");
    }
    Ok(url.into())
}

fn new_tab(url: String) -> OpenTabRecord {
    OpenTabRecord {
        id: Uuid::new_v4().to_string(),
        profile_id: PROFILE.into(),
        title: String::new(),
        url,
        favicon: String::new(),
        pinned: false,
        tab_order: 0,
        group_id: None,
        is_active: true,
        created_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64,
    }
}

impl Browser {
    fn restore(db: NexoraDatabase) -> Result<Self, &'static str> {
        let mut tabs = db.get_open_tabs(Some(PROFILE)).map_err(|_| DB_ERROR)?;
        tabs.retain(|tab| tab.url.is_empty() || web_url(&tab.url).is_ok());
        if tabs.is_empty() {
            tabs.push(new_tab(String::new()));
        }
        let active = tabs.iter().position(|tab| tab.is_active).unwrap_or(0);
        Self::select(&mut tabs, active);
        let engine = db.get_setting("search_engine", "google");
        Ok(Self { db, tabs, engine })
    }

    fn select(tabs: &mut [OpenTabRecord], active: usize) {
        for (index, tab) in tabs.iter_mut().enumerate() {
            tab.is_active = index == active;
        }
    }

    fn state(&self) -> Value {
        let tabs: Vec<_> = self.tabs.iter().map(|tab| {
            json!({"id":tab.id, "url":tab.url, "title":tab.title, "active":tab.is_active})
        }).collect();
        let saved = self
            .tabs
            .iter()
            .find(|tab| tab.is_active)
            .is_some_and(|tab| self.db.is_bookmarked(&tab.url));
        json!({"tabs":tabs, "engine":self.engine, "saved":saved})
    }

    fn apply(
        &mut self,
        op: &str,
        id: &str,
        value: &str,
        title: &str,
    ) -> Result<Value, &'static str> {
        match op {
            "state" => return Ok(self.state()),
            "resolve" => {
                let address = resolve_input(value, &self.engine).ok_or("address")?;
                return Ok(json!({"url":web_url(&address)?}));
            }
            "engine" => {
                if !ENGINES.contains(&value) {
                    return Err("engine");
                }
                self.db
                    .set_setting("search_engine", value)
                    .map_err(|_| DB_ERROR)?;
                self.engine = value.to_owned();
                return Ok(self.state());
            }
            "bookmark" => {
                let url = web_url(value)?;
                let saved = !self.db.is_bookmarked(&url);
                if saved {
                    let name: String = title.chars().take(512).collect();
                    self.db
                        .add_bookmark(&url, &name, "Mobile")
                        .map_err(|_| DB_ERROR)?;
                } else {
                    self.db.remove_bookmark(&url).map_err(|_| DB_ERROR)?;
                }
                return Ok(json!({"saved":saved}));
            }
            "bookmarks" => {
                return Ok(json!({"items":self.db.get_bookmarks().map_err(|_| DB_ERROR)?}))
            }
            "history" => {
                return Ok(
                    json!({"items":self.db.query_history(value, 250).map_err(|_| DB_ERROR)?}),
                )
            }
            "clear_history" => {
                self.db.clear_history().map_err(|_| DB_ERROR)?;
                return Ok(json!({}));
            }
            _ => {}
        }

        let mut tabs = self.tabs.clone();
        if op == "new" {
            let url = if value.is_empty() {
                String::new()
            } else {
                web_url(value)?
            };
            for tab in &mut tabs {
                tab.is_active = false;
            }
            tabs.push(new_tab(url));
        } else {
            let Some(idx) = tabs.iter().position(|tab| tab.id == id) else {
                return Ok(self.state());
            };
            match op {
                "select" => Self::select(&mut tabs, idx),
                "close" => {
                    let removed = tabs.remove(idx);
                    if tabs.is_empty() {
                        tabs.push(new_tab(String::new()));
                    } else if removed.is_active {
                        let next = idx.min(tabs.len() - 1);
                        Self::select(&mut tabs, next);
                    }
                }
                "visit" => {
                    let url = web_url(value)?;
                    let title: String = title.chars().take(512).collect();
                    self.db
                        .record_visit(&url, &title, PROFILE)
                        .map_err(|_| DB_ERROR)?;
                    tabs[idx].url = url;
                    tabs[idx].title = title;
                }
                _ => return Err("command"),
            }
        }
        self.db
            .save_open_tabs(&tabs, PROFILE)
            .map_err(|_| DB_ERROR)?;
        self.tabs = tabs;
        Ok(self.state())
    }
}

#[no_mangle]
pub extern "system" fn Java_com_dardcor_nexora_BrowserActivity_dispatch<'frame>(
    mut unowned: EnvUnowned<'frame>,
    _class: JClass<'frame>,
    directory: JString<'frame>,
    op: JString<'frame>,
    id: JString<'frame>,
    value: JString<'frame>,
    title: JString<'frame>,
) -> JString<'frame> {
    let outcome = unowned.with_env(|env| {
        let result = (|| {
            let mut slot = BROWSER.lock().map_err(|_| DB_ERROR)?;
            if slot.is_none() {
                let path = PathBuf::from(directory.to_string());
                let db = NexoraDatabase::init(Some(path)).map_err(|_| DB_ERROR)?;
                *slot = Some(Browser::restore(db)?);
            }
            slot.as_mut().ok_or(DB_ERROR)?.apply(
                &op.to_string(),
                &id.to_string(),
                &value.to_string(),
                &title.to_string(),
            )
        })();
        let response = result.unwrap_or_else(|error| json!({"error":error}));
        JString::from_str(env, response.to_string())
    });
    outcome.resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn browser() -> Browser {
        Browser::restore(NexoraDatabase::init_in_memory().unwrap()).unwrap()
    }

    #[test]
    fn tab_selection_survives_restore_and_close_ignores_late_visits() {
        let mut b = browser();
        let first = b.tabs[0].id.clone();
        b.apply("visit", &first, "https://example.com", "First")
            .unwrap();
        b.apply("new", "", "https://example.org", "").unwrap();
        let second = b.tabs[1].id.clone();
        let mut b = Browser::restore(b.db).unwrap();
        assert!(b.tabs[1].is_active);
        b.apply("select", &first, "", "").unwrap();
        b.apply("close", &second, "", "").unwrap();
        b.apply("visit", &second, "https://example.net", "Closed")
            .unwrap();
        assert_eq!(b.tabs[0].title, "First");
        assert!(b.tabs[0].is_active);
        assert_eq!(b.db.query_history("", 10).unwrap().len(), 1);
        b.apply("close", &first, "", "").unwrap();
        assert_eq!(b.tabs.len(), 1);
        assert!(b.tabs[0].is_active && b.tabs[0].url.is_empty());
    }

    #[test]
    fn only_external_web_addresses_can_open_from_intents() {
        let mut b = browser();
        for url in [
            "file:///data/user.db",
            "javascript:alert(1)",
            "content://app",
            "data:text/plain,a",
            "https://name:pass@example.org",
            "just a query",
        ] {
            assert!(b.apply("new", "", url, "").is_err());
        }
        assert_eq!(b.tabs.len(), 1);
        b.apply("engine", "", "bing", "").unwrap();
        let mut b = Browser::restore(b.db).unwrap();
        assert!(b.apply("resolve", "", "a b", "").unwrap()["url"]
            .as_str()
            .unwrap()
            .contains("bing.com"));
    }

    #[test]
    fn clearing_history_preserves_bookmarks() {
        let mut b = browser();
        let url = "https://example.org/";
        let id = b.tabs[0].id.clone();
        b.apply("visit", &id, url, "Example").unwrap();
        assert_eq!(
            b.apply("bookmark", "", url, "Example").unwrap()["saved"],
            true
        );
        b.apply("clear_history", "", "", "").unwrap();
        assert_eq!(b.apply("history", "", "", "").unwrap()["items"], json!([]));
        assert_eq!(
            b.apply("bookmarks", "", "", "").unwrap()["items"][0]["url"],
            url
        );
        assert_eq!(b.apply("bookmark", "", url, "").unwrap()["saved"], false);
    }
}
