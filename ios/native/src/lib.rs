use nexora::navigation::{is_web_url, resolve_input};
use nexora::vault::{NexoraDatabase, OpenTabRecord};
use serde::Deserialize;
use serde_json::{json, Value};
use std::ffi::{c_char, CStr, CString};
use std::path::PathBuf;
use std::sync::Mutex;
use url::Url;

static STORE: Mutex<Option<NexoraDatabase>> = Mutex::new(None);
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize)]
struct Tab {
    id: String,
    url: String,
    title: String,
    active: bool,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum Request {
    Open { directory: PathBuf },
    Resolve { input: String },
    Engine { name: String },
    Visit { url: String, title: String },
    History,
    ClearHistory { hours: i64 },
    Bookmarks,
    Toggle { url: String, title: String },
    SaveTabs { tabs: Vec<Tab> },
}

fn allowed(address: &str) -> bool {
    is_web_url(address)
        && Url::parse(address)
            .is_ok_and(|url| url.username().is_empty() && url.password().is_none())
}

fn dispatch(store: &mut Option<NexoraDatabase>, request: Request) -> Result<Value> {
    if let Request::Open { directory } = request {
        if !directory.is_absolute() {
            return Err("Invalid storage path".into());
        }
        let db = NexoraDatabase::init(Some(directory))?;
        let tabs: Vec<_> = db
            .get_open_tabs(None)?
            .into_iter()
            .filter(|tab| tab.url.is_empty() || allowed(&tab.url))
            .map(|tab| json!({"id":tab.id,"title":tab.title,"url":tab.url,"active":tab.is_active}))
            .collect();
        let engine = db.get_setting("search_engine", "google");
        *store = Some(db);
        return Ok(json!({"tabs":tabs,"engine":engine}));
    }
    let db = store.as_ref().ok_or("Storage closed")?;
    match request {
        Request::Resolve { input } => {
            let target = resolve_input(&input, &db.get_setting("search_engine", "google"))
                .filter(|url| allowed(url))
                .ok_or("Unsupported address")?;
            Ok(json!({"url":target}))
        }
        Request::Engine { name }
            if matches!(name.as_str(), "google" | "duckduckgo" | "brave" | "bing") =>
        {
            db.set_setting("search_engine", &name)?;
            Ok(json!({"engine":name}))
        }
        Request::Visit { url, title } if allowed(&url) => {
            db.record_visit(&url, &title, "personal")?;
            Ok(json!({}))
        }
        Request::History => Ok(json!({"items":db.query_history("", 300)?})),
        Request::ClearHistory { hours } => {
            db.clear_browsing_data(hours, true, false)?;
            Ok(json!({}))
        }
        Request::Bookmarks => Ok(json!({"items":db.get_bookmarks()?})),
        Request::Toggle { url, title } if allowed(&url) => {
            if !db.remove_bookmark(&url)? {
                db.add_bookmark(&url, &title, "Bookmarks Bar")?;
            }
            Ok(json!({"items":db.get_bookmarks()?}))
        }
        Request::SaveTabs { tabs } => {
            let profile = db.get_active_profile()?.ok_or("Missing profile")?.id;
            let mut records = Vec::with_capacity(tabs.len());
            for (index, tab) in tabs.into_iter().enumerate() {
                if tab.id.is_empty() || (!tab.url.is_empty() && !allowed(&tab.url)) {
                    return Err("Invalid tab".into());
                }
                records.push(OpenTabRecord {
                    id: tab.id,
                    title: tab.title,
                    url: tab.url,
                    profile_id: profile.clone(),
                    tab_order: index.try_into()?,
                    is_active: tab.active,
                    group_id: None,
                    favicon: String::new(),
                    pinned: false,
                    created_at: 0,
                });
            }
            db.save_open_tabs(&records, &profile)?;
            Ok(json!({}))
        }
        _ => Err("Unsupported request".into()),
    }
}

#[no_mangle]
pub unsafe extern "C" fn nexora_ios_request(request: *const c_char) -> *mut c_char {
    if request.is_null() {
        return std::ptr::null_mut();
    }
    std::panic::catch_unwind(|| {
        let bytes = unsafe { CStr::from_ptr(request) }.to_bytes();
        let request = serde_json::from_slice(bytes).ok()?;
        let mut store = STORE.lock().ok()?;
        let reply = dispatch(&mut store, request).ok()?;
        Some(CString::new(reply.to_string()).ok()?.into_raw())
    })
    .ok()
    .flatten()
    .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn nexora_ios_release(response: *mut c_char) {
    if !response.is_null() {
        drop(unsafe { CString::from_raw(response) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_session_only_records_completed_visits() {
        let mut store = Some(NexoraDatabase::init_in_memory().unwrap());
        let mut call = |v| dispatch(&mut store, serde_json::from_value(v).unwrap());
        assert!(call(json!({"op":"resolve","input":"javascript:alert(1)"})).is_err());
        call(json!({"op":"engine","name":"brave"})).unwrap();
        let reply = call(json!({"op":"resolve","input":"Rust browser"})).unwrap();
        assert_eq!(
            reply["url"],
            "https://search.brave.com/search?q=Rust+browser"
        );
        assert_eq!(call(json!({"op":"history"})).unwrap()["items"], json!([]));
        let url = "https://example.org/";
        call(json!({"op":"visit","url":url,"title":"Title"})).unwrap();
        call(json!({"op":"toggle","url":url,"title":"Title"})).unwrap();
        assert_eq!(
            call(json!({"op":"history"})).unwrap()["items"][0]["url"],
            url
        );
        call(json!({"op":"clear_history","hours":0})).unwrap();
        assert_eq!(call(json!({"op":"history"})).unwrap()["items"], json!([]));
        assert_eq!(
            call(json!({"op":"bookmarks"})).unwrap()["items"][0]["url"],
            url
        );
    }

    #[test]
    fn simulator_bridge_restores_tabs_and_rejects_invalid_input() {
        let dir = std::env::temp_dir().join(format!(
            "nexora-ios-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let call = |v: Value| -> Option<Value> {
            let input = CString::new(v.to_string()).unwrap();
            let ptr = unsafe { nexora_ios_request(input.as_ptr()) };
            if ptr.is_null() {
                return None;
            }
            let reply = unsafe { serde_json::from_slice(CStr::from_ptr(ptr).to_bytes()) };
            unsafe {
                nexora_ios_release(ptr);
            }
            reply.ok()
        };
        assert!(call(json!({"op":"invalid"})).is_none());
        let open = json!({"op":"open","directory":dir});
        assert_eq!(call(open.clone()).unwrap()["tabs"], json!([]));
        let tabs = json!([{"id":"local","title":"Doc","url":"https://example.org/","active":true}]);
        call(json!({"op":"save_tabs","tabs":tabs})).unwrap();
        assert_eq!(call(open).unwrap()["tabs"], tabs);
        *STORE.lock().unwrap() = None;
        std::fs::remove_dir_all(dir).unwrap();
    }
}
