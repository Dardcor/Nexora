use crate::commands::BrowserAction;
use nexora::{
    navigation::{enforce_https, is_web_url},
    security::NexoraSecurityManager,
    vault::NexoraDatabase,
};
#[cfg(target_os = "windows")]
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};
use std::{error::Error, sync::Arc};
use tao::{event_loop::EventLoopProxy, window::Window};
use wry::{Rect, WebContext, WebView, WebViewBuilder};

#[derive(Clone)]
struct PopupGate {
    db: Arc<NexoraDatabase>,
    security: Arc<NexoraSecurityManager>,
    proxy: EventLoopProxy<BrowserAction>,
    attempts: Arc<parking_lot::Mutex<std::collections::VecDeque<Instant>>>,
}

impl PopupGate {
    fn request(&self, url: String, user_initiated: bool) -> bool {
        if !user_initiated
            || !is_web_url(&url)
            || self.security.shield.should_block_top_level_navigation(&url)
        {
            return false;
        }
        let https_only = self.db.get_setting("https_only", "true") == "true";
        let destination = if url.starts_with("http:") {
            let Some(secure) = enforce_https(&url, https_only) else {
                return false;
            };
            secure
        } else {
            url
        };
        let now = Instant::now();
        let mut attempts = self.attempts.lock();
        while attempts
            .front()
            .is_some_and(|attempt| now.duration_since(*attempt) >= Duration::from_secs(2))
        {
            attempts.pop_front();
        }
        if attempts.len() >= 3
            || self
                .proxy
                .send_event(BrowserAction::OpenLink(destination))
                .is_err()
        {
            return false;
        }
        attempts.push_back(now);
        true
    }
}

pub fn find_in_page_script(query: &str, forward: bool) -> String {
    if query.is_empty() {
        return "window.getSelection && window.getSelection().removeAllRanges();".to_owned();
    }
    let encoded = serde_json::to_string(query).unwrap_or_else(|_| "\"\"".into());
    let backward = if forward { "false" } else { "true" };
    format!("window.find && window.find({encoded}, false, {backward}, true, false, false, false);")
}

pub fn find_in_page(view: &WebView, query: &str, forward: bool) {
    let script = find_in_page_script(query, forward);
    let _ = view.evaluate_script(&script);
}

pub struct Services {
    pub proxy: EventLoopProxy<BrowserAction>,
    pub security: Arc<NexoraSecurityManager>,
    pub db: Arc<NexoraDatabase>,
    #[cfg(target_os = "windows")]
    pub panel_open: Arc<AtomicBool>,
}

