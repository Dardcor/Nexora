use crate::commands::BrowserAction as Action;
use egui::{vec2, Color32, Context, RichText, Sense, Stroke, Ui};
#[cfg(target_os = "windows")]
use nexora::security::{PermissionKind, PermissionState};
use nexora::{
    engine::tabs::TabManager,
    navigation::{internal_page, is_web_url},
    vault::NexoraDatabase,
};
#[cfg(target_os = "windows")]
use zeroize::Zeroizing;

#[derive(Clone, Copy)]
enum Icon {
    Back,
    Forward,
    Reload,
    Home,
    Star,
    Menu,
    Plus,
    Close,
    #[cfg(target_os = "windows")]
    Extensions,
}

#[derive(Clone, PartialEq, Eq)]
enum Panel {
    Menu,
    Profile,
    Tab(String),
    Suggestions,
    Bookmark,
    ClearData,
    ProfileName(bool),
    Import,
    Setting(String),
    #[cfg(target_os = "windows")]
    Site,
    #[cfg(target_os = "windows")]
    Credential,
    #[cfg(target_os = "windows")]
    Extensions,
    TabSearch,
}

pub struct NativeUi {
    address: String,
    address_owner: String,
    address_url: String,
    address_focus: bool,
    panel: Option<Panel>,
    query: String,
    draft_name: String,
    draft_url: String,
    draft_folder: String,
    draft_path: String,
    #[cfg(target_os = "windows")]
    draft_id: Option<String>,
    bookmark_new: bool,
    page_key: String,
    page_query: String,
    limit: usize,
    #[cfg(target_os = "windows")]
    draft_password: Zeroizing<String>,
    clear_history: bool,
    clear_downloads: bool,
    clear_sites: bool,
    clear_hours: i64,
    dragged: Option<String>,
    drop_target: Option<usize>,
    notice: String,
    favicons: std::collections::HashMap<String, (String, Option<egui::TextureHandle>)>,
    home_logo: Option<egui::TextureHandle>,
    landscape: Option<egui::TextureHandle>,
    #[cfg(target_os = "windows")]
    extension_path: String,
    #[cfg(target_os = "windows")]
    trust_extension: bool,
    #[cfg(target_os = "windows")]
    remove_extension: Option<String>,
}

impl Default for NativeUi {
    fn default() -> Self {
        Self {
            address: String::new(),
            address_owner: String::new(),
            address_url: String::new(),
            address_focus: true,
            panel: None,
            query: String::new(),
            draft_name: String::new(),
            draft_url: String::new(),
            draft_folder: String::new(),
            draft_path: String::new(),
            #[cfg(target_os = "windows")]
            draft_id: None,
            bookmark_new: false,
            page_key: String::new(),
            page_query: String::new(),
            limit: 50,
            #[cfg(target_os = "windows")]
            draft_password: Zeroizing::new(String::new()),
            clear_history: true,
            clear_downloads: false,
            clear_sites: false,
            clear_hours: 0,
            dragged: None,
            drop_target: None,
            notice: String::new(),
            favicons: std::collections::HashMap::new(),
            home_logo: None,
            landscape: None,
            #[cfg(target_os = "windows")]
            extension_path: String::new(),
            #[cfg(target_os = "windows")]
            trust_extension: false,
            #[cfg(target_os = "windows")]
            remove_extension: None,
        }
    }
}

#[derive(Clone, Copy)]
pub struct BrowserView<'a> {
    pub tabs: &'a TabManager,
    pub db: &'a NexoraDatabase,
    #[cfg(target_os = "windows")]
    pub security: &'a nexora::security::NexoraSecurityManager,
    pub private: bool,
    pub can_back: bool,
    pub can_forward: bool,
    pub system_dark: bool,
    pub audio: &'a std::collections::HashMap<String, (bool, bool)>,
    pub reader: Option<&'a nexora::engine::nano_reader::ReaderArticle>,
    pub online_terms: &'a [String],
    pub online_query: &'a str,
    #[cfg(target_os = "windows")]
    pub extensions: &'a [crate::commands::ExtensionInfo],
    #[cfg(target_os = "windows")]
    pub extension_status: &'a str,
    #[cfg(target_os = "windows")]
    pub extension_busy: bool,
}

impl NativeUi {
    fn tab_icon(&mut self, ctx: &Context, id: &str, data: &str) -> Option<egui::TextureId> {
        if data.is_empty() {
            self.favicons.remove(id);
            return None;
        }
        let entry = self
            .favicons
            .entry(id.to_owned())
            .or_insert_with(|| (String::new(), None));
        if entry.0 != data {
            entry.0 = data.to_owned();
            entry.1 = crate::favicon::decode(data).map(|image| {
                ctx.load_texture(format!("tab-{id}"), image, egui::TextureOptions::LINEAR)
            });
        }
        entry.1.as_ref().map(egui::TextureHandle::id)
    }

    pub fn suggestion_query(&self) -> Option<&str> {
        (self.panel == Some(Panel::Suggestions)).then_some(self.address.as_str())
    }

    pub fn focus_address(&mut self) {
        self.panel = None;
        self.address_focus = true;
    }

    pub fn open_bookmark(&mut self, url: &str, title: &str, db: &NexoraDatabase) {
        self.bookmark(url, title, db);
    }

    pub fn show_tabs(&mut self) {
        self.query.clear();
        self.panel = Some(Panel::TabSearch);
    }

    pub fn show_menu(&mut self) {
        self.toggle(Panel::Menu);
    }

    pub fn show_profile(&mut self) {
        self.toggle(Panel::Profile);
    }

    pub fn clear_data(&mut self) {
        self.panel = Some(Panel::ClearData);
    }

    pub fn close_panel(&mut self) {
        self.panel = None;
        self.clear_secret();
    }

    #[cfg(target_os = "windows")]
    pub fn extensions_open(&self) -> bool {
        self.panel == Some(Panel::Extensions)
    }

    #[cfg(target_os = "windows")]
    fn open_extensions(&mut self, actions: &mut Vec<Action>) {
        self.toggle(Panel::Extensions);
        if self.extensions_open() {
            self.extension_path.clear();
            self.trust_extension = false;
            self.remove_extension = None;
            actions.push(Action::LoadExtensions);
        }
    }

    pub fn notify(&mut self, message: impl Into<String>) {
        self.notice = message.into();
    }

    pub fn clear_secret(&mut self) {
        #[cfg(target_os = "windows")]
        {
            use zeroize::Zeroize;
            self.draft_password.zeroize();
        }
    }

    fn toggle(&mut self, panel: Panel) {
        if self.panel.as_ref() == Some(&panel) {
            self.close_panel();
        } else {
            self.clear_secret();
            self.panel = Some(panel);
        }
    }

    fn bookmark(&mut self, url: &str, title: &str, db: &NexoraDatabase) {
        self.bookmark_new = false;
        let existing = db.get_bookmark(url).ok().flatten();
        self.draft_url = url.to_owned();
        self.draft_name = existing
            .as_ref()
            .map_or_else(|| title.to_owned(), |b| b.title.clone());
        self.draft_folder = existing.map_or_else(|| "Bookmarks bar".to_owned(), |b| b.folder);
        self.panel = Some(Panel::Bookmark);
    }

