use crate::{
    commands::BrowserAction as Action,
    desktop::{self, PageHistory},
    native_graphics::NativeGraphics,
    native_ui::{BrowserView, NativeUi},
    tab_webview, window,
};
use nexora::{
    engine::tabs::TabManager,
    navigation::{enforce_https, internal_page, is_web_url, resolve_input},
    NexoraApp,
};
#[cfg(target_os = "windows")]
use std::collections::HashSet;
#[cfg(target_os = "windows")]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_os = "windows")]
use std::sync::Arc;
use std::{
    collections::HashMap,
    error::Error,
    io::Read,
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};
use tao::{
    dpi::{PhysicalPosition, PhysicalSize},
    event::WindowEvent,
    event_loop::EventLoopProxy,
    keyboard::{Key, ModifiersState},
    window::{Fullscreen, Window},
};
use wry::{Rect, WebContext, WebView};

const MAX_CAPTURED_PAGE_BYTES: usize = 16 * 1024 * 1024;

pub struct BrowserWindows {
    pub window: Window,
    pub overlay: Window,
}

fn decode_script_string(result: &str) -> Option<String> {
    serde_json::from_str(result).ok()
}

fn theme_preference(value: &str) -> Option<tao::window::Theme> {
    match value {
        "light" => Some(tao::window::Theme::Light),
        "dark" => Some(tao::window::Theme::Dark),
        _ => None,
    }
}

pub struct Browser {
    pub window: Window,
    graphics: NativeGraphics,
    ui: NativeUi,
    app: NexoraApp,
    tabs: TabManager,
    views: HashMap<String, WebView>,
    sources: HashMap<String, (String, String)>,
    histories: HashMap<String, PageHistory>,
    #[cfg(target_os = "windows")]
    nav_states: HashMap<String, (bool, bool)>,
    #[cfg(target_os = "windows")]
    panel_open: Arc<AtomicBool>,
    audio: HashMap<String, (bool, bool)>,
    #[cfg(target_os = "windows")]
    loading: HashMap<String, u64>,
    downloads: HashMap<String, usize>,
    contexts: WebContext,
    _site_storage_lease: Option<nexora::vault::storage::ProfileSiteLease>,
    #[cfg(target_os = "macos")]
    pending_profile_deletions: HashMap<String, nexora::vault::storage::ProfileSiteDeletion>,
    clearing_view: Option<WebView>,
    proxy: EventLoopProxy<Action>,
    profile: String,
    window_id: String,
    window_profile: Option<String>,
    private: bool,
    saves_session: bool,
    session_save_at: Option<Instant>,
    closed: Vec<String>,
    bounds: Rect,
    layout: (u32, u32, u32),
    overlay_focused: bool,

    shown: Option<String>,
    fullscreen: bool,
    html_fullscreen: bool,
    modifiers: ModifiersState,
    clipboard: Option<arboard::Clipboard>,
    next_repaint: Option<Instant>,
    suggestions: Option<mpsc::Sender<String>>,
    last_query: String,
    online_terms: Vec<String>,
    #[cfg(target_os = "windows")]
    pending_permissions: Vec<(String, String, nexora::security::PermissionKind)>,
    idle: HashMap<String, Instant>,
    #[cfg(target_os = "windows")]
    suspending: HashSet<String>,
    #[cfg(target_os = "windows")]
    suspended: HashSet<String>,
    #[cfg(target_os = "windows")]
    readers: HashMap<String, nexora::engine::nano_reader::ReaderArticle>,
    #[cfg(target_os = "windows")]
    reader_pending: HashMap<String, String>,
    last_sweep: Instant,
    #[cfg(target_os = "windows")]
    pending_blocks: HashMap<String, usize>,
    #[cfg(target_os = "windows")]
    last_block_flush: Instant,
    #[cfg(target_os = "windows")]
    extension_view: Option<WebView>,
    #[cfg(target_os = "windows")]
    extensions: Vec<crate::commands::ExtensionInfo>,
    #[cfg(target_os = "windows")]
    extension_status: String,
    #[cfg(target_os = "windows")]
    extension_busy: bool,
}

impl Browser {
    pub fn new(
        windows: BrowserWindows,
        proxy: EventLoopProxy<Action>,
        private: bool,
        saves_session: bool,
        data_dir: Option<PathBuf>,
        requested_profile: Option<String>,
        launch_url: Option<String>,
    ) -> Result<Self, Box<dyn Error>> {
        let BrowserWindows { window, overlay } = windows;
        let app = NexoraApp::new_for_profile(private, data_dir, requested_profile.as_deref())?;
        if std::env::var_os("NEXORA_UI_TRACE").is_some() {
            eprintln!("ui startup app-ready");
        }
        window.set_theme(theme_preference(&app.db.get_setting("theme", "system")));
        let profile = app
            .db
            .get_active_profile()?
            .map_or_else(|| "prof-default".into(), |p| p.id);
        let window_profile = if private {
            requested_profile
        } else {
            Some(profile.clone())
        };
        let window_id = if saves_session {
            "main".to_owned()
        } else {
            uuid::Uuid::new_v4().to_string()
        };
        let restore = saves_session && app.db.get_setting("startup", "restore") == "restore";
        let (saved, saved_groups) = if restore {
            (
                app.db
                    .get_open_tabs_for_window(Some(&profile), &window_id)?,
                app.db.get_tab_groups().unwrap_or_default(),
            )
        } else {
            (Vec::new(), Vec::new())
        };
        let mut tabs = TabManager::restore_with_groups(&profile, saved, saved_groups);
        let pages = desktop::startup_pages(&app.db, saves_session);
        if let Some(first) = pages.first() {
            let id = tabs.active_id().to_owned();
            tabs.update(&id, |t| {
                t.url.clone_from(first);
                t.title.clone_from(first);
            });
            for page in pages.iter().skip(1) {
                tabs.create(page, page, None);
            }
        }
        let mut histories = HashMap::new();
        for tab in tabs.records() {
            histories
                .entry(tab.id.clone())
                .or_insert_with(PageHistory::default)
                .finish(&tab.url);
        }
        let (contexts, site_storage_lease) = desktop::browsing_context(&app.db, &profile, private)?;
        if std::env::var_os("NEXORA_UI_TRACE").is_some() {
            eprintln!("ui startup context-ready");
        }
        let suggestions = (!private)
            .then(|| desktop::suggestion_worker(std::sync::Arc::clone(&app.db), proxy.clone()));
        #[cfg(target_os = "windows")]
        let panel_open = Arc::new(AtomicBool::new(false));
        if std::env::var_os("NEXORA_UI_TRACE").is_some() {
            eprintln!("ui startup graphics-begin");
        }
        let graphics = NativeGraphics::new(&window, overlay)?;
        if std::env::var_os("NEXORA_UI_TRACE").is_some() {
            eprintln!("ui startup graphics-ready");
        }
        let mut browser = Self {
            window,
            graphics,
            ui: NativeUi::default(),
            app,
            tabs,
            views: HashMap::new(),
            sources: HashMap::new(),
            histories,
            #[cfg(target_os = "windows")]
            nav_states: HashMap::new(),
            #[cfg(target_os = "windows")]
            panel_open,
            audio: HashMap::new(),
            #[cfg(target_os = "windows")]
            loading: HashMap::new(),
            downloads: HashMap::new(),
            contexts,
            _site_storage_lease: site_storage_lease,
            #[cfg(target_os = "macos")]
            pending_profile_deletions: HashMap::new(),
            clearing_view: None,
            proxy,
            profile,
            window_id,
            window_profile,
            private,
            saves_session,
            session_save_at: None,
            closed: Vec::new(),
            bounds: Rect::default(),
            layout: (0, 0, 0),
            overlay_focused: false,

            shown: None,
            fullscreen: false,
            html_fullscreen: false,
            modifiers: ModifiersState::empty(),
            clipboard: arboard::Clipboard::new().ok(),
            next_repaint: None,
            suggestions,
            last_query: String::new(),
            online_terms: Vec::new(),
            #[cfg(target_os = "windows")]
            pending_permissions: Vec::new(),
            idle: HashMap::new(),
            #[cfg(target_os = "windows")]
            suspending: HashSet::new(),
            #[cfg(target_os = "windows")]
            suspended: HashSet::new(),
            #[cfg(target_os = "windows")]
            readers: HashMap::new(),
            #[cfg(target_os = "windows")]
            reader_pending: HashMap::new(),
            last_sweep: Instant::now(),
            #[cfg(target_os = "windows")]
            pending_blocks: HashMap::new(),
            #[cfg(target_os = "windows")]
            last_block_flush: Instant::now(),
            #[cfg(target_os = "windows")]
            extension_view: None,
            #[cfg(target_os = "windows")]
            extensions: Vec::new(),
            #[cfg(target_os = "windows")]
            extension_status: String::new(),
            #[cfg(target_os = "windows")]
            extension_busy: false,
        };
        if let Some(url) = launch_url {
            if browser.tabs.records().len() == 1 {
                browser.navigate(&browser.active(), &url);
            } else {
                browser.new_tab(&url);
            }
        }
        Ok(browser)
    }