pub fn storage_view(
    window: &Window,
    context: &mut WebContext,
    private: bool,
    db: &NexoraDatabase,
) -> Result<WebView, Box<dyn Error>> {
    let view = WebViewBuilder::new_with_web_context(context)
        .with_visible(false)
        .with_incognito(private)
        .with_url("about:blank");
    #[cfg(target_os = "windows")]
    let view = {
        use wry::WebViewBuilderExtWindows;
        view.with_additional_browser_args("")
            .with_browser_extensions_enabled(!private)
    };
    #[cfg(target_os = "macos")]
    let view = {
        use wry::WebViewBuilderExtDarwin;
        if !private {
            if let Some(profile) = db.get_active_profile()? {
                view.with_data_store_identifier(
                    nexora::vault::storage::profile_data_store_identifier(&profile.id),
                )
            } else {
                view
            }
        } else {
            view
        }
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = db;
    let view = view.build_as_child(window)?;
    #[cfg(target_os = "windows")]
    {
        if private && !crate::native_windows::is_private(&view) {
            return Err("The web engine does not support private browsing".into());
        }
        crate::native_windows::set_reputation_checking(
            &view,
            !private && db.get_setting("online_reputation", "false") == "true",
        )?;
    }
    Ok(view)
}

pub fn create(
    window: &Window,
    id: &str,
    url: &str,
    context: &mut WebContext,
    private: bool,
    bounds: Rect,
    services: Services,
) -> Result<WebView, Box<dyn Error>> {
    let Services {
        proxy,
        security,
        db,
        #[cfg(target_os = "windows")]
        panel_open,
    } = services;
    if !is_web_url(url) {
        return Err("Unsupported web address".into());
    }
    let nav_id = id.to_owned();
    let nav_proxy = proxy.clone();
    let nav_db = Arc::clone(&db);
    #[cfg(not(target_os = "windows"))]
    let (load_id, load_proxy) = (id.to_owned(), proxy.clone());
    let title_id = id.to_owned();
    let title_proxy = proxy.clone();
    #[cfg(target_os = "windows")]
    let popup_requests = Arc::new(parking_lot::Mutex::new(std::collections::HashMap::<
        String,
        std::collections::VecDeque<bool>,
    >::new()));
    #[cfg(target_os = "windows")]
    let native_popup_requests = Arc::clone(&popup_requests);
    let download_db = Arc::clone(&db);
    let finish_db = Arc::clone(&db);
    let download_id = id.to_owned();
    let download_proxy = proxy.clone();
    let finish_id = id.to_owned();
    let finish_proxy = proxy.clone();
    let active_downloads: Arc<
        parking_lot::Mutex<std::collections::HashMap<std::path::PathBuf, (String, String)>>,
    > = Arc::new(parking_lot::Mutex::new(std::collections::HashMap::new()));
    let finish_downloads = Arc::clone(&active_downloads);
    let current_url = Arc::new(parking_lot::Mutex::new(url.to_owned()));
    let navigation_url = Arc::clone(&current_url);
    let download_source_url = Arc::clone(&current_url);
    let nav_security = Arc::clone(&security);
    let popup_gate = PopupGate {
        db: Arc::clone(&db),
        security: Arc::clone(&security),
        proxy: proxy.clone(),
        attempts: Arc::new(parking_lot::Mutex::new(std::collections::VecDeque::new())),
    };
    let builder = WebViewBuilder::new_with_web_context(context)
        .with_bounds(bounds)
        .with_incognito(private)
        .with_visible(false)
        .with_devtools(cfg!(debug_assertions))
        .with_url("about:blank");
    #[cfg(not(target_os = "linux"))]
    let builder = {
        let popup_gate = popup_gate;
        builder.with_new_window_req_handler(move |url: String, _| {
            #[cfg(target_os = "windows")]
            let user_initiated =
                crate::native_windows::take_popup_initiation(&popup_requests, &url) == Some(true);
            #[cfg(target_os = "macos")]
            let user_initiated = false;
            let _ = popup_gate.request(url, user_initiated);
            wry::NewWindowResponse::Deny
        })
    };
    let view = builder.with_navigation_handler(move |url| {
        if url == "about:blank" {
            return true;
        }
        if !is_web_url(&url) || nav_security.shield.should_block_top_level_navigation(&url) {
            return false;
        }
        let https_only = nav_db.get_setting("https_only", "true") == "true";
        if url.starts_with("http:") {
            if let Some(secure) =
                enforce_https(&url, https_only).filter(|u| u.starts_with("https:"))
            {
                let _ = nav_proxy.send_event(BrowserAction::NavigateTab {
                    id: nav_id.clone(),
                    url: secure,
                });
                return false;
            }
        }
        *navigation_url.lock() = url.clone();
        let _ = nav_proxy.send_event(BrowserAction::TabNavigated {
            tab_id: nav_id.clone(),
            url,
        });
        true
    });
    #[cfg(not(target_os = "windows"))]
    let view = view.with_permission_handler(|_| wry::PermissionResponse::Default);
    #[cfg(not(target_os = "windows"))]
    let view = view.with_on_page_load_handler(move |event, url| {
        if matches!(event, wry::PageLoadEvent::Finished) && is_web_url(&url) {
            let _ = load_proxy.send_event(BrowserAction::TabLoadFinished {
                tab_id: load_id.clone(),
                url,
            });
        }
    });
    let view = view
        .with_document_title_changed_handler(move |title| {
            let _ = title_proxy.send_event(BrowserAction::TabTitleChanged {
                tab_id: title_id.clone(),
                title,
            });
        })
        .with_download_started_handler(move |url, path| {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("download");
            let target = crate::downloads::unique_download(
                &crate::downloads::download_dir(&download_db),
                name,
            );
            let dl_id = uuid::Uuid::new_v4().to_string();
            let source_page = download_source_url.lock().clone();
            *path = target.clone();
            active_downloads
                .lock()
                .insert(target.clone(), (dl_id.clone(), source_page.clone()));
            let _ = download_db.record_download_full(
                &dl_id,
                &target.file_name().unwrap_or_default().to_string_lossy(),
                &url,
                &target.to_string_lossy(),
                "downloading",
                0,
                "",
                &source_page,
            );
            let _ = download_proxy.send_event(BrowserAction::DownloadActivity {
                tab_id: download_id.clone(),
                active: true,
            });
            true
        })
        .with_download_completed_handler(move |url, path, success| {
            if let Some(path) = path {
                let size = std::fs::metadata(&path).map_or(0, |m| m.len() as i64);
                let status = if success { "completed" } else { "failed" };
                let err = if success { "" } else { "Download interrupted" };
                if let Some((dl_id, source_page)) = finish_downloads.lock().remove(&path) {
                    #[cfg(target_os = "windows")]
                    let err = if success
                        && crate::downloads::mark_of_the_web(&path, &url, &source_page).is_err()
                    {
                        "Windows could not mark the download origin."
                    } else {
                        err
                    };
                    #[cfg(not(target_os = "windows"))]
                    let _ = source_page;
                    let _ = finish_db.update_download_by_id(&dl_id, status, size, err);
                } else {
                    let _ = finish_db.update_download_status(&path.to_string_lossy(), status, size);
                }
            } else {
                let _ = finish_db.update_download_status(&url, "failed", 0);
            }
            let _ = finish_proxy.send_event(BrowserAction::DownloadActivity {
                tab_id: finish_id.clone(),
                active: false,
            });
        });
    #[cfg(target_os = "windows")]
    let view = {
        use wry::WebViewBuilderExtWindows;
        view.with_additional_browser_args("")
            .with_browser_extensions_enabled(!private)
    };
    #[cfg(target_os = "macos")]
    let view = {
        use wry::WebViewBuilderExtDarwin;
        let view = if !private {
            if let Some(profile) = db.get_active_profile()? {
                view.with_data_store_identifier(
                    nexora::vault::storage::profile_data_store_identifier(&profile.id),
                )
            } else {
                view
            }
        } else {
            view
        };
        view.build_as_child(window)?
    };
    #[cfg(not(target_os = "macos"))]
    let view = view.build_as_child(window)?;
    #[cfg(target_os = "linux")]
    {
        use webkit2gtk::{URIRequestExt, WebViewExt};
        use wry::WebViewExtUnix;
        view.webview().connect_create(move |_, action| {
            if let Some(url) = action.request().and_then(|request| request.uri()) {
                let _ = popup_gate.request(url.to_string(), action.is_user_gesture());
            }
            None
        });
    }
    #[cfg(target_os = "windows")]
    {
        if private && !crate::native_windows::is_private(&view) {
            return Err("The web engine does not support private browsing".into());
        }
        crate::native_windows::disable_engine_autofill(&view)?;
        crate::native_windows::set_reputation_checking(
            &view,
            !private && db.get_setting("online_reputation", "false") == "true",
        )?;
        crate::native_windows::watch_navigation(&view, id, proxy.clone(), panel_open)?;
        crate::native_windows::watch_shortcuts(&view, id, proxy.clone())?;
        crate::native_windows::watch_media(&view, id, proxy.clone());
        crate::native_windows::watch_fullscreen(&view, proxy.clone());
        crate::native_windows::watch_resources(&view, id, Arc::clone(&security), proxy.clone())?;
        crate::native_windows::watch_permissions(&view, security, db, proxy)?;
        crate::native_windows::watch_popups(&view, native_popup_requests)?;
    }
    view.load_url(url)?;
    Ok(view)
}