    pub fn draw(&mut self, ctx: &Context, view: BrowserView<'_>) -> (f32, Vec<Action>) {
        let previous_panel = self.panel.clone();
        let mut actions = Vec::new();
        let theme = view.db.get_setting("theme", "system");
        let dark = match theme.as_str() {
            "light" => false,
            "dark" => true,
            _ => view.system_dark,
        };
        let mut visuals = if dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        let accent = accent_color(&view.db.get_setting("accent", "blue"));
        visuals.selection.bg_fill = accent;
        visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
        visuals.widgets.active.bg_fill = accent;
        visuals.panel_fill = if dark {
            Color32::from_rgb(36, 38, 43)
        } else {
            Color32::from_rgb(229, 235, 246)
        };
        visuals.window_fill = if dark {
            Color32::from_rgb(44, 46, 52)
        } else {
            Color32::from_rgb(248, 250, 255)
        };
        visuals.extreme_bg_color = if dark {
            Color32::from_rgb(26, 28, 33)
        } else {
            Color32::from_rgb(255, 255, 255)
        };
        visuals.hyperlink_color = accent;
        visuals.window_rounding = 10.0.into();
        ctx.set_visuals(visuals);

        let active = view.tabs.records().iter().find(|t| t.is_active).unwrap();
        self.favicons
            .retain(|id, _| view.tabs.records().iter().any(|tab| tab.id == *id));
        let address_changed = self.address_owner != active.id || self.address_url != active.url;
        if address_changed {
            self.address_owner.clone_from(&active.id);
            self.address_url.clone_from(&active.url);
            self.address = address_text(&active.url);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.close_panel();
        }
        let width = ctx.screen_rect().width();
        let mut bottom = 0.0;
        let tabs_panel = egui::TopBottomPanel::top("tabs")
            .exact_height(36.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let count = view.tabs.records().len().max(1);
                    let tab_width = ((width - 52.0) / count as f32).clamp(82.0, 230.0);
                    egui::ScrollArea::horizontal()
                        .id_salt("tabs_scroll")
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                for (index, tab) in view.tabs.records().iter().enumerate() {
                                    let title = if tab.title.is_empty() {
                                        &tab.url
                                    } else {
                                        &tab.title
                                    };
                                    let audio =
                                        view.audio.get(&tab.id).copied().unwrap_or_default();
                                    let label = if audio.0 {
                                        format!("♪ {title}")
                                    } else if tab.pinned {
                                        format!("• {title}")
                                    } else {
                                        title.to_owned()
                                    };
                                    let fill = if tab.is_active {
                                        ui.visuals().widgets.active.bg_fill
                                    } else {
                                        ui.visuals().widgets.inactive.bg_fill
                                    };
                                    let text = RichText::new(label).size(13.0);
                                    let button = if let Some(texture) =
                                        self.tab_icon(ctx, &tab.id, &tab.favicon)
                                    {
                                        egui::Button::image_and_text(
                                            egui::Image::from_texture((texture, vec2(16.0, 16.0))),
                                            text,
                                        )
                                    } else {
                                        egui::Button::new(text)
                                    };
                                    let response = ui.add_sized(
                                        vec2((tab_width - 25.0).max(45.0), 29.0),
                                        button.fill(fill).sense(Sense::click_and_drag()).truncate(),
                                    );
                                    let response = response.on_hover_text(title);
                                    if response.clicked() {
                                        actions.push(Action::SwitchTab(tab.id.clone()));
                                        self.close_panel();
                                    }
                                    if response.secondary_clicked() {
                                        self.toggle(Panel::Tab(tab.id.clone()));
                                    }
                                    if response.middle_clicked() {
                                        actions.push(Action::CloseTab(tab.id.clone()));
                                    }
                                    if response.drag_started() {
                                        self.dragged = Some(tab.id.clone());
                                    }
                                    if response.hovered() && self.dragged.is_some() {
                                        self.drop_target = Some(index);
                                    }
                                    if ui
                                        .add_sized(vec2(22.0, 27.0), icon_button(Icon::Close))
                                        .on_hover_text("Close tab")
                                        .clicked()
                                    {
                                        actions.push(Action::CloseTab(tab.id.clone()));
                                    }
                                }
                            });
                        });
                    if ui
                        .add(icon_button(Icon::Plus))
                        .on_hover_text("New tab · Ctrl+T")
                        .clicked()
                    {
                        actions.push(Action::NewTab("nexora://home".into()));
                        self.close_panel();
                    }
                });
            });
        bottom = f32::max(bottom, tabs_panel.response.rect.bottom());
        if ctx.input(|i| i.pointer.any_released()) {
            if let (Some(id), Some(index)) = (self.dragged.take(), self.drop_target.take()) {
                actions.push(Action::MoveTab { id, index });
            }
        }
        let address_panel = egui::TopBottomPanel::top("address")
            .exact_height(42.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if ui
                        .add_enabled(view.can_back, icon_button(Icon::Back))
                        .on_hover_text("Back")
                        .clicked()
                    {
                        actions.push(Action::GoBack);
                    }
                    if ui
                        .add_enabled(view.can_forward, icon_button(Icon::Forward))
                        .on_hover_text("Forward")
                        .clicked()
                    {
                        actions.push(Action::GoForward);
                    }
                    if ui
                        .add(icon_button(Icon::Reload))
                        .on_hover_text("Reload")
                        .clicked()
                    {
                        actions.push(Action::Reload);
                    }
                    if view.db.get_setting("show_home_button", "false") == "true"
                        && width > 420.0
                        && ui
                            .add(icon_button(Icon::Home))
                            .on_hover_text("Home")
                            .clicked()
                    {
                        actions.push(Action::Navigate(
                            view.db.get_setting("home_page", "nexora://home"),
                        ));
                    }
                    #[cfg(target_os = "windows")]
                    if is_web_url(&active.url)
                        && ui.button("Site").on_hover_text("Site settings").clicked()
                    {
                        self.toggle(Panel::Site);
                    }
                    let home_width = if view.db.get_setting("show_home_button", "false") == "true"
                        && width > 420.0
                    {
                        36.0
                    } else {
                        0.0
                    };
                    let site_width = if cfg!(target_os = "windows") && is_web_url(&active.url) {
                        50.0
                    } else {
                        0.0
                    };
                    let profile_width = if width > 540.0 { 76.0 } else { 0.0 };
                    let extension_width =
                        if cfg!(target_os = "windows") && !view.private && width > 480.0 {
                            34.0
                        } else {
                            0.0
                        };
                    let available =
                        (width - 204.0 - home_width - site_width - profile_width - extension_width)
                            .max(65.0);
                    let edit = ui.add_sized(
                        vec2(available, 30.0),
                        egui::TextEdit::singleline(&mut self.address)
                            .id_salt("omnibox")
                            .hint_text("Search or enter an address")
                            .margin(vec2(10.0, 5.0)),
                    );
                    if address_changed && !self.address_focus {
                        edit.surrender_focus();
                    }
                    if self.address_focus {
                        edit.request_focus();
                        let mut state =
                            egui::TextEdit::load_state(ctx, edit.id).unwrap_or_default();
                        state
                            .cursor
                            .set_char_range(Some(egui::text::CCursorRange::two(
                                egui::text::CCursor::new(0),
                                egui::text::CCursor::new(self.address.chars().count()),
                            )));
                        state.store(ctx, edit.id);
                        self.address_focus = false;
                    }
                    if edit.changed() && edit.has_focus() {
                        self.panel =
                            (!self.address.trim().is_empty()).then_some(Panel::Suggestions);
                    }
                    if enter_submitted(&edit) {
                        actions.push(Action::Navigate(self.address.clone()));
                        self.close_panel();
                        edit.surrender_focus();
                    }
                    if ui
                        .add_enabled(is_web_url(&active.url), icon_button(Icon::Star))
                        .on_hover_text("Bookmark this page")
                        .clicked()
                    {
                        self.bookmark(&active.url, &active.title, view.db);
                    }
                    #[cfg(target_os = "windows")]
                    if !view.private
                        && width > 480.0
                        && ui
                            .add(icon_button(Icon::Extensions))
                            .on_hover_text("Extensions")
                            .clicked()
                    {
                        self.open_extensions(&mut actions);
                    }
                    if ui
                        .add(icon_button(Icon::Menu))
                        .on_hover_text("Nexora menu")
                        .clicked()
                    {
                        self.toggle(Panel::Menu);
                    }
                    if width > 540.0
                        && ui
                            .button(if view.private { "Private" } else { "Profile" })
                            .clicked()
                    {
                        self.toggle(Panel::Profile);
                    }
                });
            });
        bottom = f32::max(bottom, address_panel.response.rect.bottom());
        if view.db.get_setting("show_bookmarks_bar", "false") == "true" {
            let bar = egui::TopBottomPanel::top("bookmark_bar")
                .exact_height(30.0)
                .show(ctx, |ui| {
                    ui.horizontal_centered(|ui| {
                        for b in view
                            .db
                            .get_bookmarks_bar()
                            .unwrap_or_default()
                            .iter()
                            .take(12)
                        {
                            if ui.button(&b.title).on_hover_text(&b.url).clicked() {
                                actions.push(Action::Navigate(b.url.clone()));
                            }
                        }
                    });
                });
            bottom = f32::max(bottom, bar.response.rect.bottom());
        }
        let floating_panel = self.panel.is_some() && !is_web_url(&active.url);
        if self.panel.is_some() && !floating_panel {
            let height = (ctx.screen_rect().height() * 0.48).clamp(100.0, 330.0);
            let panel = egui::TopBottomPanel::top("controls")
                .exact_height(height)
                .show(ctx, |ui| {
                    let bounds = ui.max_rect().shrink(6.0);
                    let panel_width = self.panel_width().min(bounds.width());
                    let right = self.panel_aligns_right();
                    let left = if right {
                        bounds.right() - panel_width
                    } else {
                        bounds.left()
                    };
                    let rect = egui::Rect::from_min_size(
                        egui::pos2(left, bounds.top()),
                        vec2(panel_width, bounds.height()),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                        self.draw_popup(ui, &view, &mut actions, panel_width, bounds.height());
                    });
                });
            bottom = f32::max(bottom, panel.response.rect.bottom());
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            if active.url == "nexora://home"
                && view.reader.is_none()
                && view.db.get_setting("show_landscape", "true") == "true"
            {
                let texture = self.landscape.get_or_insert_with(|| {
                    ctx.load_texture(
                        "nexora-dusk",
                        crate::landscape::dusk(),
                        egui::TextureOptions::LINEAR,
                    )
                });
                let rect = ui.max_rect();
                let ratio = rect.width() / rect.height().max(1.0);
                let image_ratio = 16.0 / 9.0;
                let uv_size = if ratio > image_ratio {
                    vec2(1.0, image_ratio / ratio)
                } else {
                    vec2(ratio / image_ratio, 1.0)
                };
                let uv = egui::Rect::from_center_size(egui::pos2(0.5, 0.5), uv_size);
                ui.painter().image(texture.id(), rect, uv, Color32::WHITE);
                ui.painter()
                    .rect_filled(rect, 0.0, Color32::from_black_alpha(35));
                ui.visuals_mut().override_text_color = Some(Color32::WHITE);
            }
            if let Some(article) = view.reader {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.set_max_width(760.0);
                    ui.add_space(20.0);
                    if ui.button("Exit reader mode").clicked() {
                        #[cfg(target_os = "windows")]
                        actions.push(Action::ToggleReader);
                    }
                    ui.heading(RichText::new(&article.title).size(28.0));
                    ui.label(&article.source);
                    ui.separator();
                    for paragraph in &article.paragraphs {
                        ui.add(
                            egui::Label::new(RichText::new(paragraph).size(17.0)).selectable(true),
                        );
                        ui.add_space(8.0);
                    }
                });
            } else if internal_page(&active.url) {
                self.draw_page(ui, &active.url, &view, &mut actions);
            }
        });
        if floating_panel && self.panel.is_some() {
            let bounds = ctx.screen_rect();
            let panel_width = self.panel_width().min((width - 12.0).max(1.0));
            let left = if self.panel_aligns_right() {
                bounds.right() - panel_width - 6.0
            } else {
                bounds.left() + (width * 0.12).min(100.0)
            };
            let left = left.min((bounds.right() - panel_width - 6.0).max(bounds.left()));
            let available_height = (bounds.bottom() - bottom - 12.0).max(24.0);
            egui::Area::new(egui::Id::new("internal_popup"))
                .order(egui::Order::Foreground)
                .fixed_pos(egui::pos2(left, bottom + 6.0))
                .show(ctx, |ui| {
                    self.draw_popup(ui, &view, &mut actions, panel_width, available_height);
                });
        }
        if self.panel != previous_panel {
            ctx.request_repaint();
        }
        (bottom, actions)
    }

    fn panel_width(&self) -> f32 {
        match self.panel.as_ref() {
            Some(Panel::Suggestions) => 560.0,
            Some(Panel::Menu | Panel::Profile | Panel::Tab(_)) => 310.0,
            _ => 380.0,
        }
    }

    fn panel_aligns_right(&self) -> bool {
        match self.panel.as_ref() {
            Some(Panel::Menu | Panel::Profile | Panel::Tab(_)) => true,
            #[cfg(target_os = "windows")]
            Some(Panel::Site) => true,
            #[cfg(target_os = "windows")]
            Some(Panel::Extensions) => true,
            _ => false,
        }
    }

    fn draw_popup(
        &mut self,
        ui: &mut Ui,
        view: &BrowserView<'_>,
        actions: &mut Vec<Action>,
        width: f32,
        height: f32,
    ) {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.set_width((width - 16.0).max(1.0));
            egui::ScrollArea::vertical()
                .max_height((height - 16.0).max(20.0))
                .show(ui, |ui| self.draw_panel(ui, view, actions));
        });
    }

    fn draw_panel(&mut self, ui: &mut Ui, view: &BrowserView<'_>, actions: &mut Vec<Action>) {
        let Some(panel) = self.panel.clone() else {
            return;
        };
        let active = view.tabs.records().iter().find(|t| t.is_active).unwrap();
        if panel != Panel::Menu {
            ui.horizontal(|ui| {
                ui.heading(match &panel {
                    Panel::Menu => "Nexora",
                    Panel::Profile => "Profiles",
                    Panel::Tab(_) => "Tab options",
                    Panel::Suggestions => "Suggestions",
                    Panel::Bookmark => "Bookmark",
                    Panel::ClearData => "Clear browsing data",
                    Panel::ProfileName(true) => "New profile",
                    Panel::ProfileName(false) => "Edit profile",
                    Panel::Import => "Import bookmarks",
                    Panel::Setting(_) => "Edit setting",
                    #[cfg(target_os = "windows")]
                    Panel::Site => "Site settings",
                    Panel::TabSearch => "Search tabs",
                    #[cfg(target_os = "windows")]
                    Panel::Credential => "Password",
                    #[cfg(target_os = "windows")]
                    Panel::Extensions => "Extensions",
                });
                if ui.button("Close").clicked() {
                    self.close_panel();
                }
            });
            ui.separator();
        }
        match panel {
            Panel::Menu => {
                ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
                let items = [
                    ("New tab", "Ctrl+T", Action::NewTab("nexora://home".into())),
                    ("New window", "Ctrl+N", Action::NewWindow),
                    (
                        "New private window",
                        "Ctrl+Shift+N",
                        Action::NewPrivateWindow,
                    ),
                    (
                        "History",
                        "Ctrl+H",
                        Action::Navigate("nexora://history".into()),
                    ),
                    (
                        "Downloads",
                        "Ctrl+J",
                        Action::Navigate("nexora://downloads".into()),
                    ),
                    (
                        "Bookmarks",
                        "Ctrl+Shift+O",
                        Action::Navigate("nexora://bookmarks".into()),
                    ),
                    ("Settings", "", Action::Navigate("nexora://settings".into())),
                    ("Print", "Ctrl+P", Action::Print),
                    ("Developer tools", "F12", Action::DevTools),
                    ("Full screen", "F11", Action::ToggleFullscreen),
                    ("Close window", "Ctrl+Shift+W", Action::CloseWindow),
                ];
                for (index, (label, shortcut, action)) in items.into_iter().enumerate() {
                    if matches!(index, 3 | 6 | 10) {
                        ui.separator();
                    }
                    let enabled = !matches!(action, Action::Print | Action::DevTools)
                        || is_web_url(&active.url);
                    if menu_button(ui, label, shortcut, enabled) {
                        actions.push(action);
                        self.close_panel();
                    }
                }
                ui.separator();
                if menu_button(ui, "Clear browsing data", "Ctrl+Shift+Del", true) {
                    self.clear_data();
                }
                if menu_button(ui, "Search tabs", "Ctrl+Shift+A", true) {
                    self.show_tabs();
                }
                if menu_button(ui, "Profiles", "Ctrl+Shift+M", true) {
                    self.show_profile();
                }
                #[cfg(target_os = "windows")]
                if !view.private && menu_button(ui, "Extensions", "", true) {
                    self.open_extensions(actions);
                }
                #[cfg(target_os = "windows")]
                if !view.private && menu_button(ui, "Password manager", "", true) {
                    actions.push(Action::Navigate("nexora://passwords".into()));
                    self.close_panel();
                }
                #[cfg(target_os = "windows")]
                if is_web_url(&active.url)
                    && menu_button(
                        ui,
                        if view.reader.is_some() {
                            "Exit reader mode"
                        } else {
                            "Reader mode"
                        },
                        "Alt+R",
                        true,
                    )
                {
                    actions.push(Action::ToggleReader);
                    self.close_panel();
                }
                if is_web_url(&active.url) {
                    let level = site_zoom(view.db, &active.url);
                    ui.horizontal(|ui| {
                        ui.label("Zoom");
                        if ui.button("−").clicked() {
                            actions.push(Action::SetZoom(level.saturating_sub(10).max(25)));
                        }
                        ui.label(format!("{level}%"));
                        if ui.button("+").clicked() {
                            actions.push(Action::SetZoom((level + 10).min(500)));
                        }
                        if ui.button("Reset").clicked() {
                            actions.push(Action::SetZoom(100));
                        }
                    });
                }
            }
            Panel::Profile => {
                for profile in view.db.get_profiles().unwrap_or_default() {
                    let label = if profile.is_active {
                        format!("{} · Current", profile.name)
                    } else {
                        profile.name
                    };
                    if ui
                        .add_enabled(
                            !profile.is_active && !view.private,
                            egui::Button::new(label),
                        )
                        .clicked()
                    {
                        actions.push(Action::SwitchProfile(profile.id));
                        self.close_panel();
                    }
                }
                if !view.private && ui.button("Add profile").clicked() {
                    self.draft_name.clear();
                    self.panel = Some(Panel::ProfileName(true));
                }
                if !view.private && ui.button("Edit current profile").clicked() {
                    self.draft_name = view
                        .db
                        .get_active_profile()
                        .ok()
                        .flatten()
                        .map_or_else(String::new, |p| p.name);
                    self.panel = Some(Panel::ProfileName(false));
                }
            }
            #[cfg(target_os = "windows")]
            Panel::Site => {
                let Some(origin) = nexora::security::PermissionFirewall::origin(&active.url) else {
                    self.close_panel();
                    return;
                };
                ui.strong(&origin);
                let shield = &view.security.shield;
                let mut enabled = shield.site_enabled(&origin);
                ui.add_enabled_ui(shield.is_enabled(), |ui| {
                    if ui
                        .checkbox(&mut enabled, "Block known trackers for this site")
                        .changed()
                    {
                        actions.push(Action::SetSiteShield {
                            origin: origin.clone(),
                            enabled,
                        });
                    }
                });
                if !shield.is_enabled() {
                    ui.label("Tracker blocking is disabled in Settings.");
                }
                ui.separator();
                for kind in PermissionKind::ALL {
                    let state = view.security.permissions.state(view.db, &origin, kind);
                    ui.horizontal(|ui| {
                        ui.label(kind.label());
                        for (option, label) in [
                            (PermissionState::Prompt, "Ask"),
                            (PermissionState::Allow, "Allow"),
                            (PermissionState::Deny, "Block"),
                        ] {
                            if ui.selectable_label(state == Some(option), label).clicked()
                                && state != Some(option)
                            {
                                actions.push(Action::SetPermission {
                                    origin: Some(origin.clone()),
                                    kind,
                                    state: option,
                                });
                            }
                        }
                        if ui.button("Reset").clicked() {
                            actions.push(Action::ResetPermission {
                                origin: origin.clone(),
                                kind,
                            });
                        }
                    });
                }
            }
            Panel::Tab(id) => {
                let Some(tab) = view.tabs.records().iter().find(|t| t.id == id) else {
                    self.close_panel();
                    return;
                };
                if ui.button("Duplicate tab").clicked() {
                    actions.push(Action::NewTab(tab.url.clone()));
                    self.close_panel();
                }
                if ui
                    .button(if tab.pinned { "Unpin tab" } else { "Pin tab" })
                    .clicked()
                {
                    actions.push(Action::PinTab {
                        id: id.clone(),
                        pinned: !tab.pinned,
                    });
                    self.close_panel();
                }
                #[cfg(target_os = "windows")]
                {
                    let muted = view.audio.get(&id).is_some_and(|a| a.1);
                    if ui
                        .button(if muted { "Unmute tab" } else { "Mute tab" })
                        .clicked()
                    {
                        actions.push(Action::MuteTab {
                            id: id.clone(),
                            muted: !muted,
                        });
                        self.close_panel();
                    }
                }
                if ui.button("Close tab").clicked() {
                    actions.push(Action::CloseTab(id));
                    self.close_panel();
                }
            }
            Panel::Suggestions => {
                let suggestions = view
                    .db
                    .get_omnibox_suggestions(&self.address)
                    .unwrap_or_default();
                for suggestion in suggestions.iter().take(8) {
                    if ui
                        .button(format!("{}  ·  {}", suggestion.title, suggestion.url))
                        .clicked()
                    {
                        actions.push(Action::Navigate(suggestion.url.clone()));
                        self.close_panel();
                    }
                }
                if self.address == view.online_query {
                    for term in view.online_terms {
                        if ui.button(term).clicked() {
                            actions.push(Action::Navigate(term.clone()));
                            self.close_panel();
                        }
                    }
                }
                if ui
                    .button(format!("Search or open: {}", self.address))
                    .clicked()
                {
                    actions.push(Action::Navigate(self.address.clone()));
                    self.close_panel();
                }
            }
            Panel::Bookmark => {
                if self.bookmark_new {
                    ui.label("Website address");
                    ui.text_edit_singleline(&mut self.draft_url);
                }
                ui.label("Name");
                ui.text_edit_singleline(&mut self.draft_name);
                ui.label("Folder");
                ui.text_edit_singleline(&mut self.draft_folder);
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(is_web_url(&self.draft_url), egui::Button::new("Save"))
                        .clicked()
                    {
                        actions.push(Action::SaveBookmark {
                            url: self.draft_url.clone(),
                            title: self.draft_name.clone(),
                            folder: self.draft_folder.clone(),
                        });
                        self.close_panel();
                    }
                    if view.db.is_bookmarked(&self.draft_url) && ui.button("Remove").clicked() {
                        actions.push(Action::RemoveBookmark(self.draft_url.clone()));
                        self.close_panel();
                    }
                });
            }
            Panel::ClearData => {
                egui::ComboBox::from_id_salt("clear_range")
                    .selected_text(match self.clear_hours {
                        1 => "Last hour",
                        24 => "Last 24 hours",
                        168 => "Last 7 days",
                        720 => "Last 30 days",
                        _ => "All time",
                    })
                    .show_ui(ui, |ui| {
                        for (hours, label) in [
                            (1, "Last hour"),
                            (24, "Last 24 hours"),
                            (168, "Last 7 days"),
                            (720, "Last 30 days"),
                            (0, "All time"),
                        ] {
                            ui.selectable_value(&mut self.clear_hours, hours, label);
                        }
                    });
                ui.checkbox(&mut self.clear_history, "Browsing history");
                ui.checkbox(&mut self.clear_downloads, "Download history");
                ui.add_enabled_ui(self.clear_hours == 0, |ui| {
                    ui.checkbox(&mut self.clear_sites, "Cookies and site data");
                });
                if self.clear_hours != 0 {
                    self.clear_sites = false;
                }
                if ui
                    .add_enabled(
                        self.clear_history || self.clear_downloads || self.clear_sites,
                        egui::Button::new("Clear data"),
                    )
                    .clicked()
                {
                    actions.push(Action::ClearData {
                        hours: self.clear_hours,
                        history: self.clear_history,
                        downloads: self.clear_downloads,
                        sites: self.clear_sites,
                    });
                    self.close_panel();
                }
            }
            Panel::ProfileName(create) => {
                ui.label("Profile name");
                ui.text_edit_singleline(&mut self.draft_name);
                if ui
                    .add_enabled(
                        !self.draft_name.trim().is_empty(),
                        egui::Button::new("Save profile"),
                    )
                    .clicked()
                {
                    let name = self.draft_name.trim().to_owned();
                    actions.push(if create {
                        Action::AddProfile(name)
                    } else {
                        Action::UpdateProfile(name)
                    });
                    self.close_panel();
                }
            }
            Panel::Import => {
                ui.label("Path to a Nexora bookmark JSON file");
                ui.text_edit_singleline(&mut self.draft_path);
                if ui
                    .add_enabled(!self.draft_path.is_empty(), egui::Button::new("Import"))
                    .clicked()
                {
                    actions.push(Action::ImportBookmarks(self.draft_path.clone()));
                    self.close_panel();
                }
            }
            Panel::Setting(key) => {
                ui.label(&key);
                ui.text_edit_singleline(&mut self.draft_name);
                if ui.button("Save setting").clicked() {
                    actions.push(Action::SetSetting(key, self.draft_name.clone()));
                    self.close_panel();
                }
            }
            #[cfg(target_os = "windows")]
            Panel::Extensions => {
                if !view.extension_status.is_empty() {
                    ui.label(view.extension_status);
                }
                for extension in view.extensions {
                    ui.push_id(&extension.id, |ui| {
                        let mut enabled = extension.enabled;
                        if ui
                            .add_enabled(
                                !view.extension_busy,
                                egui::Checkbox::new(&mut enabled, &extension.name),
                            )
                            .changed()
                        {
                            actions
                                .push(Action::ChangeExtension(extension.id.clone(), Some(enabled)));
                        }
                        if self.remove_extension.as_ref() == Some(&extension.id) {
                            ui.horizontal(|ui| {
                                if ui
                                    .add_enabled(
                                        !view.extension_busy,
                                        egui::Button::new("Confirm removal"),
                                    )
                                    .clicked()
                                {
                                    actions
                                        .push(Action::ChangeExtension(extension.id.clone(), None));
                                    self.remove_extension = None;
                                }
                                if ui.button("Cancel").clicked() {
                                    self.remove_extension = None;
                                }
                            });
                        } else if ui
                            .add_enabled(!view.extension_busy, egui::Button::new("Remove"))
                            .clicked()
                        {
                            self.remove_extension = Some(extension.id.clone());
                        }
                    });
                }
                ui.separator();
                ui.label("Install an unpacked extension");
                ui.label(
                    "Extensions can read and change website data. Install only folders you trust.",
                );
                ui.text_edit_singleline(&mut self.extension_path)
                    .on_hover_text("Absolute folder path containing manifest.json");
                ui.checkbox(
                    &mut self.trust_extension,
                    "I trust this extension and its permissions",
                );
                if ui
                    .add_enabled(
                        !view.extension_busy
                            && self.trust_extension
                            && !self.extension_path.trim().is_empty(),
                        egui::Button::new("Install extension"),
                    )
                    .clicked()
                {
                    actions.push(Action::InstallExtension(
                        self.extension_path.trim().to_owned(),
                    ));
                    self.trust_extension = false;
                }
                if ui
                    .add_enabled(!view.extension_busy, egui::Button::new("Refresh"))
                    .clicked()
                {
                    actions.push(Action::LoadExtensions);
                }
            }
            #[cfg(target_os = "windows")]
            Panel::Credential => {
                ui.label("Website address");
                ui.text_edit_singleline(&mut self.draft_url);
                ui.label("Username");
                ui.text_edit_singleline(&mut self.draft_name);
                ui.label("Password");
                ui.add(egui::TextEdit::singleline(&mut *self.draft_password).password(true));
                if ui.button("Generate password").clicked() {
                    *self.draft_password =
                        nexora::vault::credentials::generate().as_str().to_owned();
                }
                if ui.button("Save password").clicked() {
                    let password =
                        nexora::vault::Secret::new(std::mem::take(&mut *self.draft_password));
                    actions.push(Action::SaveCredential {
                        id: self.draft_id.take(),
                        origin: self.draft_url.clone(),
                        username: self.draft_name.clone(),
                        password,
                    });
                    self.close_panel();
                }
            }
            Panel::TabSearch => {
                ui.text_edit_singleline(&mut self.query);
                let query = self.query.to_lowercase();
                for tab in view.tabs.records().iter().filter(|t| {
                    format!("{} {}", t.title, t.url)
                        .to_lowercase()
                        .contains(&query)
                }) {
                    if ui
                        .button(format!("{}  ·  {}", tab.title, tab.url))
                        .clicked()
                    {
                        actions.push(Action::SwitchTab(tab.id.clone()));
                        self.close_panel();
                    }
                }
            }
        }
    }

    fn draw_page(
        &mut self,
        ui: &mut Ui,
        page: &str,
        view: &BrowserView<'_>,
        actions: &mut Vec<Action>,
    ) {
        if self.page_key != page {
            self.page_key = page.to_owned();
            self.page_query.clear();
            self.limit = 50;
        }
        egui::ScrollArea::vertical()
            .id_salt("page_scroll")
            .show(ui, |ui| {
                let mut contents = |ui: &mut Ui| {
                    ui.add_space(18.0);
                    if !self.notice.is_empty() {
                        ui.horizontal(|ui| {
                            ui.label(&self.notice);
                            if ui.button("Dismiss").clicked() {
                                self.notice.clear();
                            }
                        });
                    }
                    match page {
                        "nexora://home" => {
                            let width = (ui.ctx().screen_rect().width() - 32.0).min(560.0);
                            ui.vertical_centered(|ui| {
                                ui.add_space((ui.ctx().screen_rect().height() * 0.16).min(130.0));
                                if self.home_logo.is_none() {
                                    self.home_logo = crate::favicon::decode_png(include_bytes!(
                                        "../assets/icon-256.png"
                                    ))
                                    .map(|image| {
                                        ui.ctx().load_texture(
                                            "nexora-logo",
                                            image,
                                            egui::TextureOptions::LINEAR,
                                        )
                                    });
                                }
                                if let Some(logo) = &self.home_logo {
                                    ui.add(
                                        egui::Image::from_texture((logo.id(), vec2(64.0, 64.0)))
                                            .rounding(32.0),
                                    );
                                }
                                ui.heading(RichText::new("Nexora").size(36.0).strong());
                                ui.add_space(16.0);
                                let response = ui.add_sized(
                                    vec2(width, 38.0),
                                    egui::TextEdit::singleline(&mut self.page_query)
                                        .hint_text("Search the web")
                                        .margin(vec2(36.0, 8.0)),
                                );
                                let icon = egui::Rect::from_min_size(
                                    response.rect.left_center() + vec2(2.0, -16.0),
                                    vec2(30.0, 32.0),
                                );
                                let search =
                                    ui.interact(icon, ui.id().with("home-search"), Sense::click());
                                let center = icon.center() + vec2(-1.0, -1.0);
                                let stroke = Stroke::new(1.8_f32, ui.visuals().text_color());
                                ui.painter()
                                    .circle_stroke(center - vec2(1.5, 1.5), 5.5, stroke);
                                ui.painter().line_segment(
                                    [center + vec2(2.5, 2.5), center + vec2(7.5, 7.5)],
                                    stroke,
                                );
                                if (enter_submitted(&response) || search.clicked())
                                    && !self.page_query.trim().is_empty()
                                {
                                    actions.push(Action::Navigate(self.page_query.clone()));
                                    self.page_query.clear();
                                }
                                ui.add_space(18.0);
                                let shortcuts: Vec<_> = view
                                    .db
                                    .get_bookmarks()
                                    .unwrap_or_default()
                                    .into_iter()
                                    .filter(|b| b.folder == "New tab")
                                    .map(Some)
                                    .chain(std::iter::once(None))
                                    .collect();
                                let tile = (width / 3.0).clamp(70.0, 120.0);
                                let spacing = ui.spacing().item_spacing.x;
                                let columns =
                                    ((width + spacing) / (tile + spacing)).floor().max(1.0)
                                        as usize;
                                for row in shortcuts.chunks(columns) {
                                    ui.horizontal(|ui| {
                                        let row_width = tile * row.len() as f32
                                            + spacing * row.len().saturating_sub(1) as f32;
                                        ui.add_space(
                                            ((ui.available_width() - row_width) / 2.0).max(0.0),
                                        );
                                        for shortcut in row {
                                            if let Some(bookmark) = shortcut {
                                                let title: String =
                                                    bookmark.title.chars().take(16).collect();
                                                if ui
                                                    .add_sized(
                                                        vec2(tile, 32.0),
                                                        egui::Button::new(title),
                                                    )
                                                    .on_hover_text(&bookmark.title)
                                                    .clicked()
                                                {
                                                    actions.push(Action::Navigate(
                                                        bookmark.url.clone(),
                                                    ));
                                                }
                                            } else if ui
                                                .add_sized(
                                                    vec2(tile, 32.0),
                                                    egui::Button::new("Add shortcut"),
                                                )
                                                .clicked()
                                            {
                                                self.bookmark_new = true;
                                                self.draft_url.clear();
                                                self.draft_name.clear();
                                                self.draft_folder = "New tab".into();
                                                self.panel = Some(Panel::Bookmark);
                                            }
                                        }
                                    });
                                }
                            });
                        }
                        "nexora://history" => {
                            ui.heading(RichText::new("History").size(24.0));
                            ui.add_space(8.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.page_query)
                                    .hint_text("Search history")
                                    .desired_width(ui.available_width().min(480.0)),
                            );
                            ui.add_space(8.0);
                            if ui.button("Clear browsing data").clicked() {
                                self.clear_data();
                            }
                            let records = view
                                .db
                                .query_history(&self.page_query, self.limit)
                                .unwrap_or_default();
                            if records.is_empty() {
                                ui.label("No history found.");
                            }
                            let mut day = String::new();
                            for record in &records {
                                let date =
                                    chrono::DateTime::from_timestamp_millis(record.visit_time)
                                        .map(|d| d.format("%Y-%m-%d").to_string())
                                        .unwrap_or_default();
                                if date != day {
                                    ui.separator();
                                    ui.strong(&date);
                                    day = date;
                                }
                                ui.horizontal(|ui| {
                                    if ui
                                        .button(&record.title)
                                        .on_hover_text(&record.url)
                                        .clicked()
                                    {
                                        actions.push(Action::Navigate(record.url.clone()));
                                    }
                                    if ui.button("Delete").clicked() {
                                        actions.push(Action::DeleteHistory(record.id));
                                    }
                                });
                            }
                            if records.len() == self.limit && ui.button("Load more").clicked() {
                                self.limit = self.limit.saturating_add(50);
                            }
                        }
                        "nexora://bookmarks" => {
                            ui.heading(RichText::new("Bookmarks").size(24.0));
                            ui.add_space(8.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.page_query)
                                    .hint_text("Search bookmarks")
                                    .desired_width(ui.available_width().min(480.0)),
                            );
                            ui.add_space(8.0);
                            if !view.private {
                                ui.horizontal(|ui| {
                                    if ui.button("Add bookmark").clicked() {
                                        self.bookmark_new = true;
                                        self.draft_url.clear();
                                        self.draft_name.clear();
                                        self.draft_folder = "Bookmarks bar".into();
                                        self.panel = Some(Panel::Bookmark);
                                    }
                                    if ui.button("Import").clicked() {
                                        self.draft_path.clear();
                                        self.panel = Some(Panel::Import);
                                    }
                                    if ui.button("Export").clicked() {
                                        actions.push(Action::ExportBookmarks);
                                    }
                                });
                            }
                            let query = self.page_query.to_lowercase();
                            let mut bookmarks = view.db.get_bookmarks().unwrap_or_default();
                            bookmarks
                                .sort_by(|a, b| (&a.folder, &a.title).cmp(&(&b.folder, &b.title)));
                            let mut folder = String::new();
                            if bookmarks.is_empty() {
                                ui.label("No bookmarks yet.");
                            }
                            for b in bookmarks.iter().filter(|b| {
                                format!("{} {} {}", b.title, b.url, b.folder)
                                    .to_lowercase()
                                    .contains(&query)
                            }) {
                                if folder != b.folder {
                                    ui.separator();
                                    ui.strong(&b.folder);
                                    folder.clone_from(&b.folder);
                                }
                                ui.horizontal(|ui| {
                                    if ui.button(&b.title).on_hover_text(&b.url).clicked() {
                                        actions.push(Action::Navigate(b.url.clone()));
                                    }
                                    if ui.button("Edit").clicked() {
                                        self.bookmark(&b.url, &b.title, view.db);
                                    }
                                    if ui.button("Remove").clicked() {
                                        actions.push(Action::RemoveBookmark(b.url.clone()));
                                    }
                                });
                            }
                        }
                        "nexora://downloads" => {
                            ui.heading(RichText::new("Downloads").size(24.0));
                            ui.add_space(8.0);
                            let records = view.db.get_downloads().unwrap_or_default();
                            if records.is_empty() {
                                ui.label("No downloads yet.");
                            }
                            for record in records {
                                ui.horizontal(|ui| {
                                    ui.label(&record.filename);
                                    ui.label(&record.status);
                                    if ui
                                        .add_enabled(
                                            record.status == "completed",
                                            egui::Button::new("Open"),
                                        )
                                        .clicked()
                                    {
                                        actions.push(Action::OpenDownload(record.target_path));
                                    }
                                });
                            }
                        }
                        "nexora://settings" => self.settings_page(ui, view, actions),
                        #[cfg(target_os = "windows")]
                        "nexora://passwords" if !view.private => {
                            ui.heading("Password manager");
                            if ui.button("Add password").clicked() {
                                self.draft_url.clear();
                                self.draft_name.clear();
                                self.draft_id = None;
                                self.panel = Some(Panel::Credential);
                            }
                            match nexora::vault::windows_key::open_vault(view.db)
                                .and_then(|key| nexora::vault::credentials::list(view.db, &key))
                            {
                                Ok(entries) if entries.is_empty() => {
                                    ui.label("No saved passwords.");
                                }
                                Ok(entries) => {
                                    for entry in entries {
                                        ui.horizontal(|ui| {
                                            ui.label(&entry.origin);
                                            ui.label(&entry.username);
                                            if ui.button("Edit").clicked() {
                                                self.draft_id = Some(entry.id.clone());
                                                self.draft_url = entry.origin.clone();
                                                self.draft_name = entry.username.clone();
                                                self.panel = Some(Panel::Credential);
                                            }
                                            if ui.button("Delete").clicked() {
                                                actions.push(Action::DeleteCredential(
                                                    entry.id.clone(),
                                                ));
                                            }
                                        });
                                    }
                                }
                                Err(_) => {
                                    ui.label("Unable to open the local password vault.");
                                }
                            }
                        }
                        _ => {
                            ui.label("Page unavailable.");
                        }
                    }
                };
                if page == "nexora://home" {
                    contents(ui);
                } else {
                    let available = ui.available_width();
                    let content_width = (available - 32.0).clamp(1.0, 850.0);
                    let padding =
                        ((available - content_width) * 0.5 - ui.spacing().item_spacing.x).max(0.0);
                    ui.horizontal_top(|ui| {
                        ui.add_space(padding);
                        ui.vertical(|ui| {
                            ui.set_width(content_width);
                            contents(ui);
                        });
                    });
                }
            });
    }

    fn settings_page(&mut self, ui: &mut Ui, view: &BrowserView<'_>, actions: &mut Vec<Action>) {
        ui.heading("Settings");
        for (key, label, default, options) in [
            (
                "theme",
                "Appearance",
                "system",
                &["system", "light", "dark"][..],
            ),
            (
                "accent",
                "Accent color",
                "blue",
                &[
                    "blue", "teal", "green", "olive", "amber", "orange", "red", "rose", "purple",
                    "indigo",
                ][..],
            ),
            (
                "search_engine",
                "Search engine",
                "google",
                &["google", "duckduckgo", "brave", "bing"][..],
            ),
            (
                "startup",
                "On startup",
                "restore",
                &["restore", "home", "pages"][..],
            ),
        ] {
            if view.private && key == "startup" {
                continue;
            }
            let value = view.db.get_setting(key, default);
            ui.horizontal(|ui| {
                ui.label(label);
                egui::ComboBox::from_id_salt(key)
                    .selected_text(&value)
                    .show_ui(ui, |ui| {
                        for option in options {
                            if ui.selectable_label(value == *option, *option).clicked()
                                && value != *option
                            {
                                actions.push(Action::SetSetting(key.into(), (*option).into()));
                            }
                        }
                    });
            });
        }
        ui.separator();
        for (key, label, default) in [
            ("show_home_button", "Show home button", false),
            ("show_landscape", "Show landscape on new tabs", true),
            ("show_bookmarks_bar", "Show bookmarks bar", false),
            ("shield_enabled", "Block known trackers", true),
            ("https_only", "Prefer HTTPS", true),
        ] {
            let mut value = view
                .db
                .get_setting(key, if default { "true" } else { "false" })
                == "true";
            if ui.checkbox(&mut value, label).changed() {
                actions.push(Action::SetSetting(key.into(), value.to_string()));
            }
        }
        if !view.private {
            #[cfg(target_os = "windows")]
            {
                let mut reputation = view.db.get_setting("online_reputation", "false") == "true";
                if ui
                    .checkbox(
                        &mut reputation,
                        "Use Microsoft SmartScreen for online reputation checks",
                    )
                    .changed()
                {
                    actions.push(Action::SetSetting(
                        "online_reputation".into(),
                        reputation.to_string(),
                    ));
                }
                ui.label("SmartScreen may send site and download information to Microsoft.");
            }
            let mut online = view.db.get_setting("online_suggestions", "false") == "true";
            if ui
                .checkbox(
                    &mut online,
                    "Send eligible search text to DuckDuckGo for suggestions",
                )
                .changed()
            {
                actions.push(Action::SetSetting(
                    "online_suggestions".into(),
                    online.to_string(),
                ));
            }
        }
        for (key, label, default) in [
            ("home_page", "Home page", "nexora://home"),
            ("download_directory", "Download folder", ""),
            (
                "startup_pages",
                "Startup pages (JSON)",
                "[\"nexora://home\"]",
            ),
        ] {
            if view.private && key == "startup_pages" {
                continue;
            }
            ui.horizontal(|ui| {
                ui.label(label);
                ui.label(view.db.get_setting(key, default));
                if ui.button("Edit").clicked() {
                    self.draft_name = view.db.get_setting(key, default);
                    self.panel = Some(Panel::Setting(key.into()));
                }
            });
        }
        ui.separator();
        if ui.button("Clear browsing data").clicked() {
            self.clear_data();
        }
        #[cfg(target_os = "windows")]
        if ui.button("Manage passwords").clicked() && !view.private {
            actions.push(Action::Navigate("nexora://passwords".into()));
        }
        #[cfg(target_os = "windows")]
        {
            let firewall = nexora::security::PermissionFirewall::new();
            ui.heading("Site permissions");
            for kind in PermissionKind::ALL {
                let state = firewall.default_state(view.db, kind);
                ui.horizontal(|ui| {
                    ui.label(kind.label());
                    for (option, label) in [
                        (PermissionState::Prompt, "Ask"),
                        (PermissionState::Deny, "Block"),
                    ] {
                        if ui.selectable_label(state == option, label).clicked() && state != option
                        {
                            actions.push(Action::SetPermission {
                                origin: None,
                                kind,
                                state: option,
                            });
                        }
                    }
                });
            }
            for exception in firewall.exceptions(view.db).unwrap_or_default() {
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "{} · {} · {:?}",
                        exception.origin,
                        exception.kind.label(),
                        exception.state
                    ));
                    if ui.button("Reset").clicked() {
                        actions.push(Action::ResetPermission {
                            origin: exception.origin.clone(),
                            kind: exception.kind,
                        });
                    }
                });
            }
        }
    }
}