    fn active(&self) -> String {
        self.tabs.active_id().to_owned()
    }

    fn url(&self, id: &str) -> Option<&str> {
        self.tabs
            .records()
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.url.as_str())
    }

    pub fn verify_smoke(&self, expects_webview: bool) -> Result<(), Box<dyn Error>> {
        if expects_webview && !self.views.contains_key(&self.active()) {
            return Err("The web view could not be created".into());
        }
        Ok(())
    }

    pub fn capture_next_frame(&mut self, path: PathBuf) {
        self.graphics.capture_next_frame(path);
    }

    pub fn save(&mut self) {
        self.session_save_at = None;
        if self.saves_session {
            if let Err(error) = self.app.db.save_open_tabs_for_window(
                self.tabs.records(),
                &self.profile,
                &self.window_id,
            ) {
                eprintln!("Could not save tab session: {error}");
            }
        }
    }

    pub fn close_webviews(&mut self) {
        #[cfg(target_os = "windows")]
        crate::native_windows::deny_all_permissions();
        self.views.clear();
        self.clearing_view = None;
        self.shown = None;
        #[cfg(target_os = "windows")]
        {
            self.extension_view = None;
            self.pending_permissions.clear();
        }
    }

    pub fn theme_changed(&mut self, _theme: tao::window::Theme) {
        if self.app.db.get_setting("theme", "system") == "system" {
            self.window.request_redraw();
        }
    }

    fn schedule_session_save(&mut self) {
        if self.saves_session && self.session_save_at.is_none() {
            self.session_save_at = Some(Instant::now() + Duration::from_secs(2));
        }
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        self.graphics.resize(size, self.window.scale_factor());
        self.layout = (0, 0, 0);
    }

    pub fn overlay_event(&mut self, event: &WindowEvent<'_>) {
        if matches!(
            event,
            WindowEvent::CursorMoved { .. }
                | WindowEvent::CursorLeft { .. }
                | WindowEvent::MouseInput { .. }
                | WindowEvent::MouseWheel { .. }
                | WindowEvent::Touch(_)
                | WindowEvent::KeyboardInput { .. }
                | WindowEvent::ReceivedImeText(_)
                | WindowEvent::ModifiersChanged(_)
                | WindowEvent::Focused(_)
        ) {
            self.input(event);
            if let WindowEvent::Focused(focused) = event {
                if *focused {
                    self.overlay_focused = true;
                } else if self.overlay_focused && !self.ui.overlays.is_empty() {
                    self.overlay_focused = false;
                    self.ui.close_panel();
                    #[cfg(target_os = "windows")]
                    self.panel_open.store(false, Ordering::Release);
                }
            }
            if let WindowEvent::KeyboardInput { event: key, .. } = event {
                if key.state == tao::event::ElementState::Pressed {
                    self.key(key);
                }
            }
            self.window.request_redraw();
        }
    }

    pub fn overlay_window_id(&self) -> tao::window::WindowId {
        self.graphics.overlay_window_id()
    }

    pub fn input(&mut self, event: &WindowEvent<'_>) {
        if std::env::var_os("NEXORA_UI_TRACE").is_some() {
            match event {
                WindowEvent::CursorMoved { position, .. } => {
                    eprintln!("ui cursor x={} y={}", position.x, position.y);
                }
                WindowEvent::MouseInput { state, button, .. } => {
                    eprintln!("ui pointer state={state:?} button={button:?}");
                }
                WindowEvent::ModifiersChanged(modifiers) => {
                    eprintln!("ui modifiers={modifiers:?}");
                }
                WindowEvent::Focused(focused) => eprintln!("ui window focused={focused}"),
                _ => {}
            }
        }
        if let WindowEvent::ModifiersChanged(modifiers) = event {
            self.modifiers = *modifiers;
        }
        self.graphics.event(event);
        if matches!(
            event,
            WindowEvent::MouseInput {
                state: tao::event::ElementState::Pressed,
                ..
            } | WindowEvent::Touch(tao::event::Touch {
                phase: tao::event::TouchPhase::Started,
                ..
            })
        ) && !self.ui.overlays.is_empty()
            && !self
                .ui
                .overlays
                .iter()
                .any(|rect| rect.contains(self.graphics.pointer()))
        {
            self.overlay_focused = false;
            self.ui.close_panel();
            #[cfg(target_os = "windows")]
            self.panel_open.store(false, Ordering::Release);
        }
        if let WindowEvent::KeyboardInput { event: key, .. } = event {
            let command = if cfg!(target_os = "macos") {
                self.modifiers.super_key()
            } else {
                self.modifiers.control_key()
            };
            if key.state == tao::event::ElementState::Pressed
                && command
                && matches!(&key.logical_key, Key::Character(text) if text.eq_ignore_ascii_case("v"))
            {
                if let Some(text) = self.clipboard.as_mut().and_then(|c| c.get_text().ok()) {
                    self.graphics.paste(text);
                }
            }
        }
    }

    pub fn key(&mut self, event: &tao::event::KeyEvent) {
        let name = format!("{:?}", event.physical_key);
        let key = match &event.logical_key {
            Key::ArrowLeft => 0x25,
            Key::ArrowRight => 0x27,
            Key::Tab => 0x09,
            Key::PageUp => 0x21,
            Key::PageDown => 0x22,
            Key::Home => 0x24,
            _ => match name.as_str() {
                "Tab" => 0x09,
                "PageUp" => 0x21,
                "PageDown" => 0x22,
                "ArrowLeft" => 0x25,
                "ArrowRight" => 0x27,
                "Home" => 0x24,
                "F5" => 0x74,
                "F11" => 0x7a,
                "F12" => 0x7b,
                "Equal" => 0xbb,
                "Minus" => 0xbd,
                "Period" => 0x2e,
                value => value
                    .strip_prefix("Key")
                    .or_else(|| value.strip_prefix("Digit"))
                    .filter(|v| v.len() == 1)
                    .map_or(0, |v| u32::from(v.as_bytes()[0].to_ascii_uppercase())),
            },
        };
        let ctrl = if cfg!(target_os = "macos") {
            self.modifiers.super_key()
        } else {
            self.modifiers.control_key()
        };
        if let Some(action) = nexora::shortcuts::resolve(
            key,
            ctrl,
            self.modifiers.shift_key(),
            self.modifiers.alt_key(),
        ) {
            self.shortcut(action);
        }
    }

    pub fn draw(&mut self) -> Result<(), Box<dyn Error>> {
        let active = self.active();
        let directions = self
            .histories
            .get(&active)
            .map_or((false, false), PageHistory::directions);
        #[cfg(target_os = "windows")]
        let (back, forward) = {
            let (mut back, mut forward) = directions;
            if self.url(&active).is_some_and(is_web_url) {
                if let Some(&(wb, wf)) = self.nav_states.get(&active) {
                    back = back || wb;
                    forward = forward || wf;
                }
            }
            (back, forward)
        };
        #[cfg(not(target_os = "windows"))]
        let (back, forward) = directions;
        let had_overlay = !self.ui.overlays.is_empty();
        let mut height = 0.0;
        let mut actions = Vec::new();
        #[cfg(target_os = "windows")]
        let reader = self.readers.get(&active);
        #[cfg(not(target_os = "windows"))]
        let reader = None;
        #[cfg(target_os = "windows")]
        let loading = self.loading.contains_key(&self.active());
        let (copied, repaint) = {
            let ui = &mut self.ui;
            let view = BrowserView {
                tabs: &self.tabs,
                db: &self.app.db,
                security: &self.app.security,
                private: self.private,
                can_back: back,
                can_forward: forward,
                system_dark: self.window.theme() == tao::window::Theme::Dark,
                audio: &self.audio,
                #[cfg(target_os = "windows")]
                loading,
                reader,
                source: self.sources.get(&active),
                online_terms: &self.online_terms,
                online_query: &self.last_query,
                active_downloads: self.downloads.values().sum(),
                #[cfg(target_os = "windows")]
                pending_permission: self.pending_permissions.first(),
                #[cfg(target_os = "windows")]
                extensions: &self.extensions,
                #[cfg(target_os = "windows")]
                extension_status: &self.extension_status,
                #[cfg(target_os = "windows")]
                extension_busy: self.extension_busy,
            };
            #[cfg(target_os = "windows")]
            let panel_open = Arc::clone(&self.panel_open);
            self.graphics.draw(&self.window, |ctx| {
                (height, actions) = ui.draw(ctx, view);
                #[cfg(target_os = "windows")]
                panel_open.store(!ui.overlays.is_empty(), Ordering::Release);
                ui.overlays.clone()
            })?
        };
        if self.ui.overlays.is_empty() {
            self.overlay_focused = false;
        }
        #[cfg(target_os = "windows")]
        if !self.ui.extensions_open() && !self.extension_busy {
            self.extension_view = None;
        }
        self.next_repaint = Instant::now().checked_add(repaint);
        if !copied.is_empty() {
            if let Some(clipboard) = self.clipboard.as_mut() {
                let _ = clipboard.set_text(copied);
            }
        }
        let size = self.window.inner_size();
        let toolbar = if (self.fullscreen || self.html_fullscreen)
            && self.url(&active).is_some_and(is_web_url)
        {
            0
        } else {
            (height * self.window.scale_factor() as f32).round() as u32
        }
        .min(size.height);
        let layout = (size.width, size.height, toolbar);
        let resized = self.layout != layout;
        if resized {
            self.layout = layout;
            self.bounds = Rect {
                position: PhysicalPosition::new(0, toolbar as i32).into(),
                size: PhysicalSize::new(size.width, size.height.saturating_sub(toolbar)).into(),
            };
            if let Some(view) = self.shown.as_ref().and_then(|id| self.views.get(id)) {
                let _ = view.set_bounds(self.bounds);
            }
        }
        if std::env::var_os("NEXORA_UI_TRACE").is_some() {
            eprintln!(
                "ui draw overlays={} window={}x{} scale={} toolbar={} view={}x{}",
                self.ui.overlays.len(),
                size.width,
                size.height,
                self.window.scale_factor(),
                toolbar,
                size.width,
                size.height.saturating_sub(toolbar)
            );
        }
        if std::env::var_os("NEXORA_UI_TRACE").is_some() {
            eprintln!("ui sync-view begin");
        }
        self.sync_view();
        if std::env::var_os("NEXORA_UI_TRACE").is_some() {
            eprintln!("ui sync-view done");
        }
        if !had_overlay && !self.ui.overlays.is_empty() {
            if let Some(view) = self.shown.as_ref().and_then(|id| self.views.get(id)) {
                let _ = view.focus_parent();
            }
        }
        let changed = !actions.is_empty();
        for action in actions {
            if self.handle(action) {
                let _ = self.proxy.send_event(Action::CloseWindow);
            }
        }
        if changed {
            self.window.request_redraw();
        }
        let query = self
            .ui
            .suggestion_query()
            .filter(|query| {
                nexora::navigation::allow_suggestions(
                    query,
                    self.app.db.get_setting("online_suggestions", "false") == "true",
                    self.private,
                )
            })
            .unwrap_or_default()
            .to_owned();
        if query != self.last_query {
            self.last_query.clone_from(&query);
            self.online_terms.clear();
            if let Some(worker) = &self.suggestions {
                let _ = worker.send(query);
            }
        }
        if std::env::var_os("NEXORA_UI_TRACE").is_some() {
            eprintln!("ui browser draw complete");
        }
        Ok(())
    }

    pub fn next_wakeup(&self) -> Instant {
        let sweep = Instant::now() + Duration::from_secs(60);
        self.next_repaint
            .into_iter()
            .chain(self.session_save_at)
            .fold(sweep, Instant::min)
    }

    pub fn repaint_if_due(&mut self) {
        if self
            .session_save_at
            .is_some_and(|time| time <= Instant::now())
        {
            self.save();
        }
        if self.next_repaint.is_some_and(|time| time <= Instant::now()) {
            self.next_repaint = None;
            self.window.request_redraw();
        }
    }

    fn sync_view(&mut self) {
        let id = self.active();
        let Some(url) = self.url(&id).map(str::to_owned) else {
            return;
        };
        #[cfg(target_os = "windows")]
        let reader_active = self.readers.contains_key(&id);
        #[cfg(not(target_os = "windows"))]
        let reader_active = false;
        let should_show = is_web_url(&url) && !reader_active && !self.sources.contains_key(&id);
        if should_show && !self.views.contains_key(&id) {
            let created = tab_webview::create(
                &self.window,
                &id,
                &url,
                &mut self.contexts,
                self.private,
                self.bounds,
                tab_webview::Services {
                    proxy: self.proxy.clone(),
                    security: self.app.security.clone(),
                    db: self.app.db.clone(),
                    #[cfg(target_os = "windows")]
                    panel_open: Arc::clone(&self.panel_open),
                },
            );
            match created {
                Ok(view) => {
                    let _ = view.zoom(f64::from(desktop::site_zoom(&self.app.db, &url)) / 100.0);
                    self.views.insert(id.clone(), view);
                }
                Err(error) => {
                    self.tabs.update(&id, |t| {
                        t.url = "nexora://home".into();
                        t.title = "Nexora Home".into();
                    });
                    self.histories
                        .entry(id)
                        .or_default()
                        .finish("nexora://home");
                    self.ui
                        .notify(format!("Could not open the web engine: {error}"));
                    self.window.request_redraw();
                    return;
                }
            }
        }
        let target = should_show.then_some(id);
        if self.shown != target {
            if let Some(previous) = self.shown.as_ref().and_then(|id| self.views.get(id)) {
                if target.is_none() {
                    let _ = previous.focus_parent();
                }
                let _ = previous.set_visible(false);
            }
            if let Some(view) = target.as_ref().and_then(|id| self.views.get(id)) {
                let _ = view.set_bounds(self.bounds);
                let _ = view.set_visible(true);
            }

            self.shown = target;
        }
        for tab in self.tabs.records() {
            if !is_web_url(&tab.url) && !self.downloads.contains_key(&tab.id) {
                self.views.remove(&tab.id);
                self.audio.remove(&tab.id);
                self.idle.remove(&tab.id);
                #[cfg(target_os = "windows")]
                {
                    self.loading.remove(&tab.id);
                    self.suspended.remove(&tab.id);
                    self.suspending.remove(&tab.id);
                }
            }
        }
    }

    fn clear_site_data(&mut self) -> bool {
        #[cfg(target_os = "windows")]
        if self.clearing_view.is_some() {
            return false;
        }
        if self.clearing_view.is_none() {
            match tab_webview::storage_view(
                &self.window,
                &mut self.contexts,
                self.private,
                &self.app.db,
            ) {
                Ok(view) => self.clearing_view = Some(view),
                Err(_) => return false,
            }
        }
        let Some(view) = self.clearing_view.as_ref() else {
            return false;
        };
        #[cfg(target_os = "windows")]
        let started = crate::native_windows::clear_site_data(view, self.proxy.clone());
        #[cfg(not(target_os = "windows"))]
        let started = view.clear_all_browsing_data().is_ok();
        #[cfg(target_os = "windows")]
        if !started {
            self.clearing_view = None;
        }
        started
    }

    fn resolve(&self, raw: &str) -> Option<String> {
        let url = resolve_input(raw, &self.app.db.get_setting("search_engine", "google"))?;
        if internal_page(&url) {
            if self.private && url == "nexora://passwords" {
                return None;
            }
            return Some(url);
        }
        let clean = self.app.security.inspect_and_filter_url(&url)?;
        enforce_https(
            &clean,
            self.app.db.get_setting("https_only", "true") == "true",
        )
    }

    fn navigate(&mut self, id: &str, raw: &str) {
        let Some(url) = self.resolve(raw) else {
            self.ui.notify("This address could not be opened.");
            return;
        };
        self.navigate_resolved(id, &url, true);
    }

    fn navigate_resolved(&mut self, id: &str, url: &str, remember: bool) {
        let Some(old) = self.url(id).map(str::to_owned) else {
            return;
        };
        #[cfg(target_os = "windows")]
        {
            self.readers.remove(id);
            self.reader_pending.remove(id);
        }
        if is_web_url(url) {
            if let Some(view) = self.views.get(id) {
                if view.load_url(url).is_err() {
                    self.ui.notify("Could not load this address.");
                    return;
                }
                let _ = view.zoom(f64::from(desktop::site_zoom(&self.app.db, url)) / 100.0);
            }
        }
        if remember && old != url {
            self.histories.entry(id.to_owned()).or_default().begin(url);
        }
        if !is_web_url(url) {
            self.histories.entry(id.to_owned()).or_default().finish(url);
        }
        self.tabs.update(id, |t| {
            t.url = url.to_owned();
            t.title = desktop::tab_title(url).to_owned();
            t.favicon.clear();
        });
        self.sources.remove(id);
        self.ui.close_panel();
        self.save();
    }

    fn new_tab(&mut self, raw: &str) {
        self.new_tab_after(raw, None);
    }

    fn new_tab_after(&mut self, raw: &str, after: Option<&str>) {
        if after.is_some_and(|id| !self.tabs.records().iter().any(|tab| tab.id == id)) {
            return;
        }
        let Some(url) = self.resolve(raw) else {
            self.ui.notify("This address could not be opened.");
            return;
        };
        let title = desktop::tab_title(&url);
        let id = self.tabs.create(&url, title, after);
        self.histories.entry(id).or_default().finish(&url);
        self.ui.close_panel();
        if url == "nexora://home" {
            self.ui.focus_address();
        }
        self.save();
    }

    fn switch(&mut self, id: &str) {
        if !self.tabs.select(id) {
            return;
        }
        self.idle.remove(id);
        #[cfg(target_os = "windows")]
        {
            self.suspended.remove(id);
            if let Some(view) = self.views.get(id) {
                crate::native_windows::resume(view);
            }
        }
        self.ui.close_panel();
        self.save();
    }

    fn close(&mut self, id: &str) -> bool {
        if !self.tabs.records().iter().any(|tab| tab.id == id) {
            return false;
        }
        if self.tabs.records().len() == 1 {
            self.save();
            return true;
        }
        if let Some(tab) = self.tabs.records().iter().find(|tab| tab.id == id).cloned() {
            if is_web_url(&tab.url) {
                if self.private {
                    self.closed.push(tab.url);
                    if self.closed.len() > 50 {
                        self.closed.remove(0);
                    }
                } else {
                    let _ = self.app.db.push_closed_tab(&tab);
                }
            }
        }
        if self.tabs.close(id) {
            self.views.remove(id);
            self.sources.remove(id);
            self.histories.remove(id);
            #[cfg(target_os = "windows")]
            {
                self.loading.remove(id);
                self.nav_states.remove(id);
            }
            self.audio.remove(id);
            self.downloads.remove(id);
            self.idle.remove(id);
            #[cfg(target_os = "windows")]
            {
                self.readers.remove(id);
                self.reader_pending.remove(id);
            }
            if self.shown.as_deref() == Some(id) {
                self.shown = None;
            }
            #[cfg(target_os = "windows")]
            {
                self.suspended.remove(id);
                self.suspending.remove(id);
            }
            self.switch(&self.active());
        }
        false
    }

    fn step(&mut self, forward: bool) {
        let id = self.active();
        let old = self.url(&id).unwrap_or_default().to_owned();
        let Some(url) = self.histories.get_mut(&id).and_then(|h| h.step(forward)) else {
            return;
        };
        #[cfg(target_os = "windows")]
        if is_web_url(&old) && is_web_url(&url) {
            if let Some(view) = self.views.get(&id).filter(|view| {
                crate::native_windows::state(view)
                    .is_some_and(|(_, back, next)| if forward { next } else { back })
            }) {
                crate::native_windows::go(view, forward);
                self.tabs.update(&id, |tab| tab.url = url);
                return;
            }
        }
        #[cfg(not(target_os = "windows"))]
        let _ = old;
        self.navigate_resolved(&id, &url, false);
    }

    fn reload(&mut self, hard: bool) {
        let id = self.tabs.active_id();
        let Some(target) = self.url(id) else { return };
        if !is_web_url(target) {
            self.ui.refresh_page();
            self.window.request_redraw();
            return;
        }
        if let Some(view) = self.views.get(id) {
            #[cfg(target_os = "windows")]
            if crate::native_windows::state(view)
                .is_some_and(|(source, _, _)| source.is_empty() || source == "about:blank")
            {
                if view.load_url(target).is_err() {
                    self.ui.notify("Could not reload this address.");
                }
                return;
            }
            #[cfg(target_os = "windows")]
            if hard {
                crate::native_windows::hard_reload(view);
                return;
            }
            #[cfg(not(target_os = "windows"))]
            let _ = hard;
            #[cfg(target_os = "windows")]
            crate::native_windows::reload(view);
            #[cfg(not(target_os = "windows"))]
            if let Ok(url) = view.url() {
                let _ = view.load_url(&url);
            }
        }
    }

    fn update_web_url(&mut self, id: &str, url: &str) {
        if !is_web_url(url) || !self.url(id).is_some_and(is_web_url) {
            return;
        }
        if self.url(id) != Some(url) {
            #[cfg(target_os = "windows")]
            {
                self.readers.remove(id);
                self.reader_pending.remove(id);
            }
            self.histories.entry(id.to_owned()).or_default().begin(url);
            self.tabs.update(id, |t| {
                t.url = url.to_owned();
                t.favicon.clear();
            });
        }
    }

    pub(crate) fn shortcut(&mut self, action: &str) {
        if std::env::var_os("NEXORA_UI_TRACE").is_some() {
            eprintln!("ui shortcut={action}");
        }
        let active = self.active();
        let command = match action {
            "new_tab" => Some(Action::NewTab("nexora://home".into())),
            "reopen_closed_tab" => Some(Action::ReopenClosedTab),
            "new_window" => Some(Action::NewWindow),
            "new_incognito" => Some(Action::NewPrivateWindow),
            "close_tab" => Some(Action::CloseTab(active)),
            "close_window" => Some(Action::CloseWindow),
            "go_back" => Some(Action::GoBack),
            "go_forward" => Some(Action::GoForward),
            "reload" => Some(Action::Reload),
            "hard_reload" => Some(Action::HardReload),
            "history" | "downloads" | "bookmarks" => {
                Some(Action::Navigate(format!("nexora://{action}")))
            }
            "home" => Some(Action::Navigate(
                self.app.db.get_setting("home_page", "nexora://home"),
            )),
            "print" => Some(Action::Print),
            "save_page" => Some(Action::SavePage),
            "view_source" => Some(Action::ViewSource),
            "find" => {
                self.ui.show_find();
                None
            }
            "find_next" => Some(Action::FindStep(true)),
            "find_previous" => Some(Action::FindStep(false)),
            #[cfg(target_os = "windows")]
            "reader_mode" => Some(Action::ToggleReader),
            "fullscreen" => Some(Action::ToggleFullscreen),
            "devtools" => Some(Action::DevTools),
            "focus_omnibox" => {
                self.ui.focus_address();
                if let Some(view) = self.views.get(&active) {
                    let _ = view.focus_parent();
                }
                None
            }
            "more_menu" => {
                self.ui.show_menu();
                None
            }
            "search_tabs" => {
                self.ui.show_tabs();
                None
            }
            "profile" => {
                self.ui.show_profile();
                None
            }
            "clear_browsing_data" => {
                self.ui.clear_data();
                None
            }
            "bookmark_current" => {
                self.bookmark_current();
                None
            }
            "bookmarks_bar" => {
                let visible = self.app.db.get_setting("show_bookmarks_bar", "false") != "true";
                Some(Action::SetSetting(
                    "show_bookmarks_bar".into(),
                    visible.to_string(),
                ))
            }
            "next_tab" | "previous_tab" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                let tabs = self.tabs.records();
                let current = tabs.iter().position(|t| t.is_active).unwrap_or(0);
                let index = match action {
                    "next_tab" => (current + 1) % tabs.len(),
                    "previous_tab" => (current + tabs.len() - 1) % tabs.len(),
                    "9" => tabs.len() - 1,
                    _ => action
                        .parse::<usize>()
                        .unwrap_or(1)
                        .saturating_sub(1)
                        .min(tabs.len() - 1),
                };
                Some(Action::SwitchTab(tabs[index].id.clone()))
            }
            "zoom_in" | "zoom_out" | "zoom_reset" => {
                let level = self
                    .url(&active)
                    .map_or(100, |url| desktop::site_zoom(&self.app.db, url));
                Some(Action::SetZoom(match action {
                    "zoom_in" => (level + 10).min(500),
                    "zoom_out" => level.saturating_sub(10).max(25),
                    _ => 100,
                }))
            }
            _ => None,
        };
        if let Some(command) = command {
            if self.handle(command) {
                let _ = self.proxy.send_event(Action::CloseWindow);
            }
        }
        self.window.request_redraw();
    }

    fn bookmark_current(&mut self) {
        let id = self.active();
        if let Some(tab) = self.tabs.records().iter().find(|t| t.id == id) {
            if is_web_url(&tab.url) {
                self.ui.open_bookmark(&tab.url, &tab.title, &self.app.db);
            }
        }
    }

    pub fn sweep(&mut self) {
        if self.last_sweep.elapsed() < Duration::from_secs(60) {
            return;
        }
        self.last_sweep = Instant::now();
        #[cfg(target_os = "windows")]
        self.flush_blocks();
        if self.app.db.get_setting("memory_saver", "true") != "true" {
            return;
        }
        let active = self.active();
        let freezer = nexora::engine::tab_freezer::TabFreezer::new(Duration::from_secs(300));
        for tab in self.tabs.records() {
            let is_active = tab.id == active;
            let audible = self
                .audio
                .get(&tab.id)
                .map_or(!cfg!(target_os = "windows"), |audio| audio.0);
            let downloading = self.downloads.contains_key(&tab.id);
            if is_active || audible || downloading || tab.pinned {
                self.idle.remove(&tab.id);
                continue;
            }
            let since = self.idle.entry(tab.id.clone()).or_insert_with(Instant::now);
            let inactive_for = since.elapsed();
            if !freezer.eligible(inactive_for, is_active, audible, downloading) {
                continue;
            }
            #[cfg(target_os = "windows")]
            {
                if self.suspended.contains(&tab.id) || self.suspending.contains(&tab.id) {
                    if self.suspended.contains(&tab.id) && inactive_for >= Duration::from_secs(1800)
                    {
                        self.views.remove(&tab.id);
                        self.suspended.remove(&tab.id);
                        self.suspending.remove(&tab.id);
                        self.idle.remove(&tab.id);
                    }
                    continue;
                }
                if let Some(view) = self.views.get(&tab.id) {
                    if crate::native_windows::suspend(view, &tab.id, self.proxy.clone()) {
                        self.suspending.insert(tab.id.clone());
                    }
                }
            }
        }
    }

    pub fn handle(&mut self, action: Action) -> bool {
        match action {
            Action::Navigate(url) => self.navigate(&self.active(), &url),
            Action::NavigateTab { id, url } => self.navigate(&id, &url),
            Action::NewTab(url) => self.new_tab(&url),
            Action::NewTabAfter { id, url } => self.new_tab_after(&url, Some(&id)),
            Action::CloseTab(id) => return self.close(&id),
            Action::SwitchTab(id) => self.switch(&id),
            Action::MoveTab { id, index } => {
                self.tabs.move_to(&id, index);
                self.save();
            }
            Action::PinTab { id, pinned } => {
                self.tabs.set_pinned(&id, pinned);
                #[cfg(target_os = "windows")]
                if pinned {
                    self.resume_protected_tab(&id);
                }
                self.save();
            }
            Action::ReloadTab(id) => {
                if id == self.active() {
                    self.reload(false);
                } else if let Some(view) = self.views.get(&id) {
                    #[cfg(target_os = "windows")]
                    crate::native_windows::reload(view);
                    #[cfg(not(target_os = "windows"))]
                    if let Ok(url) = view.url() {
                        let _ = view.load_url(&url);
                    }
                }
            }
            Action::CreateTabGroup {
                tab_id,
                title,
                color,
            } => {
                if let Some(group) = self.tabs.create_group(&tab_id, &title, &color) {
                    if self.saves_session {
                        let _ = self.app.db.save_tab_group(&group);
                    }
                    self.save();
                }
            }
            Action::UpdateTabGroup { id, title, color } => {
                if let Some(group) = self.tabs.update_group(&id, &title, &color) {
                    if self.saves_session {
                        let _ = self.app.db.save_tab_group(&group);
                    }
                    self.save();
                }
            }
            Action::ToggleGroupCollapsed(id) => {
                if let Some(group) = self.tabs.toggle_group_collapsed(&id) {
                    if self.saves_session {
                        let _ = self.app.db.save_tab_group(&group);
                    }
                }
            }
            Action::SetTabGroup { tab_id, group_id } => {
                if self.tabs.set_tab_group(&tab_id, group_id.as_deref()) {
                    self.save();
                }
            }
            Action::DeleteTabGroup(id) => {
                if self.tabs.delete_group(&id) {
                    if self.saves_session {
                        let _ = self.app.db.delete_tab_group(&id);
                    }
                    self.save();
                }
            }
            #[cfg(target_os = "windows")]
            Action::MuteTab { id, muted } => {
                if let Some(view) = self.views.get(&id) {
                    crate::native_windows::set_muted(view, muted);
                }
            }
            Action::GoBack => self.step(false),
            Action::GoForward => self.step(true),
            Action::Reload => self.reload(false),
            Action::HardReload => self.reload(true),
            #[cfg(target_os = "windows")]
            Action::StopLoading => {
                let id = self.active();
                if let Some(view) = self.views.get(&id) {
                    if crate::native_windows::stop(view).is_ok() {
                        self.loading.remove(&id);
                    }
                }
            }
            #[cfg(target_os = "windows")]
            Action::LoadStarted { tab_id, navigation } => {
                if self.views.contains_key(&tab_id) && self.url(&tab_id).is_some_and(is_web_url) {
                    self.loading.insert(tab_id, navigation);
                }
            }
            #[cfg(target_os = "windows")]
            Action::LoadEnded {
                tab_id,
                navigation,
                url,
            } => {
                if self.loading.get(&tab_id) == Some(&navigation) {
                    self.loading.remove(&tab_id);
                    if let Some(url) = url {
                        return self.handle(Action::TabLoadFinished { tab_id, url });
                    }
                }
            }
            Action::ReopenClosedTab => {
                if self.private {
                    if let Some(url) = self.closed.pop() {
                        self.new_tab(&url);
                    }
                } else if let Ok(Some(item)) = self.app.db.pop_closed_tab() {
                    self.new_tab(&item.url);
                }
            }
            Action::NewWindow => {
                if !window::spawn_new_window(false, self.window_profile.as_deref()) {
                    self.ui.notify("Could not open a window.");
                }
            }
            Action::NewPrivateWindow => {
                if !window::spawn_new_window(true, self.window_profile.as_deref()) {
                    self.ui.notify("Could not open a private window.");
                }
            }
            Action::CloseWindow => {
                self.save();
                return true;
            }
            #[cfg(target_os = "windows")]
            Action::MinimizeWindow => self.window.set_minimized(true),
            #[cfg(target_os = "windows")]
            Action::MaximizeWindow => self.window.set_maximized(!self.window.is_maximized()),
            #[cfg(target_os = "windows")]
            Action::DragWindow => {
                let _ = self.window.drag_window();
            }
            Action::ToggleFullscreen => {
                self.fullscreen = !self.fullscreen;
                self.window
                    .set_fullscreen(self.fullscreen.then_some(Fullscreen::Borderless(None)));
            }
            #[cfg(target_os = "windows")]
            Action::HtmlFullscreenChanged(active) => {
                self.html_fullscreen = active;
                self.window.set_fullscreen(
                    (self.fullscreen || self.html_fullscreen)
                        .then_some(Fullscreen::Borderless(None)),
                );
            }
            Action::Print => {
                if let Some(view) = self.shown.as_ref().and_then(|id| self.views.get(id)) {
                    let _ = view.print();
                }
            }
            Action::SavePage => {
                let id = self.active();
                if let (Some(_origin), Some(view)) = (
                    self.url(&id)
                        .filter(|url| is_web_url(url))
                        .map(str::to_owned),
                    self.views.get(&id),
                ) {
                    let title = self
                        .tabs
                        .records()
                        .iter()
                        .find(|tab| tab.id == id)
                        .map_or("page", |tab| tab.title.as_str());
                    let safe: String = title
                        .chars()
                        .map(|character| {
                            if character.is_alphanumeric()
                                || character == ' '
                                || character == '-'
                                || character == '_'
                            {
                                character
                            } else {
                                '_'
                            }
                        })
                        .take(64)
                        .collect();
                    let name = format!(
                        "{}.html",
                        if safe.trim().is_empty() {
                            "page"
                        } else {
                            safe.trim()
                        }
                    );
                    let target = crate::downloads::unique_download(
                        &crate::downloads::download_dir(&self.app.db),
                        &name,
                    );
                    let path = target.display().to_string();
                    let proxy = self.proxy.clone();
                    let callback_target = target.clone();
                    let result = view.evaluate_script_with_callback(
                        "document.documentElement ? document.documentElement.outerHTML : \"\"",
                        move |result| {
                            let target = callback_target.clone();
                            let proxy = proxy.clone();
                            std::thread::spawn(move || {
                                let success = decode_script_string(&result).is_some_and(|html| {
                                    html.len() <= MAX_CAPTURED_PAGE_BYTES
                                        && std::fs::write(&target, html).is_ok()
                                });
                                let _ = proxy.send_event(Action::PageSaved {
                                    path: target.display().to_string(),
                                    success,
                                });
                            });
                        },
                    );
                    if result.is_ok() {
                        self.ui.notify(format!("Saving page to {path}"));
                    } else {
                        self.ui.notify("Could not save this page.");
                    }
                } else {
                    self.ui.notify("Open a web page before saving it.");
                }
            }
            Action::CopyUrl => {
                let id = self.active();
                if let Some(url) = self.url(&id).map(str::to_owned) {
                    if let Some(clipboard) = self.clipboard.as_mut() {
                        let _ = clipboard.set_text(url);
                        self.ui.notify("Page URL copied to clipboard.");
                    }
                }
            }
            Action::ViewSource => {
                let id = self.active();
                if let (Some(origin), Some(view)) = (
                    self.url(&id)
                        .filter(|url| is_web_url(url))
                        .map(str::to_owned),
                    self.views.get(&id),
                ) {
                    let proxy = self.proxy.clone();
                    let source_tab = id.clone();
                    if view
                        .evaluate_script_with_callback(
                            "document.documentElement ? document.documentElement.outerHTML : \"\"",
                            move |result| {
                                if let Some(source) = decode_script_string(&result)
                                    .filter(|source| source.len() <= MAX_CAPTURED_PAGE_BYTES)
                                {
                                    let _ = proxy.send_event(Action::ViewSourceReady {
                                        tab_id: source_tab.clone(),
                                        origin: origin.clone(),
                                        source,
                                    });
                                }
                            },
                        )
                        .is_err()
                    {
                        self.ui.notify("Could not read this page source.");
                    }
                } else {
                    self.ui.notify("Open a web page before viewing its source.");
                }
            }
            Action::DevTools => {
                if cfg!(debug_assertions) {
                    if let Some(view) = self.shown.as_ref().and_then(|id| self.views.get(id)) {
                        view.open_devtools();
                    }
                }
            }
            Action::FindInPage(query) => {
                let id = self.active();
                self.ui.set_find_query(query.clone());
                if let Some(view) = self.views.get(&id) {
                    crate::tab_webview::find_in_page(view, &query, true);
                }
            }
            Action::FindStep(forward) => {
                let query = self.ui.find_query().to_owned();
                let id = self.active();
                if !query.is_empty() {
                    if let Some(view) = self.views.get(&id) {
                        crate::tab_webview::find_in_page(view, &query, forward);
                    }
                }
            }
            #[cfg(target_os = "windows")]
            Action::DismissPanel(id) => {
                if self.shown.as_ref() == Some(&id) {
                    self.ui.close_panel();
                    self.panel_open.store(false, Ordering::Release);
                }
            }
            Action::FindClose => {
                let id = self.active();
                self.ui.hide_find();
                if let Some(view) = self.views.get(&id) {
                    crate::tab_webview::find_in_page(view, "", true);
                }
            }
            #[cfg(target_os = "windows")]
            Action::ToggleReader => {
                let id = self.active();
                if self.readers.remove(&id).is_none() {
                    if let Some(url) = self.url(&id).filter(|u| is_web_url(u)).map(str::to_owned) {
                        if self.views.get(&id).is_some_and(|view| {
                            crate::native_windows::read_document(
                                view,
                                &id,
                                &url,
                                self.proxy.clone(),
                            )
                        }) {
                            self.reader_pending.insert(id, url);
                        } else {
                            self.ui.notify("Could not read this page.");
                        }
                    }
                }
            }
            #[cfg(target_os = "windows")]
            Action::ReaderReady {
                tab_id,
                url,
                article,
            } => {
                if self.reader_pending.remove(&tab_id).as_deref() == Some(&url)
                    && self.url(&tab_id) == Some(&url)
                {
                    if let Some(article) = article {
                        self.readers.insert(tab_id, article);
                    } else {
                        self.ui.notify("No readable content was found.");
                    }
                }
            }
            Action::SetZoom(level) => {
                let id = self.active();
                if let Some(key) = self.url(&id).and_then(desktop::zoom_key) {
                    let level = level.clamp(25, 500);
                    let _ = self.app.db.set_setting(&key, &level.to_string());
                    if let Some(view) = self.views.get(&id) {
                        let _ = view.zoom(f64::from(level) / 100.0);
                    }
                }
            }
            Action::SetSetting(key, value) => {
                if desktop::valid_setting(&key, &value, self.private)
                    && self.app.db.set_setting(&key, &value).is_ok()
                {
                    if key == "shield_enabled" {
                        self.app.security.shield.set_enabled(value == "true");
                    }
                    #[cfg(target_os = "windows")]
                    if key == "memory_saver" && value == "false" {
                        let ids: Vec<_> = self.suspended.iter().cloned().collect();
                        for id in ids {
                            self.resume_protected_tab(&id);
                        }
                    }
                    if key == "theme" {
                        self.window.set_theme(theme_preference(&value));
                    }
                    #[cfg(target_os = "windows")]
                    if key == "online_reputation" {
                        let enabled = value == "true";
                        let mut failed = false;
                        for view in self
                            .views
                            .values()
                            .chain(self.clearing_view.iter())
                            .chain(self.extension_view.iter())
                        {
                            failed |= crate::native_windows::set_reputation_checking(view, enabled)
                                .is_err();
                        }
                        if failed {
                            self.ui.notify("Could not update SmartScreen on every open tab. Reopen Nexora to apply the setting.");
                        }
                    }
                } else {
                    self.ui
                        .notify("Could not save that setting. Check the value.");
                }
            }
            Action::Suggestions(query, terms) => {
                if query == self.last_query
                    && !self.private
                    && self.app.db.get_setting("online_suggestions", "false") == "true"
                {
                    self.online_terms = terms;
                }
            }
            Action::SetSiteShield { origin, enabled } => {
                if !self
                    .app
                    .security
                    .shield
                    .set_site_enabled_persisted(&self.app.db, &origin, enabled)
                    .unwrap_or(false)
                {
                    self.ui.notify("Could not save the site setting.");
                }
            }
            Action::AddBlockRule(rule) => {
                if let Some(normalized) = self.app.security.shield.add_blocked_domain(&rule) {
                    if !self.private {
                        let _ = self.app.db.add_custom_block_rule(&normalized);
                    }
                    self.ui.notify(format!("Added block rule: {normalized}"));
                } else {
                    self.ui
                        .notify("Enter a valid domain or EasyList ||domain^ rule.");
                }
            }
            Action::RemoveBlockRule(rule) => {
                self.app.security.shield.remove_blocked_domain(&rule);
                if !self.private {
                    let _ = self.app.db.remove_custom_block_rule(&rule);
                }
            }
            Action::ImportFilterList(path) => {
                let result = (|| -> Result<usize, Box<dyn Error>> {
                    let mut data = String::new();
                    std::fs::File::open(path)?
                        .take(5_000_000)
                        .read_to_string(&mut data)?;
                    let added = self.app.security.shield.import_filter_list(&data);
                    if !self.private {
                        for rule in &added {
                            let _ = self.app.db.add_custom_block_rule(rule);
                        }
                    }
                    Ok(added.len())
                })();
                self.ui.notify(match result {
                    Ok(n) => format!("Imported {n} domain rules into Nexora Shield."),
                    Err(_) => "Could not read filter list file.".into(),
                });
            }
            Action::SaveBookmark { url, title, folder } => {
                if is_web_url(&url) && title.len() <= 4096 && folder.len() <= 1024 {
                    let name = if title.trim().is_empty() {
                        &url
                    } else {
                        &title
                    };
                    let folder = if folder.trim().is_empty()
                        || folder.eq_ignore_ascii_case(nexora::vault::BOOKMARKS_BAR_FOLDER)
                    {
                        nexora::vault::BOOKMARKS_BAR_FOLDER
                    } else {
                        folder.trim()
                    };
                    if self.app.db.add_bookmark(&url, name, folder).is_err() {
                        self.ui.notify("Could not save the bookmark.");
                    }
                } else {
                    self.ui.notify("Enter a valid website address.");
                }
            }
            Action::RemoveBookmark(url) => {
                let _ = self.app.db.remove_bookmark(&url);
            }
            Action::RenameBookmarkFolder { old_name, new_name } => {
                let _ = self.app.db.rename_bookmark_folder(&old_name, &new_name);
            }
            Action::DeleteBookmarkFolder(folder) => {
                let _ = self.app.db.delete_bookmark_folder(&folder);
            }
            Action::DeleteHistory(id) => {
                if self.app.db.delete_history_item(id).is_err() {
                    self.ui.notify("Could not delete this visit.");
                }
            }
            Action::DeleteHistoryBatch(ids) => {
                if self.app.db.delete_visits(&ids).is_err() {
                    self.ui.notify("Could not delete selected visits.");
                }
            }
            Action::ClearData {
                hours,
                history,
                downloads,
                sites,
            } => {
                let saved = (!sites || hours == 0)
                    && self
                        .app
                        .db
                        .clear_browsing_data(hours, history, downloads)
                        .is_ok();
                if !saved {
                    self.ui.notify("Some browsing data could not be cleared.");
                } else if sites {
                    let started = self.clear_site_data();
                    self.ui.notify(if started {
                        "Site data removal requested."
                    } else {
                        "Could not start site data removal."
                    });
                } else {
                    self.ui.notify("Browsing data cleared.");
                }
            }
            #[cfg(target_os = "windows")]
            Action::SiteDataCleared(success) => {
                self.clearing_view = None;
                self.ui.notify(if success {
                    "Browsing and site data cleared."
                } else {
                    "Some site data could not be cleared."
                });
            }
            Action::OpenDownload(path) => {
                if crate::downloads::is_potentially_executable(Path::new(&path)) {
                    self.ui.confirm_download(path);
                } else {
                    crate::downloads::open_download(Path::new(&path), &self.app.db);
                }
            }
            Action::ConfirmOpenDownload(path) => {
                crate::downloads::open_download(Path::new(&path), &self.app.db)
            }
            Action::ShowDownloadInFolder(path) => {
                crate::downloads::reveal_in_folder(Path::new(&path))
            }
            Action::DeleteDownload(id) => {
                let _ = self.app.db.delete_download(&id);
            }
            Action::ClearCompletedDownloads => {
                let _ = self.app.db.clear_completed_downloads();
            }
            #[cfg(target_os = "windows")]
            Action::SaveCredential {
                id,
                origin,
                username,
                password,
            } => {
                if !self.private {
                    let result =
                        nexora::vault::windows_key::open_vault(&self.app.db).and_then(|key| {
                            nexora::vault::credentials::save(
                                &self.app.db,
                                &key,
                                id.as_deref(),
                                &origin,
                                &username,
                                &password,
                            )
                        });
                    if result.is_err() {
                        self.ui
                            .notify("Could not save the password. Check the website and password.");
                    }
                }
            }
            #[cfg(target_os = "windows")]
            Action::DeleteCredential(id) => {
                let _ = nexora::vault::credentials::delete(&self.app.db, &id);
            }
            #[cfg(target_os = "windows")]
            Action::CopyCredentialPassword(id) => {
                if !self.private {
                    if let Ok(Some(cred)) = nexora::vault::windows_key::open_vault(&self.app.db)
                        .and_then(|key| nexora::vault::credentials::get(&self.app.db, &key, &id))
                    {
                        if let Some(clipboard) = self.clipboard.as_mut() {
                            let _ = clipboard.set_text(cred.password.as_str().to_owned());
                            self.ui.notify("Password copied to clipboard.");
                        }
                    }
                }
            }
            Action::SetPermission {
                origin,
                kind,
                state,
            } => {
                if let Some(origin) = origin {
                    let _ = self
                        .app
                        .security
                        .permissions
                        .set(&self.app.db, &origin, kind, state);
                } else {
                    let _ = self
                        .app
                        .security
                        .permissions
                        .set_default(&self.app.db, kind, state);
                }
            }
            Action::ResetPermission { origin, kind } => {
                let _ = self
                    .app
                    .security
                    .permissions
                    .reset(&self.app.db, &origin, kind);
            }
            #[cfg(target_os = "windows")]
            Action::AnswerPermission {
                id,
                allow,
                remember,
            } => {
                self.pending_permissions.retain(|(pid, _, _)| pid != &id);
                crate::native_windows::answer_permission_choice(
                    &id,
                    allow,
                    remember,
                    &self.app.security,
                    &self.app.db,
                );
            }
            Action::AddProfile { name, color } => {
                if !self.private {
                    if let Ok(profile) = self.app.db.add_profile(&name, "", "", &color) {
                        return self.handle(Action::SwitchProfile(profile.id));
                    }
                }
            }
            Action::SwitchProfile(id) => {
                if !self.private && id != self.profile {
                    self.save();
                    #[cfg(target_os = "windows")]
                    self.flush_blocks();
                    if !window::spawn_browser_process(None, Some(&id)) {
                        self.ui.notify("Could not open the profile.");
                    } else if self.app.db.set_default_profile(&id).is_err() {
                        self.ui.notify("Could not save the default profile.");
                    }
                }
            }
            Action::UpdateProfile { name, color } => {
                if !self.private {
                    if let Ok(Some(p)) = self.app.db.get_active_profile() {
                        let _ = self
                            .app
                            .db
                            .update_profile(&p.id, &name, &p.email, &p.badge, &color);
                    }
                }
            }
            Action::DeleteProfile(id) => {
                if !self.private && id != self.profile {
                    let exists = self
                        .app
                        .db
                        .get_profiles()
                        .is_ok_and(|profiles| profiles.iter().any(|profile| profile.id == id));
                    if !exists {
                        self.ui.notify("Could not delete this profile.");
                    } else if let Ok(deletion) =
                        nexora::vault::storage::lock_profile_site_storage_for_deletion(
                            &self.app.db.db_path,
                            &id,
                        )
                    {
                        #[cfg(target_os = "macos")]
                        {
                            use wry::WebViewExtDarwin;
                            let identifier =
                                nexora::vault::storage::profile_data_store_identifier(&id);
                            self.pending_profile_deletions.insert(id.clone(), deletion);
                            let proxy = self.proxy.clone();
                            wry::WebView::remove_data_store(&identifier, move |result| {
                                let _ = proxy.send_event(Action::ProfileStoreRemoved {
                                    id,
                                    success: result.is_ok(),
                                });
                            });
                            self.ui.notify("Removing profile site data…");
                        }
                        #[cfg(not(target_os = "macos"))]
                        {
                            if deletion.remove().is_err() {
                                self.ui.notify("Could not remove profile site data.");
                            } else if self.app.db.delete_profile(&id).unwrap_or(false) {
                                self.ui.notify("Profile deleted.");
                            } else {
                                self.ui.notify(
                                    "Site data was removed, but the profile record could not be deleted.",
                                );
                            }
                        }
                    } else {
                        self.ui
                            .notify("Close all windows using this profile before deleting it.");
                    }
                }
            }
            #[cfg(target_os = "macos")]
            Action::ProfileStoreRemoved { id, success } => {
                let Some(deletion) = self.pending_profile_deletions.remove(&id) else {
                    return false;
                };
                if !success || deletion.remove().is_err() {
                    self.ui.notify("Could not remove profile site data.");
                } else if self.app.db.delete_profile(&id).unwrap_or(false) {
                    self.ui.notify("Profile deleted.");
                } else {
                    self.ui.notify(
                        "Site data was removed, but the profile record could not be deleted.",
                    );
                }
            }
            Action::ImportBookmarks(path) => {
                let result = (|| -> Result<usize, Box<dyn Error>> {
                    let mut data = String::new();
                    std::fs::File::open(path)?
                        .take(2_000_001)
                        .read_to_string(&mut data)?;
                    desktop::import_bookmarks_auto(&data, &self.app.db)
                })();
                self.ui.notify(match result {
                    Ok(n) => format!("Imported {n} bookmarks."),
                    Err(_) => "Could not import this bookmark file.".into(),
                });
            }
            Action::ExportBookmarks => {
                self.ui
                    .notify(match desktop::export_bookmarks(&self.app.db) {
                        Ok(path) => format!("Saved to {}", path.display()),
                        Err(_) => "Could not export bookmarks.".into(),
                    });
            }
            Action::ExportBookmarksHtml => {
                self.ui
                    .notify(match desktop::export_bookmarks_html(&self.app.db) {
                        Ok(path) => format!("Saved HTML bookmarks to {}", path.display()),
                        Err(_) => "Could not export HTML bookmarks.".into(),
                    });
            }
            Action::PickBookmarkImport => {
                if let Some(path) = crate::file_dialog::pick_file("Import bookmarks (JSON or HTML)")
                {
                    return self
                        .handle(Action::ImportBookmarks(path.to_string_lossy().into_owned()));
                }
            }
            Action::PickDownloadFolder => {
                if let Some(path) = crate::file_dialog::pick_folder("Choose download folder") {
                    return self.handle(Action::SetSetting(
                        "download_directory".into(),
                        path.to_string_lossy().into_owned(),
                    ));
                }
            }
            #[cfg(target_os = "windows")]
            Action::PickExtensionFolder => {
                if let Some(path) =
                    crate::file_dialog::pick_folder("Choose unpacked extension folder")
                {
                    self.ui
                        .set_extension_path(path.to_string_lossy().into_owned());
                }
            }
            Action::PickFilterList => {
                if let Some(path) = crate::file_dialog::pick_file("Import filter list") {
                    return self.handle(Action::ImportFilterList(
                        path.to_string_lossy().into_owned(),
                    ));
                }
            }
            Action::PickNtpImage => {
                if let Some(path) = crate::file_dialog::pick_file("Choose new tab PNG image") {
                    return self.handle(Action::SetSetting(
                        "custom_ntp_image".into(),
                        path.to_string_lossy().into_owned(),
                    ));
                }
            }
            #[cfg(target_os = "windows")]
            Action::Shortcut { tab_id, action } => {
                if tab_id == self.active() {
                    self.shortcut(&action);
                }
            }
            Action::TabNavigated { tab_id, url } => self.update_web_url(&tab_id, &url),
            Action::TabLoadFinished { tab_id, url } => {
                if self.url(&tab_id).is_some_and(is_web_url) && is_web_url(&url) {
                    self.update_web_url(&tab_id, &url);
                    self.histories
                        .entry(tab_id.clone())
                        .or_default()
                        .finish(&url);
                    if !self.private {
                        let title = self
                            .tabs
                            .records()
                            .iter()
                            .find(|t| t.id == tab_id)
                            .map_or(url.as_str(), |t| t.title.as_str());
                        let _ = self.app.db.record_visit(&url, title, "default");
                    }
                    self.save();
                }
            }
            Action::TabTitleChanged { tab_id, title } => {
                if self.url(&tab_id).is_some_and(is_web_url) {
                    let clean: String = title.chars().take(4096).collect();
                    let tab_url = self.url(&tab_id).map(str::to_owned);
                    self.tabs.update(&tab_id, |t| {
                        t.title.clone_from(&clean);
                    });
                    if !self.private {
                        if let Some(url) = tab_url {
                            let _ = self.app.db.update_history_title_for_url(&url, &clean);
                        }
                    }
                    self.schedule_session_save();
                }
            }
            #[cfg(target_os = "windows")]
            Action::NavigationState {
                tab_id,
                url,
                back,
                forward,
            } => {
                self.nav_states.insert(tab_id.clone(), (back, forward));
                self.update_web_url(&tab_id, &url);
            }
            #[cfg(target_os = "windows")]
            Action::TabAudioChanged {
                tab_id,
                audible,
                muted,
            } => {
                self.audio.insert(tab_id.clone(), (audible, muted));
                if audible {
                    self.resume_protected_tab(&tab_id);
                }
            }
            #[cfg(target_os = "windows")]
            Action::TabFaviconChanged { tab_id, url, data } => {
                if self.url(&tab_id) == Some(&url) && data.len() <= 350_000 {
                    self.tabs.update(&tab_id, |t| t.favicon = data.clone());
                    if self.saves_session {
                        let _ = self.app.db.update_bookmark_favicon(&url, &data);
                    }
                }
            }
            #[cfg(target_os = "windows")]
            Action::ResourceBlocked(id) => {
                if let Some(domain) = self
                    .url(&id)
                    .and_then(|url| url::Url::parse(url).ok())
                    .and_then(|url| url.host_str().map(str::to_owned))
                {
                    *self.pending_blocks.entry(domain).or_default() += 1;
                    if self.pending_blocks.values().sum::<usize>() >= 64
                        && self.last_block_flush.elapsed() >= Duration::from_secs(1)
                    {
                        self.flush_blocks();
                    }
                }
            }
            #[cfg(target_os = "windows")]
            Action::LoadExtensions => self.load_extensions(),
            #[cfg(target_os = "windows")]
            Action::InstallExtension(path) => {
                if !self.private && !self.extension_busy {
                    let result = self
                        .extension_view
                        .as_ref()
                        .ok_or_else(|| "Open Extensions first.".to_owned())
                        .and_then(|view| {
                            crate::native_extensions::install(view, &path, self.proxy.clone())
                        });
                    match result {
                        Ok(()) => {
                            self.extension_busy = true;
                            self.extension_status = "Installing extension…".into();
                        }
                        Err(error) => self.extension_status = error,
                    }
                }
            }
            #[cfg(target_os = "windows")]
            Action::ChangeExtension(id, enabled) => {
                if !self.private && !self.extension_busy {
                    let result = self.extension_view.as_ref().is_some_and(|view| {
                        crate::native_extensions::change(view, id, enabled, self.proxy.clone())
                            .is_ok()
                    });
                    if result {
                        self.extension_busy = true;
                        self.extension_status = "Updating extension…".into();
                    } else {
                        self.extension_status = "Could not update the extension.".into();
                    }
                }
            }
            #[cfg(target_os = "windows")]
            Action::ExtensionsListed(result) => {
                self.extension_busy = false;
                match result {
                    Ok(items) => {
                        self.extensions = items;
                        self.extension_status.clear();
                    }
                    Err(error) => {
                        self.extensions.clear();
                        self.extension_status = error;
                    }
                }
            }
            #[cfg(target_os = "windows")]
            Action::ExtensionChanged(result) => {
                self.extension_busy = false;
                match result {
                    Ok(()) => self.load_extensions(),
                    Err(error) => self.extension_status = error,
                }
            }
            Action::DownloadActivity { tab_id, active } => {
                if active {
                    *self.downloads.entry(tab_id.clone()).or_default() += 1;
                    #[cfg(target_os = "windows")]
                    self.resume_protected_tab(&tab_id);
                } else if let Some(count) = self.downloads.get_mut(&tab_id) {
                    *count = count.saturating_sub(1);
                    if *count == 0 {
                        self.downloads.remove(&tab_id);
                    }
                }
            }
            Action::PageSaved { path, success } => {
                self.ui.notify(if success {
                    format!("Page HTML saved to {path}")
                } else {
                    "Could not save this page.".into()
                });
            }
            Action::ViewSourceReady {
                tab_id,
                origin,
                source,
            } => {
                if self.url(&tab_id) == Some(origin.as_str())
                    && is_web_url(&origin)
                    && source.len() <= MAX_CAPTURED_PAGE_BYTES
                {
                    self.new_tab("nexora://source");
                    let source_id = self.active();
                    self.sources.insert(source_id.clone(), (origin, source));
                    self.tabs.update(&source_id, |tab| {
                        tab.title = "Page source".into();
                    });
                    self.save();
                }
            }
            #[cfg(target_os = "windows")]
            Action::PermissionRequest { id, origin, kind } => {
                self.pending_permissions.push((id, origin, kind));
            }
            #[cfg(target_os = "windows")]
            Action::TabSuspended { tab_id, suspended } => {
                self.suspending.remove(&tab_id);
                if suspended {
                    let Some(tab) = self.tabs.records().iter().find(|tab| tab.id == tab_id) else {
                        return false;
                    };
                    let resume = nexora::engine::tab_freezer::must_resume(
                        self.app.db.get_setting("memory_saver", "true") == "true",
                        tab.is_active,
                        tab.pinned,
                        self.audio.get(&tab_id).is_some_and(|audio| audio.0),
                        self.downloads.contains_key(&tab_id),
                    );
                    if resume {
                        self.idle.remove(&tab_id);
                        if let Some(view) = self.views.get(&tab_id) {
                            crate::native_windows::resume(view);
                        }
                    } else {
                        self.suspended.insert(tab_id);
                    }
                }
            }
            Action::OpenLink(url) => self.new_tab(&url),
            Action::OpenLinkPrivate(url) => {
                if is_web_url(&url)
                    && !window::spawn_new_window_with_url(
                        true,
                        self.window_profile.as_deref(),
                        &url,
                    )
                {
                    self.ui.notify("Could not open a private window.");
                }
            }
        }
        false
    }
}