fn enter_submitted(response: &egui::Response) -> bool {
    (response.has_focus() || response.lost_focus())
        && response
            .ctx
            .input(|input| input.key_pressed(egui::Key::Enter))
}

fn menu_button(ui: &mut Ui, label: &str, shortcut: &str, enabled: bool) -> bool {
    ui.add_enabled_ui(enabled, |ui| {
        ui.add_sized(
            vec2(ui.available_width(), 27.0),
            egui::Button::new(label).shortcut_text(if shortcut.is_empty() {
                " "
            } else {
                shortcut
            }),
        )
        .clicked()
    })
    .inner
}

fn site_zoom(db: &NexoraDatabase, url: &str) -> u32 {
    url::Url::parse(url)
        .ok()
        .and_then(|u| {
            db.get_setting(&format!("zoom:{}", u.origin().ascii_serialization()), "100")
                .parse()
                .ok()
        })
        .filter(|v| (25..=500).contains(v))
        .unwrap_or(100)
}

fn address_text(url: &str) -> String {
    if url == "nexora://home" {
        String::new()
    } else {
        url.to_owned()
    }
}

fn accent_color(name: &str) -> Color32 {
    match name {
        "teal" => Color32::from_rgb(0, 116, 115),
        "green" => Color32::from_rgb(42, 113, 63),
        "olive" => Color32::from_rgb(91, 108, 36),
        "amber" => Color32::from_rgb(148, 89, 0),
        "orange" => Color32::from_rgb(167, 69, 23),
        "red" => Color32::from_rgb(169, 49, 56),
        "rose" => Color32::from_rgb(163, 48, 98),
        "purple" => Color32::from_rgb(113, 71, 161),
        "indigo" => Color32::from_rgb(67, 78, 161),
        _ => Color32::from_rgb(38, 92, 168),
    }
}

struct IconButton(Icon);

fn icon_button(icon: Icon) -> IconButton {
    IconButton(icon)
}

impl egui::Widget for IconButton {
    fn ui(self, ui: &mut Ui) -> egui::Response {
        let size = vec2(28.0, 28.0).min(ui.available_size());
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let visuals = ui.style().interact(&response);
        if response.hovered() || response.is_pointer_button_down_on() {
            ui.painter().rect_filled(rect, 8.0, visuals.bg_fill);
        }
        let stroke = Stroke::new(1.8_f32, visuals.fg_stroke.color);
        let center = rect.center();
        let point = |x: f32, y: f32| center + vec2(x, y);
        let line = |a: (f32, f32), b: (f32, f32)| {
            ui.painter()
                .line_segment([point(a.0, a.1), point(b.0, b.1)], stroke);
        };
        match self.0 {
            Icon::Back | Icon::Forward => {
                let direction = if matches!(self.0, Icon::Back) {
                    -1.0
                } else {
                    1.0
                };
                line((-7.0 * direction, 0.0), (7.0 * direction, 0.0));
                line((7.0 * direction, 0.0), (1.0 * direction, -6.0));
                line((7.0 * direction, 0.0), (1.0 * direction, 6.0));
            }
            Icon::Reload => {
                let points: Vec<_> = (0..=24)
                    .map(|i| {
                        let angle = -0.6 + i as f32 * 5.1 / 24.0;
                        point(7.0 * angle.cos(), 7.0 * angle.sin())
                    })
                    .collect();
                ui.painter().add(egui::Shape::line(points, stroke));
                line((5.8, -4.0), (2.0, -4.0));
                line((5.8, -4.0), (5.8, -8.0));
            }
            Icon::Home => {
                line((-8.0, 0.0), (0.0, -8.0));
                line((0.0, -8.0), (8.0, 0.0));
                line((-5.0, -2.0), (-5.0, 7.0));
                line((-5.0, 7.0), (5.0, 7.0));
                line((5.0, 7.0), (5.0, -2.0));
            }
            Icon::Star => {
                let mut points: Vec<_> = (0..10)
                    .map(|i| {
                        let angle =
                            -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                        let radius = if i % 2 == 0 { 8.5 } else { 3.8 };
                        point(radius * angle.cos(), radius * angle.sin())
                    })
                    .collect();
                points.push(points[0]);
                ui.painter().add(egui::Shape::line(points, stroke));
            }
            Icon::Menu => {
                for y in [-6.0, 0.0, 6.0] {
                    ui.painter().circle_filled(point(0.0, y), 1.8, stroke.color);
                }
            }
            Icon::Plus => {
                line((-6.0, 0.0), (6.0, 0.0));
                line((0.0, -6.0), (0.0, 6.0));
            }
            Icon::Close => {
                line((-5.0, -5.0), (5.0, 5.0));
                line((-5.0, 5.0), (5.0, -5.0));
            }
            #[cfg(target_os = "windows")]
            Icon::Extensions => {
                let points = [
                    (-8.0, -5.0),
                    (-3.0, -5.0),
                    (-3.0, -7.0),
                    (0.0, -9.0),
                    (3.0, -7.0),
                    (3.0, -5.0),
                    (7.0, -5.0),
                    (7.0, -1.0),
                    (4.0, 0.0),
                    (4.0, 3.0),
                    (7.0, 4.0),
                    (7.0, 8.0),
                    (1.0, 8.0),
                    (0.0, 5.0),
                    (-3.0, 5.0),
                    (-4.0, 8.0),
                    (-8.0, 8.0),
                    (-8.0, -5.0),
                ];
                ui.painter().add(egui::Shape::line(
                    points.into_iter().map(|(x, y)| point(x, y)).collect(),
                    stroke,
                ));
            }
        }
        let label = match self.0 {
            Icon::Back => "Back",
            Icon::Forward => "Forward",
            Icon::Reload => "Reload",
            Icon::Home => "Home",
            Icon::Star => "Bookmark",
            Icon::Menu => "Menu",
            Icon::Plus => "New tab",
            Icon::Close => "Close tab",
            #[cfg(target_os = "windows")]
            Icon::Extensions => "Extensions",
        };
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
        });
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_submits_a_single_line_edit_after_focus_is_released() {
        let ctx = Context::default();
        let mut value = String::from("example");
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.text_edit_singleline(&mut value).request_focus();
            });
        });
        let mut submitted = false;
        let input = egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                submitted = enter_submitted(&ui.text_edit_singleline(&mut value));
            });
        });
        assert!(submitted);
    }
}