#[cfg(target_os = "windows")]
impl Browser {
    fn resume_protected_tab(&mut self, id: &str) {
        self.idle.remove(id);
        if self.suspended.remove(id) {
            if let Some(view) = self.views.get(id) {
                crate::native_windows::resume(view);
            }
        }
    }

    fn load_extensions(&mut self) {
        if self.private || self.extension_busy {
            return;
        }
        if self.extension_view.is_none() {
            match tab_webview::storage_view(&self.window, &mut self.contexts, false, &self.app.db) {
                Ok(view) => self.extension_view = Some(view),
                Err(_) => {
                    self.extension_status = "Could not open the WebView2 extension manager.".into();
                    return;
                }
            }
        }
        if self
            .extension_view
            .as_ref()
            .is_some_and(|view| crate::native_extensions::list(view, self.proxy.clone()).is_ok())
        {
            self.extension_busy = true;
            self.extension_status = "Loading extensions…".into();
        } else {
            self.extensions.clear();
            self.extension_status = "This WebView2 runtime does not support extensions.".into();
        }
    }

    fn flush_blocks(&mut self) {
        if self.pending_blocks.is_empty() {
            return;
        }
        self.last_block_flush = Instant::now();
        let counts: Vec<_> = self
            .pending_blocks
            .iter()
            .map(|(domain, count)| (domain.clone(), *count))
            .collect();
        if self.app.db.record_shield_blocks(&counts).is_ok() {
            self.pending_blocks.clear();
        }
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        #[cfg(target_os = "windows")]
        self.flush_blocks();
    }
}

#[cfg(test)]
mod browser_action_tests {
    use super::decode_script_string;
    use crate::tab_webview::find_in_page_script;

    #[test]
    fn find_script_escapes_page_query() {
        let query = "a\";alert(1)//";
        let script = find_in_page_script(query, true);
        assert!(script.contains(&serde_json::to_string(query).unwrap()));
        assert!(script.ends_with("true, false, false, false);"));
    }

    #[test]
    fn decode_script_string_rejects_non_string_results() {
        assert_eq!(
            decode_script_string("\"<main>ok</main>\""),
            Some("<main>ok</main>".into())
        );
        assert_eq!(decode_script_string("null"), None);
    }
}
