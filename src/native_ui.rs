use crate::commands::BrowserAction as Action;
use egui::{vec2, Color32, Context, RichText, Sense, Stroke, Ui};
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
    #[cfg(target_os = "windows")]
    Stop,
    Home,
    Star,
    Menu,
    Plus,
    #[cfg(target_os = "windows")]
    TabSearch,
    #[cfg(target_os = "windows")]
    Extensions,
    Download,
    Lock,
    Warning,
}

#[derive(Clone, PartialEq, Eq)]
enum Panel {
    Menu,
    Tools,
    Profile,
    Tab(String),
    TabGroup(Option<String>, String),
    Suggestions,
    Bookmark,
    BookmarkBarItem(String),
    BookmarkBarOverflow,
    Downloads,
    ConfirmDownload(String),
    ClearData,
    ProfileName(bool),
    Import,
    Setting(String),
    Site,
    #[cfg(target_os = "windows")]
    Credential,
    #[cfg(target_os = "windows")]
    Extensions,
    TabSearch,
}

const PROFILE_COLORS: &[(&str, &str)] = &[
    ("blue", "#4285f4"),
    ("teal", "#009688"),
    ("green", "#34a853"),
    ("amber", "#fbbc05"),
    ("orange", "#ff7043"),
    ("red", "#ea4335"),
    ("purple", "#9c27b0"),
    ("slate", "#607d8b"),
];

const GROUP_COLORS: &[(&str, &str)] = &[
    ("Blue", "#4285f4"),
    ("Red", "#ea4335"),
    ("Yellow", "#fbbc05"),
    ("Green", "#34a853"),
    ("Orange", "#ff7043"),
    ("Purple", "#ab47bc"),
    ("Teal", "#26a69a"),
    ("Grey", "#78909c"),
];

pub struct NativeUi {
    pub overlays: Vec<egui::Rect>,
    site_anchor: Option<egui::Rect>,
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
    draft_color: String,
    draft_rule: String,
    draft_startup_url: String,
    #[cfg(target_os = "windows")]
    draft_id: Option<String>,
    bookmark_new: bool,
    bookmark_folder_filter: String,
    draft_folder_rename: String,
    settings_section: String,
    page_key: String,
    page_query: String,
    selected_history: std::collections::HashSet<i64>,
    suggestion_index: isize,
    find_open: bool,
    find_focus: bool,
    find_text: String,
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
    bookmark_icons: std::collections::HashMap<String, (String, Option<egui::TextureHandle>)>,
    home_logo: Option<egui::TextureHandle>,
    landscape: Option<egui::TextureHandle>,
    custom_ntp_loaded: String,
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
            overlays: Vec::new(),
            site_anchor: None,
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
            draft_color: "#4285f4".into(),
            draft_rule: String::new(),
            draft_startup_url: String::new(),
            #[cfg(target_os = "windows")]
            draft_id: None,
            bookmark_new: false,
            bookmark_folder_filter: String::new(),
            draft_folder_rename: String::new(),
            settings_section: "appearance".into(),
            page_key: String::new(),
            page_query: String::new(),
            selected_history: std::collections::HashSet::new(),
            suggestion_index: -1,
            find_open: false,
            find_focus: false,
            find_text: String::new(),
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
            bookmark_icons: std::collections::HashMap::new(),
            home_logo: None,
            landscape: None,
            custom_ntp_loaded: String::new(),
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
    pub security: &'a nexora::security::NexoraSecurityManager,
    pub private: bool,
    pub can_back: bool,
    pub can_forward: bool,
    #[cfg(target_os = "windows")]
    pub loading: bool,
    pub system_dark: bool,
    pub audio: &'a std::collections::HashMap<String, (bool, bool)>,
    pub reader: Option<&'a nexora::engine::nano_reader::ReaderArticle>,
    pub source: Option<&'a (String, String)>,
    pub online_terms: &'a [String],
    pub online_query: &'a str,
    pub active_downloads: usize,
    #[cfg(target_os = "windows")]
    pub pending_permission: Option<&'a (String, String, PermissionKind)>,
    #[cfg(target_os = "windows")]
    pub extensions: &'a [crate::commands::ExtensionInfo],
    #[cfg(target_os = "windows")]
    pub extension_status: &'a str,
    #[cfg(target_os = "windows")]
    pub extension_busy: bool,
}

impl BrowserView<'_> {
    fn pending_permission_space(&self) -> f32 {
        #[cfg(target_os = "windows")]
        {
            if self.pending_permission.is_some() {
                48.0
            } else {
                0.0
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            0.0
        }
    }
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

    fn bookmark_icon(
        &mut self,
        ctx: &Context,
        url: &str,
        data: Option<&str>,
    ) -> Option<egui::TextureId> {
        let data = data?;
        if data.is_empty() {
            return None;
        }
        let entry = self
            .bookmark_icons
            .entry(url.to_owned())
            .or_insert_with(|| (String::new(), None));
        if entry.0 != data {
            entry.0 = data.to_owned();
            entry.1 = crate::favicon::decode(data).map(|image| {
                ctx.load_texture(format!("bm-{url}"), image, egui::TextureOptions::LINEAR)
            });
        }
        entry.1.as_ref().map(egui::TextureHandle::id)
    }

    pub fn show_find(&mut self) {
        self.find_open = true;
        self.find_focus = true;
    }

    pub fn hide_find(&mut self) {
        self.find_open = false;
        self.find_focus = false;
        self.find_text.clear();
    }

    pub fn set_find_query(&mut self, query: String) {
        self.find_text = query;
    }

    pub fn find_query(&self) -> &str {
        &self.find_text
    }

    #[cfg(target_os = "windows")]
    pub fn set_extension_path(&mut self, path: String) {
        self.extension_path = path;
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

    pub fn confirm_download(&mut self, path: String) {
        self.panel = Some(Panel::ConfirmDownload(path));
    }

    pub fn refresh_page(&mut self) {
        self.close_panel();
        self.address = address_text(&self.address_url);
        self.limit = 50;
        self.notice.clear();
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
        self.draft_folder = existing.map_or_else(
            || nexora::vault::BOOKMARKS_BAR_FOLDER.to_owned(),
            |b| b.folder,
        );
        self.panel = Some(Panel::Bookmark);
    }

    pub fn draw(&mut self, ctx: &Context, view: BrowserView<'_>) -> (f32, Vec<Action>) {
        self.overlays.clear();
        self.site_anchor = None;
        let previous_panel = self.panel.clone();
        let mut actions = Vec::new();
        let theme = view.db.get_setting("theme", "system");
        let dark = if view.private {
            true
        } else {
            match theme.as_str() {
                "light" => false,
                "dark" => true,
                _ => view.system_dark,
            }
        };
        let mut visuals = if dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        let accent = if view.private {
            Color32::from_rgb(138, 108, 209)
        } else {
            accent_color(&view.db.get_setting("accent", "blue"))
        };
        visuals.selection.bg_fill = accent;
        visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
        visuals.widgets.active.bg_fill = accent;
        let checkbox_stroke = if dark {
            Color32::from_rgb(164, 170, 182)
        } else {
            Color32::from_rgb(104, 111, 124)
        };
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.2, checkbox_stroke);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.4, checkbox_stroke);
        visuals.panel_fill = if view.private {
            Color32::from_rgb(24, 22, 32)
        } else if dark {
            Color32::from_rgb(29, 30, 34)
        } else {
            Color32::from_rgb(229, 235, 246)
        };
        visuals.window_fill = if view.private {
            Color32::from_rgb(44, 41, 56)
        } else if dark {
            Color32::from_rgb(54, 56, 64)
        } else {
            Color32::from_rgb(248, 250, 255)
        };
        visuals.extreme_bg_color = if view.private {
            Color32::from_rgb(29, 27, 38)
        } else if dark {
            Color32::from_rgb(34, 35, 40)
        } else {
            Color32::from_rgb(255, 255, 255)
        };
        visuals.hyperlink_color = accent;
        visuals.window_corner_radius = 10.0.into();
        let toolbar = visuals.window_fill;
        let field = visuals.extreme_bg_color;
        let strip = visuals.panel_fill;
        if dark {
            visuals.override_text_color = Some(Color32::from_rgb(222, 225, 233));
            visuals.widgets.inactive.fg_stroke.color = Color32::from_rgb(195, 198, 208);
        }
        ctx.set_visuals(visuals);

        let active = view.tabs.records().iter().find(|t| t.is_active).unwrap();
        self.favicons
            .retain(|id, _| view.tabs.records().iter().any(|tab| tab.id == *id));
        let active_changed = self.address_owner != active.id;
        let address_changed = active_changed || self.address_url != active.url;
        if address_changed {
            self.address_owner.clone_from(&active.id);
            self.address_url.clone_from(&active.url);
            self.address = address_text(&active.url);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.panel.is_some() {
                self.close_panel();
            } else if self.find_open {
                actions.push(Action::FindClose);
            }
        }
        let width = ctx.content_rect().width();
        let mut bottom = 0.0;
        if self.home_logo.is_none()
            && view
                .tabs
                .records()
                .iter()
                .any(|tab| internal_page(&tab.url))
        {
            self.home_logo = crate::favicon::decode_png(include_bytes!("../assets/icon-256.png"))
                .map(|image| ctx.load_texture("nexora-logo", image, egui::TextureOptions::LINEAR));
        }
        let (bottom, actions) = ctx.root_ui(|ui| {
        let tabs_panel = egui::Panel::top("tabs")
            .frame(
                egui::Frame::NONE
                    .fill(strip)
                    .inner_margin(egui::Margin::symmetric(6, 0)),
            )
            .exact_size(38.0)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.horizontal_centered(|ui| {
                    #[cfg(target_os = "windows")]
                    if ui
                        .add(icon_button(Icon::TabSearch))
                        .on_hover_text("Search tabs")
                        .clicked()
                    {
                        self.show_tabs();
                    }
                    let controls_width = if cfg!(target_os = "windows") {
                        156.0
                    } else {
                        0.0
                    };
                    let strip_bottom = ui.max_rect().bottom();
                    let pinned = view.tabs.records().iter().filter(|tab| tab.pinned).count();
                    let count = view.tabs.records().len().saturating_sub(pinned).max(1);
                    let space = (ui.available_width() - controls_width - 36.0).max(0.0);
                    let available = space - pinned as f32 * 46.0;
                    let active_width = (available / count as f32)
                        .max((available - count.saturating_sub(1) as f32 * 28.0).min(108.0))
                        .clamp(60.0, 240.0);
                    let tab_width = if active.pinned {
                        available / count as f32
                    } else {
                        (available - active_width) / count.saturating_sub(1).max(1) as f32
                    }
                    .clamp(28.0, 240.0);
                    let mut strip_scroll = egui::ScrollArea::horizontal()
                        .max_width(space)
                        .animated(false)
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .auto_shrink([true, true])
                        .id_salt("tabs_scroll");
                    let previous_space = ctx.data_mut(|data| {
                        let key = egui::Id::unique("previous_tab_space");
                        let old = data.get_temp::<f32>(key);
                        data.insert_temp(key, space);
                        old
                    });
                    if active_changed || previous_space != Some(space) {
                        let before: f32 = view
                            .tabs
                            .records()
                            .iter()
                            .take_while(|tab| !tab.is_active)
                            .map(|tab| if tab.pinned { 46.0 } else { tab_width })
                            .sum();
                        let right = before + if active.pinned { 46.0 } else { active_width };
                        strip_scroll =
                            strip_scroll.horizontal_scroll_offset((right - space).max(0.0));
                    }
                    strip_scroll.show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            let mut rendered_groups = std::collections::HashSet::new();
                            for (index, tab) in view.tabs.records().iter().enumerate() {
                                let tab_group = tab
                                    .group_id
                                    .as_deref()
                                    .and_then(|gid| view.tabs.group(gid));
                                if let Some(group) = tab_group {
                                    if rendered_groups.insert(group.id.clone()) {
                                        let gcolor = parse_hex_color(&group.color);
                                        let gtitle = if group.title.is_empty() {
                                            "Group"
                                        } else {
                                            group.title.as_str()
                                        };
                                        let label_galley = ui.painter().layout_no_wrap(
                                            gtitle.to_owned(),
                                            egui::FontId::proportional(11.5),
                                            Color32::WHITE,
                                        );
                                        let badge_w = (label_galley.size().x + 18.0).clamp(32.0, 120.0);
                                        let (brect, bresp) = ui.allocate_exact_size(
                                            vec2(badge_w + 4.0, 36.0),
                                            Sense::click(),
                                        );
                                        let pill = egui::Rect::from_center_size(
                                            egui::pos2(brect.center().x, strip_bottom - 17.0),
                                            vec2(badge_w, 22.0),
                                        );
                                        ui.painter().rect_filled(
                                            pill,
                                            6.0,
                                            if group.collapsed {
                                                gcolor.gamma_multiply(0.7)
                                            } else {
                                                gcolor
                                            },
                                        );
                                        ui.painter().text(
                                            pill.center(),
                                            egui::Align2::CENTER_CENTER,
                                            gtitle,
                                            egui::FontId::proportional(11.5),
                                            Color32::WHITE,
                                        );
                                        let bresp = bresp.on_hover_text(
                                            "Click to collapse or expand group, right-click to edit",
                                        );
                                        if bresp.clicked() {
                                            actions.push(Action::ToggleGroupCollapsed(
                                                group.id.clone(),
                                            ));
                                        }
                                        if bresp.secondary_clicked() {
                                            self.draft_name = group.title.clone();
                                            self.draft_color = group.color.clone();
                                            self.panel = Some(Panel::TabGroup(
                                                Some(group.id.clone()),
                                                tab.id.clone(),
                                            ));
                                        }
                                    }
                                    if group.collapsed && !tab.is_active {
                                        continue;
                                    }
                                }
                                let title = if tab.title.is_empty() {
                                    &tab.url
                                } else {
                                    &tab.title
                                };
                                let (rect, response) = ui.allocate_exact_size(
                                    vec2(
                                        if tab.pinned {
                                            46.0
                                        } else if tab.is_active {
                                            active_width
                                        } else {
                                            tab_width
                                        },
                                        36.0,
                                    ),
                                    Sense::click_and_drag(),
                                );
                                let rect = egui::Rect::from_min_max(
                                    egui::pos2(rect.left(), strip_bottom - 34.0),
                                    egui::pos2(rect.right(), strip_bottom),
                                );
                                if tab.is_active && !ui.clip_rect().contains_rect(rect) {
                                    ui.scroll_to_rect(rect, Some(egui::Align::Center));
                                }
                                if !tab.is_active
                                    && (rect.left() < ui.clip_rect().left() - 0.5
                                        || rect.right() > ui.clip_rect().right() + 0.5)
                                {
                                    continue;
                                }
                                let hovered = ui.rect_contains_pointer(rect);
                                let show_close = !tab.pinned
                                    && (tab.is_active || (hovered && rect.width() >= 60.0));
                                let icon_only = tab.pinned || (!show_close && rect.width() < 65.0);
                                let painter = ui.painter();
                                if tab.is_active || hovered {
                                    painter.rect_filled(
                                        rect,
                                        egui::CornerRadius {
                                            nw: 10,
                                            ne: 10,
                                            sw: 0,
                                            se: 0,
                                        },
                                        if tab.is_active {
                                            ui.visuals().window_fill
                                        } else {
                                            ui.visuals().widgets.hovered.weak_bg_fill
                                        },
                                    );
                                    if tab.is_active {
                                        for (corner, side) in
                                            [(rect.left_bottom(), -1.0), (rect.right_bottom(), 1.0)]
                                        {
                                            let mut mesh = egui::Mesh::default();
                                            mesh.colored_vertex(corner, toolbar);
                                            for n in 0..=10 {
                                                let a =
                                                    n as f32 * std::f32::consts::FRAC_PI_2 / 10.0;
                                                mesh.colored_vertex(
                                                    corner
                                                        + vec2(
                                                            side * (1.0 - a.cos()),
                                                            a.sin() - 1.0,
                                                        ) * 9.0,
                                                    toolbar,
                                                );
                                                if n > 0 {
                                                    mesh.add_triangle(0, n, n + 1);
                                                }
                                            }
                                            painter.add(egui::Shape::mesh(mesh));
                                        }
                                    }
                                } else if index > 0 && !view.tabs.records()[index - 1].is_active {
                                    painter.line_segment(
                                        [
                                            rect.left_top() + vec2(0.0, 9.0),
                                            rect.left_bottom() - vec2(0.0, 9.0),
                                        ],
                                        Stroke::new(
                                            1.0_f32,
                                            ui.visuals()
                                                .widgets
                                                .noninteractive
                                                .fg_stroke
                                                .color
                                                .gamma_multiply(0.35),
                                        ),
                                    );
                                }
                                if let Some(group) = tab_group {
                                    painter.line_segment(
                                        [
                                            rect.left_top() + vec2(6.0, 1.5),
                                            rect.right_top() + vec2(-6.0, 1.5),
                                        ],
                                        Stroke::new(2.5_f32, parse_hex_color(&group.color)),
                                    );
                                }
                                if self.dragged.is_some() && self.drop_target == Some(index) {
                                    painter.line_segment(
                                        [
                                            rect.left_top() + vec2(1.0, 4.0),
                                            rect.left_bottom() + vec2(1.0, -4.0),
                                        ],
                                        Stroke::new(2.5_f32, accent),
                                    );
                                }
                                let icon_rect = egui::Rect::from_center_size(
                                    egui::pos2(
                                        if icon_only {
                                            rect.center().x
                                        } else {
                                            rect.left() + 16.0
                                        },
                                        rect.center().y - 3.0,
                                    ),
                                    vec2(16.0, 16.0),
                                );
                                let texture =
                                    self.tab_icon(ctx, &tab.id, &tab.favicon).or_else(|| {
                                        internal_page(&tab.url)
                                            .then(|| {
                                                self.home_logo.as_ref().map(egui::TextureHandle::id)
                                            })
                                            .flatten()
                                    });
                                if let Some(texture) = texture {
                                    painter.image(
                                        texture,
                                        icon_rect,
                                        egui::Rect::from_min_max(
                                            egui::Pos2::ZERO,
                                            egui::pos2(1.0, 1.0),
                                        ),
                                        Color32::WHITE,
                                    );
                                } else {
                                    let stroke = Stroke::new(
                                        1.0_f32,
                                        ui.visuals().text_color().gamma_multiply(0.7),
                                    );
                                    painter.circle_stroke(icon_rect.center(), 6.5, stroke);
                                    painter.line_segment(
                                        [
                                            icon_rect.center() - vec2(6.0, 0.0),
                                            icon_rect.center() + vec2(6.0, 0.0),
                                        ],
                                        stroke,
                                    );
                                    painter.line_segment(
                                        [
                                            icon_rect.center() - vec2(0.0, 6.0),
                                            icon_rect.center() + vec2(0.0, 6.0),
                                        ],
                                        stroke,
                                    );
                                }
                                if !icon_only {
                                    let is_audible =
                                        view.audio.get(&tab.id).is_some_and(|audio| audio.0);
                                    let is_muted =
                                        view.audio.get(&tab.id).is_some_and(|audio| audio.1);
                                    let label = if is_audible && is_muted {
                                        format!("(Muted) {title}")
                                    } else if is_audible {
                                        format!("(Audio) {title}")
                                    } else {
                                        title.to_owned()
                                    };
                                    let text_rect = egui::Rect::from_min_max(
                                        egui::pos2(rect.left() + 30.0, rect.top()),
                                        egui::pos2(
                                            rect.right() - if show_close { 30.0 } else { 8.0 },
                                            rect.bottom(),
                                        ),
                                    );
                                    if text_rect.width() >= 22.0 {
                                        let color = ui.visuals().text_color();
                                        let mut job = egui::text::LayoutJob::simple_singleline(
                                            label,
                                            egui::FontId::proportional(13.0),
                                            color,
                                        );
                                        job.wrap.max_rows = 1;
                                        job.wrap.max_width = text_rect.width();
                                        job.wrap.break_anywhere = true;
                                        let galley = painter.layout_job(job);
                                        painter
                                            .with_clip_rect(
                                                text_rect.intersect(painter.clip_rect()),
                                            )
                                            .galley(
                                                text_rect.left_center()
                                                    - vec2(0.0, galley.size().y / 2.0 + 3.0),
                                                galley,
                                                color,
                                            );
                                    }
                                }
                                if show_close {
                                    let close_rect = egui::Rect::from_center_size(
                                        egui::pos2(rect.right() - 17.0, rect.center().y - 3.0),
                                        vec2(24.0, 24.0),
                                    );
                                    let close = ui.interact(
                                        close_rect,
                                        ui.make_persistent_id(("close-tab", &tab.id)),
                                        Sense::click(),
                                    );
                                    close.widget_info(|| {
                                        egui::WidgetInfo::labeled(
                                            egui::Role::Button,
                                            true,
                                            "Close tab",
                                        )
                                    });
                                    {
                                        if close.hovered() {
                                            painter.circle_filled(
                                                close_rect.center(),
                                                11.0,
                                                ui.visuals().widgets.hovered.bg_fill,
                                            );
                                        }
                                        let c = close_rect.center();
                                        let stroke =
                                            Stroke::new(1.4_f32, ui.visuals().text_color());
                                        painter.line_segment(
                                            [c + vec2(-4.0, -4.0), c + vec2(4.0, 4.0)],
                                            stroke,
                                        );
                                        painter.line_segment(
                                            [c + vec2(-4.0, 4.0), c + vec2(4.0, -4.0)],
                                            stroke,
                                        );
                                    }
                                    if close.on_hover_text("Close tab").clicked() {
                                        actions.push(Action::CloseTab(tab.id.clone()));
                                    }
                                }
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
                            }
                        });
                    });
                    if ui
                        .add(icon_button(Icon::Plus))
                        .on_hover_text(format!("New tab · {}", display_shortcut("Ctrl+T")))
                        .clicked()
                    {
                        actions.push(Action::NewTab("nexora://home".into()));
                        self.close_panel();
                    }
                    #[cfg(target_os = "windows")]
                    {
                        let drag_width = (ui.available_width() - 153.0).max(0.0);
                        let drag =
                            ui.allocate_response(vec2(drag_width, 36.0), Sense::click_and_drag());
                        if drag.double_clicked() {
                            actions.push(Action::MaximizeWindow);
                        } else if drag.drag_started() {
                            actions.push(Action::DragWindow);
                        }
                        for (kind, title, action) in [
                            (0, "Minimize", Action::MinimizeWindow),
                            (1, "Maximize or restore", Action::MaximizeWindow),
                            (2, "Close window", Action::CloseWindow),
                        ] {
                            if window_control(ui, kind).on_hover_text(title).clicked() {
                                actions.push(action);
                            }
                        }
                    }
                });
            });
        bottom = f32::max(bottom, tabs_panel.response.rect.bottom());
        if ctx.input(|i| i.pointer.any_released()) {
            if let (Some(id), Some(index)) = (self.dragged.take(), self.drop_target.take()) {
                actions.push(Action::MoveTab { id, index });
            }
        }
        let address_panel = egui::Panel::top("address")
            .frame(
                egui::Frame::NONE
                    .fill(toolbar)
                    .inner_margin(egui::Margin::symmetric(6, 0)),
            )
            .exact_size(46.0)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.horizontal_centered(|ui| {
                    ui.add_space(3.0);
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

                    #[cfg(target_os = "windows")]
                    let reload = if view.loading {
                        Icon::Stop
                    } else {
                        Icon::Reload
                    };
                    #[cfg(not(target_os = "windows"))]
                    let reload = Icon::Reload;
                    if ui
                        .add(icon_button(reload))
                        .on_hover_text(if matches!(reload, Icon::Reload) {
                            display_shortcut("Reload · Ctrl+R")
                        } else {
                            "Stop loading".to_owned()
                        })
                        .clicked()
                    {
                        actions.push(match reload {
                            #[cfg(target_os = "windows")]
                            Icon::Stop => Action::StopLoading,
                            _ => {
                                if ctx.input(|i| i.modifiers.shift) && is_web_url(&active.url) {
                                    Action::HardReload
                                } else {
                                    Action::Reload
                                }
                            }
                        });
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
                    let ext = cfg!(target_os = "windows") && !view.private && width > 520.0;
                    let show_downloads = width > 460.0;
                    let incognito_pill = if view.private && width > 620.0 {
                        76.0
                    } else {
                        0.0
                    };
                    let trailing = 36.0
                        * (1 + usize::from(width > 540.0)
                            + usize::from(ext)
                            + usize::from(show_downloads)) as f32
                        + incognito_pill;
                    let available = (ui.available_width() - trailing).max(90.0);
                    let (pill, _) = ui.allocate_exact_size(vec2(available, 34.0), Sense::hover());
                    ui.painter().rect_filled(pill, 17.0, field);
                    {
                        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(pill));
                        let left = if internal_page(&active.url)
                            && active.url != "nexora://home"
                            && available > 210.0
                        {
                            if let Some(logo) = &self.home_logo {
                                ui.painter().image(
                                    logo.id(),
                                    egui::Rect::from_center_size(
                                        pill.left_center() + vec2(18.0, 0.0),
                                        vec2(16.0, 16.0),
                                    ),
                                    egui::Rect::from_min_max(
                                        egui::Pos2::ZERO,
                                        egui::pos2(1.0, 1.0),
                                    ),
                                    Color32::WHITE,
                                );
                            }
                            pill.left() + 36.0
                        } else if !is_web_url(&active.url) && available > 210.0 {
                            let center = pill.left_center() + vec2(17.0, -1.0);
                            let stroke = Stroke::new(1.5_f32, ui.visuals().text_color());
                            ui.painter().circle_stroke(center, 5.0, stroke);
                            ui.painter().line_segment(
                                [center + vec2(3.5, 3.5), center + vec2(8.0, 8.0)],
                                stroke,
                            );
                            pill.left() + 34.0
                        } else {
                            pill.left() + 14.0
                        };
                        let left = if is_web_url(&active.url) {
                            let site = egui::Rect::from_center_size(
                                pill.left_center() + vec2(17.0, 0.0),
                                vec2(28.0, 28.0),
                            );
                            self.site_anchor = Some(site);
                            let sec_icon = if active.url.starts_with("https://") {
                                Icon::Lock
                            } else {
                                Icon::Warning
                            };
                            let tip = if active.url.starts_with("https://") {
                                "Connection is secure. Open site settings."
                            } else {
                                "Not secure (HTTP). Open site settings."
                            };
                            let clicked = ui
                                .put(site, icon_button(sec_icon))
                                .on_hover_text(tip)
                                .clicked();
                            if clicked {
                                self.toggle(Panel::Site);
                            }
                            if active.url.starts_with("http://") && available > 260.0 {
                                let warn_rect = ui.painter().text(
                                    egui::pos2(site.right() + 2.0, pill.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    "Not secure",
                                    egui::FontId::proportional(11.5),
                                    Color32::from_rgb(227, 116, 116),
                                );
                                warn_rect.right() + 8.0
                            } else {
                                site.right() + 6.0
                            }
                        } else {
                            left
                        };
                        let input = egui::Rect::from_min_max(
                            egui::pos2(left, pill.top() + 2.0),
                            pill.right_bottom() - vec2(37.0, 2.0),
                        );
                        let edit = ui.put(
                            input,
                            egui::TextEdit::singleline(&mut self.address)
                                .id_salt("omnibox")
                                .frame(egui::Frame::NONE)
                                .font(egui::FontId::proportional(14.0))
                                .desired_width(input.width())
                                .hint_text("Search or type a URL")
                                .align(egui::Align2::LEFT_CENTER)
                                .margin(vec2(0.0, 0.0)),
                        );
                        if edit.has_focus() {
                            ui.painter().rect_stroke(
                                pill,
                                17.0,
                                Stroke::new(
                                    1.5_f32,
                                    if dark {
                                        Color32::from_rgb(168, 199, 250)
                                    } else {
                                        accent
                                    },
                                ),
                                egui::StrokeKind::Inside,
                            );
                        }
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
                            self.suggestion_index = -1;
                            self.panel =
                                (!self.address.trim().is_empty()).then_some(Panel::Suggestions);
                        }
                        if self.panel == Some(Panel::Suggestions) && edit.has_focus() {
                            let down = ctx.input(|i| i.key_pressed(egui::Key::ArrowDown));
                            let up = ctx.input(|i| i.key_pressed(egui::Key::ArrowUp));
                            if down || up {
                                let suggestions_count =
                                    self.collect_suggestions(&view).len().max(1) as isize;
                                if down {
                                    self.suggestion_index =
                                        (self.suggestion_index + 1).min(suggestions_count - 1);
                                } else {
                                    self.suggestion_index = (self.suggestion_index - 1).max(-1);
                                }
                            }
                        }
                        if enter_submitted(&edit) {
                            let items = self.collect_suggestions(&view);
                            if self.suggestion_index >= 0
                                && (self.suggestion_index as usize) < items.len()
                            {
                                let (_, target, tab_id) =
                                    items[self.suggestion_index as usize].clone();
                                if let Some(tid) = tab_id {
                                    actions.push(Action::SwitchTab(tid));
                                } else {
                                    actions.push(Action::Navigate(target));
                                }
                            } else {
                                actions.push(Action::Navigate(self.address.clone()));
                            }
                            self.suggestion_index = -1;
                            self.close_panel();
                            edit.surrender_focus();
                        }
                        if is_web_url(&active.url) {
                            let saved = view.db.is_bookmarked(&active.url);
                            let star_rect = egui::Rect::from_center_size(
                                pill.right_center() - vec2(20.0, 0.0),
                                vec2(28.0, 28.0),
                            );
                            if ui
                                .put(star_rect, icon_button(Icon::Star))
                                .on_hover_text(if saved {
                                    "Edit bookmark"
                                } else {
                                    "Bookmark this page"
                                })
                                .clicked()
                            {
                                self.bookmark(&active.url, &active.title, view.db);
                            }
                            if saved {
                                ui.painter().circle_filled(
                                    star_rect.right_top() + vec2(-6.0, 6.0),
                                    3.2,
                                    accent,
                                );
                            }
                        }
                    }
                    if show_downloads {
                        let resp = ui
                            .add(icon_button(Icon::Download))
                            .on_hover_text(display_shortcut("Downloads · Ctrl+J"));
                        if view.active_downloads > 0 {
                            ui.painter().circle_filled(
                                resp.rect.right_top() + vec2(-5.0, 6.0),
                                4.0,
                                accent,
                            );
                        }
                        if resp.clicked() {
                            self.toggle(Panel::Downloads);
                        }
                    }
                    #[cfg(target_os = "windows")]
                    if !view.private
                        && width > 520.0
                        && ui
                            .add(icon_button(Icon::Extensions))
                            .on_hover_text("Extensions")
                            .clicked()
                    {
                        self.open_extensions(&mut actions);
                    }
                    if view.private && width > 620.0 {
                        let (prect, _) = ui.allocate_exact_size(vec2(68.0, 24.0), Sense::hover());
                        ui.painter()
                            .rect_filled(prect, 12.0, Color32::from_rgb(76, 62, 114));
                        ui.painter().text(
                            prect.center(),
                            egui::Align2::CENTER_CENTER,
                            "Incognito",
                            egui::FontId::proportional(11.5),
                            Color32::WHITE,
                        );
                    }
                    if width > 540.0 {
                        let active_profile = if view.private {
                            None
                        } else {
                            view.db.get_active_profile().ok().flatten()
                        };
                        let (pinitial, pcolor) = if view.private {
                            (String::new(), Color32::from_rgb(98, 73, 148))
                        } else if let Some(prof) = active_profile {
                            let initial = prof
                                .name
                                .chars()
                                .next()
                                .unwrap_or('P')
                                .to_uppercase()
                                .to_string();
                            (initial, parse_hex_color(&prof.color))
                        } else {
                            ("P".into(), Color32::from_rgb(56, 110, 181))
                        };
                        let (prect, presp) =
                            ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                        ui.painter().circle_filled(prect.center(), 11.5, pcolor);
                        if view.private {
                            ui.painter().circle_filled(
                                prect.center() + vec2(0.0, -2.5),
                                3.0,
                                Color32::WHITE,
                            );
                            ui.painter().rect_filled(
                                egui::Rect::from_center_size(
                                    prect.center() + vec2(0.0, 4.0),
                                    vec2(11.0, 4.5),
                                ),
                                2.0,
                                Color32::WHITE,
                            );
                        } else {
                            ui.painter().text(
                                prect.center(),
                                egui::Align2::CENTER_CENTER,
                                pinitial,
                                egui::FontId::proportional(12.5),
                                Color32::WHITE,
                            );
                        }
                        if presp
                            .on_hover_text(if view.private { "Incognito" } else { "Profile" })
                            .clicked()
                        {
                            self.toggle(Panel::Profile);
                        }
                    }
                    if ui
                        .add(icon_button(Icon::Menu))
                        .on_hover_text("Nexora menu")
                        .clicked()
                    {
                        self.toggle(Panel::Menu);
                    }
                    #[cfg(target_os = "windows")]
                    if view.loading {
                        let r = ui.max_rect();
                        ui.painter().line_segment(
                            [
                                egui::pos2(0.0, r.bottom() - 1.0),
                                egui::pos2(ctx.content_rect().width() * 0.65, r.bottom() - 1.0),
                            ],
                            Stroke::new(2.0_f32, accent),
                        );
                    }
                });
            });
        bottom = f32::max(bottom, address_panel.response.rect.bottom());
        if view.db.get_setting("show_bookmarks_bar", "false") == "true" {
            let bar = egui::Panel::top("bookmark_bar")
                .exact_size(30.0)
                .show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        let items = view.db.get_bookmarks_bar().unwrap_or_default();
                        if items.is_empty() {
                            ui.weak("Bookmarks added to Bookmarks Bar appear here.");
                        }
                        let mut overflow = false;
                        for b in items.iter() {
                            if ui.available_width() < 110.0 {
                                overflow = true;
                                break;
                            }
                            let icon = self.bookmark_icon(ctx, &b.url, b.favicon.as_deref());
                            let resp = ui
                                .horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    if let Some(tex) = icon {
                                        ui.add(egui::Image::from_texture((tex, vec2(14.0, 14.0))));
                                    }
                                    ui.button(b.title.chars().take(20).collect::<String>())
                                        .on_hover_text(format!("{}\n{}", b.title, b.url))
                                })
                                .inner;
                            if resp.clicked() {
                                actions.push(Action::Navigate(b.url.clone()));
                            }
                            if resp.secondary_clicked() {
                                self.toggle(Panel::BookmarkBarItem(b.url.clone()));
                            }
                        }
                        if overflow && ui.button("More").clicked() {
                            self.toggle(Panel::BookmarkBarOverflow);
                        }
                    });
                });
            bottom = f32::max(bottom, bar.response.rect.bottom());
        }
        #[cfg(target_os = "windows")]
        if let Some((perm_id, origin, kind)) = view.pending_permission {
            let bounds = ctx.content_rect();
            let bar_width = (bounds.width() - 16.0).clamp(1.0, 620.0);
            let overlay = egui::Area::new(egui::Id::unique("permission_prompt"))
                .order(egui::Order::Foreground)
                .fixed_pos(egui::pos2(bounds.left() + 8.0, bottom + 6.0))
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style())
                        .corner_radius(10.0)
                        .inner_margin(egui::Margin::symmetric(10, 5))
                        .show(ui, |ui| {
                            ui.set_width((bar_width - 20.0).max(1.0));
                            let permission_label =
                                format!("{origin} asks to use {}", kind.label());
                            let mut draw_buttons = |ui: &mut Ui| {
                                if ui.button("Allow").clicked() {
                                    actions.push(Action::AnswerPermission {
                                        id: perm_id.clone(),
                                        allow: true,
                                        remember: true,
                                    });
                                }
                                if ui.button("Allow once").clicked() {
                                    actions.push(Action::AnswerPermission {
                                        id: perm_id.clone(),
                                        allow: true,
                                        remember: false,
                                    });
                                }
                                if ui.button("Block").clicked() {
                                    actions.push(Action::AnswerPermission {
                                        id: perm_id.clone(),
                                        allow: false,
                                        remember: true,
                                    });
                                }
                            };
                            if bar_width < 460.0 {
                                ui.vertical_centered(|ui| {
                                    ui.strong(permission_label);
                                    ui.horizontal_wrapped(|ui| draw_buttons(ui));
                                });
                            } else {
                                ui.horizontal_centered(|ui| {
                                    ui.strong(permission_label);
                                    draw_buttons(ui);
                                });
                            }
                        });
                });
            self.overlays.push(overlay.response.rect);
        }
        if self.find_open {
            let bounds = ctx.content_rect();
            let find_width = (bounds.width() - 12.0).clamp(1.0, 440.0);
            let left = (bounds.right() - find_width - 6.0).max(bounds.left() + 6.0);
            let top = bottom + 6.0 + view.pending_permission_space();
            let overlay = egui::Area::new(egui::Id::unique("find_prompt"))
                .order(egui::Order::Foreground)
                .fixed_pos(egui::pos2(left, top))
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style())
                        .corner_radius(10.0)
                        .inner_margin(egui::Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.set_width((find_width - 18.0).max(1.0));
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Find:");
                                let edit = ui.add(
                                    egui::TextEdit::singleline(&mut self.find_text)
                                        .desired_width(150.0)
                                        .hint_text("Find in page"),
                                );
                                if self.find_focus {
                                    edit.request_focus();
                                    self.find_focus = false;
                                }
                                if edit.changed() {
                                    actions.push(Action::FindInPage(self.find_text.clone()));
                                }
                                if enter_submitted(&edit) {
                                    let forward = !ctx.input(|i| i.modifiers.shift);
                                    actions.push(Action::FindStep(forward));
                                }
                                if ui.button("Previous").clicked() {
                                    actions.push(Action::FindStep(false));
                                }
                                if ui.button("Next").clicked() {
                                    actions.push(Action::FindStep(true));
                                }
                                if ui.button("Close").clicked()
                                    || (edit.has_focus()
                                        && ctx.input(|i| i.key_pressed(egui::Key::Escape)))
                                {
                                    actions.push(Action::FindClose);
                                }
                            });
                        });
                });
            self.overlays.push(overlay.response.rect);
        }
        egui::CentralPanel::default().show(ui, |ui| {
            if active.url == "nexora://home" && view.reader.is_none() && !view.private {
                let custom_path = view.db.get_setting("custom_ntp_image", "");
                if !custom_path.is_empty() && custom_path != self.custom_ntp_loaded {
                    self.custom_ntp_loaded = custom_path.clone();
                    match std::fs::read(&custom_path)
                        .ok()
                        .and_then(|bytes| crate::favicon::decode_ntp_png(&bytes))
                    {
                        Some(image) => {
                            self.landscape = Some(ctx.load_texture(
                                "nexora-custom-ntp",
                                image,
                                egui::TextureOptions::LINEAR,
                            ));
                        }
                        None => {
                            self.landscape = None;
                            self.notice =
                                "Could not load custom new tab PNG (max 3840x2160).".into();
                        }
                    }
                } else if custom_path.is_empty() && !self.custom_ntp_loaded.is_empty() {
                    self.landscape = None;
                    self.custom_ntp_loaded.clear();
                }
            }
            if active.url == "nexora://home"
                && view.reader.is_none()
                && !view.private
                && view.db.get_setting("show_landscape", "true") == "true"
            {
                let texture = self.landscape.get_or_insert_with(|| {
                    ctx.load_texture(
                        "nexora-dusk",
                        crate::landscape::dusk(),
                        egui::TextureOptions::LINEAR,
                    )
                });
                let rect = ui.max_rect().expand(8.0);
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
            if let Some((origin, source)) = view.source {
                egui::ScrollArea::both().show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.add_space(18.0);
                    ui.heading("Rendered page source");
                    ui.weak(origin);
                    ui.separator();
                    ui.add(
                        egui::Label::new(RichText::new(source).monospace()).selectable(true),
                    );
                });
            } else if let Some(article) = view.reader {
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
        if self.panel.is_some() {
            let bounds = ctx.content_rect();
            let panel_width = self.panel_width().min((width - 12.0).max(1.0));
            let site_panel = self.panel == Some(Panel::Site);
            let left = if site_panel {
                self.site_anchor.map_or(bounds.left() + 8.0, |anchor| {
                    anchor.left() - 36.0
                })
            } else if self.panel_aligns_right() {
                bounds.right() - panel_width - 6.0
            } else {
                bounds.left() + (width * 0.12).min(100.0)
            };
            let left = left.min((bounds.right() - panel_width - 6.0).max(bounds.left()));
            let top = (bottom + 6.0 + view.pending_permission_space()).min(bounds.bottom() - 24.0);
            let available_height = (bounds.bottom() - top - 12.0).max(24.0);
            let overlay = egui::Area::new(egui::Id::unique((
                "internal_popup",
                self.panel.as_ref().map(std::mem::discriminant),
            )))
            .default_size(vec2(panel_width, available_height))
            .movable(false)
            .fade_in(false)
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(left, top))
            .show(ctx, |ui| {
                self.draw_popup(ui, &view, &mut actions, panel_width, available_height);
            });
            if overlay.response.clicked_elsewhere() && self.panel == previous_panel {
                self.close_panel();
            }
            self.overlays.push(overlay.response.rect);
        }
        if self.panel != previous_panel {
            ctx.request_repaint();
        }
        (bottom, actions)
        });
        (bottom, actions)
    }

    fn panel_width(&self) -> f32 {
        match self.panel.as_ref() {
            Some(Panel::Suggestions) => 560.0,
            Some(Panel::Menu | Panel::Tools | Panel::Profile | Panel::Downloads) => 340.0,
            Some(Panel::Tab(_) | Panel::BookmarkBarItem(_)) => 300.0,
            _ => 380.0,
        }
    }

    fn panel_aligns_right(&self) -> bool {
        match self.panel.as_ref() {
            Some(
                Panel::Menu | Panel::Tools | Panel::Profile | Panel::Tab(_) | Panel::Downloads,
            ) => true,
            #[cfg(target_os = "windows")]
            Some(Panel::Extensions) => true,
            _ => false,
        }
    }

    fn collect_suggestions(&self, view: &BrowserView<'_>) -> Vec<(String, String, Option<String>)> {
        let raw = self.address.trim();
        let lower = raw.to_lowercase();
        let mut items: Vec<(String, String, Option<String>)> = Vec::new();
        if let Some(q) = lower.strip_prefix("@tabs") {
            let filter = q.trim();
            for tab in view.tabs.records() {
                if filter.is_empty()
                    || tab.title.to_lowercase().contains(filter)
                    || tab.url.to_lowercase().contains(filter)
                {
                    items.push((
                        format!("[Tab] {}", tab.title),
                        tab.url.clone(),
                        Some(tab.id.clone()),
                    ));
                }
            }
            return items;
        }
        if let Some(q) = lower.strip_prefix("@bookmarks") {
            let filter = q.trim();
            for b in view.db.get_bookmarks().unwrap_or_default() {
                if filter.is_empty()
                    || b.title.to_lowercase().contains(filter)
                    || b.url.to_lowercase().contains(filter)
                {
                    items.push((format!("[Bookmark] {}", b.title), b.url, None));
                }
            }
            return items.into_iter().take(8).collect();
        }
        if let Some(q) = lower.strip_prefix("@history") {
            let filter = q.trim();
            for h in view.db.query_history(filter, 8).unwrap_or_default() {
                items.push((format!("[History] {}", h.title), h.url, None));
            }
            return items;
        }
        for tab in view.tabs.records().iter().take(3) {
            if !tab.is_active
                && (tab.title.to_lowercase().contains(&lower)
                    || tab.url.to_lowercase().contains(&lower))
            {
                items.push((
                    format!("[Switch to tab] {}", tab.title),
                    tab.url.clone(),
                    Some(tab.id.clone()),
                ));
            }
        }
        for suggestion in view
            .db
            .get_omnibox_suggestions(raw)
            .unwrap_or_default()
            .into_iter()
            .take(6)
        {
            let prefix = if suggestion.match_type == "bookmark" {
                "[Bookmark]"
            } else {
                "[History]"
            };
            items.push((
                format!("{prefix} {}", suggestion.title),
                suggestion.url,
                None,
            ));
        }
        if self.address == view.online_query {
            for term in view.online_terms {
                items.push((format!("[Search] {term}"), term.clone(), None));
            }
        }
        items
    }

    fn draw_popup(
        &mut self,
        ui: &mut Ui,
        view: &BrowserView<'_>,
        actions: &mut Vec<Action>,
        width: f32,
        height: f32,
    ) {
        ui.set_max_height(height);
        egui::Frame::popup(ui.style())
            .corner_radius(14.0)
            .show(ui, |ui| {
                ui.set_width((width - 16.0).max(1.0));
                ui.spacing_mut().item_spacing.y = 1.0;
                egui::ScrollArea::vertical()
                    .id_salt(self.panel.as_ref().map(std::mem::discriminant))
                    .min_scrolled_height(24.0)
                    .max_height((height - 22.0).max(20.0))
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                    .show(ui, |ui| self.draw_panel(ui, view, actions));
            });
    }

    fn draw_panel(&mut self, ui: &mut Ui, view: &BrowserView<'_>, actions: &mut Vec<Action>) {
        let Some(panel) = self.panel.clone() else {
            return;
        };
        let active = view.tabs.records().iter().find(|t| t.is_active).unwrap();
        if !matches!(panel, Panel::Menu | Panel::Profile) {
            ui.horizontal(|ui| {
                ui.heading(match &panel {
                    Panel::Menu => "Nexora",
                    Panel::Tools => "More tools",
                    Panel::Profile => "Profiles",
                    Panel::Tab(_) => "Tab options",
                    Panel::TabGroup(None, _) => "New tab group",
                    Panel::TabGroup(Some(_), _) => "Edit tab group",
                    Panel::Suggestions => "Suggestions",
                    Panel::Bookmark => "Bookmark",
                    Panel::BookmarkBarItem(_) => "Bookmark options",
                    Panel::BookmarkBarOverflow => "More bookmarks",
                    Panel::Downloads => "Downloads",
                    Panel::ConfirmDownload(_) => "Open downloaded file?",
                    Panel::ClearData => "Delete browsing data",
                    Panel::ProfileName(true) => "New profile",
                    Panel::ProfileName(false) => "Edit profile",
                    Panel::Import => "Import bookmarks",
                    Panel::Setting(_) => "Edit setting",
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
                        "New Incognito window",
                        "Ctrl+Shift+N",
                        Action::NewPrivateWindow,
                    ),
                    (
                        "History",
                        "Ctrl+H",
                        Action::Navigate("nexora://history".into()),
                    ),
                    ("Reopen closed tab", "Ctrl+Shift+T", Action::ReopenClosedTab),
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
                ];
                for (index, (label, shortcut, action)) in items.into_iter().enumerate() {
                    if index == 3 {
                        ui.separator();
                    }
                    if menu_button(ui, label, shortcut, true) {
                        actions.push(action);
                        self.close_panel();
                    }
                }
                #[cfg(target_os = "windows")]
                if !view.private && menu_button(ui, "Password manager", "", true) {
                    actions.push(Action::Navigate("nexora://passwords".into()));
                    self.close_panel();
                }
                #[cfg(target_os = "windows")]
                if !view.private && menu_button(ui, "Extensions", "", true) {
                    self.open_extensions(actions);
                }
                if menu_button(ui, "Delete browsing data", "Ctrl+Shift+Del", true) {
                    self.clear_data();
                }
                ui.separator();
                let zoom_url = &active.url;
                let level = if is_web_url(zoom_url) {
                    site_zoom(view.db, zoom_url)
                } else {
                    view.db
                        .get_setting("default_zoom", "100")
                        .parse()
                        .unwrap_or(100)
                };
                ui.horizontal(|ui| {
                    ui.label("Zoom");
                    if ui.button("−").clicked() && is_web_url(zoom_url) {
                        actions.push(Action::SetZoom(level.saturating_sub(10).max(25)));
                    }
                    ui.label(format!("{level}%"));
                    if ui.button("+").clicked() && is_web_url(zoom_url) {
                        actions.push(Action::SetZoom((level + 10).min(500)));
                    }
                    if ui.button("Full screen").clicked() {
                        actions.push(Action::ToggleFullscreen);
                        self.close_panel();
                    }
                });
                ui.separator();
                if is_web_url(&active.url) {
                    if menu_button(ui, "Find in page", "Ctrl+F", true) {
                        self.close_panel();
                        self.show_find();
                    }
                    if menu_button(ui, "Print", "Ctrl+P", true) {
                        actions.push(Action::Print);
                        self.close_panel();
                    }
                    if menu_button(ui, "More tools", "›", true) {
                        self.panel = Some(Panel::Tools);
                    }
                }
                if menu_button(ui, "Search tabs", "Ctrl+Shift+A", true) {
                    self.show_tabs();
                }
                ui.separator();
                if menu_button(ui, "Settings", "", true) {
                    actions.push(Action::Navigate("nexora://settings".into()));
                    self.close_panel();
                }
                if menu_button(ui, "Help and feedback", "›", true) {
                    actions.push(Action::Navigate("nexora://help".into()));
                    self.close_panel();
                }
                if menu_button(ui, "Keyboard shortcuts", "", true) {
                    actions.push(Action::Navigate("nexora://shortcuts".into()));
                    self.close_panel();
                }
                if menu_button(ui, "About Nexora", "", true) {
                    actions.push(Action::Navigate("nexora://about".into()));
                    self.close_panel();
                }
                ui.separator();
                if menu_button(ui, "Exit", "Ctrl+Shift+W", true) {
                    actions.push(Action::CloseWindow);
                    self.close_panel();
                }
            }
            Panel::Tools => {
                if menu_button(ui, "Back to menu", "", true) {
                    self.panel = Some(Panel::Menu);
                }
                if menu_button(ui, "Save page as HTML", "Ctrl+S", true) {
                    actions.push(Action::SavePage);
                    self.close_panel();
                }
                if menu_button(ui, "Copy URL", "", true) {
                    actions.push(Action::CopyUrl);
                    self.close_panel();
                }
                #[cfg(target_os = "windows")]
                if menu_button(
                    ui,
                    if view.reader.is_some() {
                        "Exit reader mode"
                    } else {
                        "Reader mode"
                    },
                    "Alt+R",
                    true,
                ) {
                    actions.push(Action::ToggleReader);
                    self.close_panel();
                }
                #[cfg(debug_assertions)]
                if menu_button(ui, "Developer tools", "F12", true) {
                    actions.push(Action::DevTools);
                    self.close_panel();
                }
            }
            Panel::Profile => {
                let profiles = if view.private {
                    Vec::new()
                } else {
                    view.db.get_profiles().unwrap_or_default()
                };
                let current = profiles.iter().find(|p| p.is_active);
                let name = current.map(|p| p.name.as_str()).unwrap_or(if view.private {
                    "Incognito window"
                } else {
                    "Local profile"
                });
                let avatar_color = current
                    .map(|p| parse_hex_color(&p.color))
                    .unwrap_or(ui.visuals().selection.bg_fill);
                ui.vertical_centered(|ui| {
                    ui.add_space(8.0);
                    let (rect, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
                    ui.painter()
                        .circle_filled(rect.center(), 24.0, avatar_color);
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        name.chars()
                            .next()
                            .unwrap_or('N')
                            .to_uppercase()
                            .to_string(),
                        egui::FontId::proportional(22.0),
                        Color32::WHITE,
                    );
                    ui.add_space(5.0);
                    ui.add(egui::Label::new(RichText::new(name).size(18.0).strong()).truncate());
                    ui.weak(if view.private {
                        "Private local session"
                    } else {
                        "Local profile · Website accounts are separate"
                    });
                    ui.add_space(8.0);
                });
                if let Some(cur) = current {
                    if menu_button(ui, "Manage Google accounts", "", true) {
                        actions.push(Action::NewTab(
                            "https://accounts.google.com/AccountChooser".into(),
                        ));
                        self.close_panel();
                    }
                    if menu_button(ui, "Edit current profile", "", true) {
                        self.draft_name = cur.name.clone();
                        self.draft_color = cur.color.clone();
                        self.panel = Some(Panel::ProfileName(false));
                    }
                }
                if menu_button(ui, "Settings", "", true) {
                    actions.push(Action::Navigate("nexora://settings".into()));
                    self.close_panel();
                }
                if !view.private {
                    ui.separator();
                    if profiles.len() > 1 {
                        ui.weak("Other profiles (opens in new window)");
                    }
                    for profile in profiles.into_iter().filter(|p| !p.is_active) {
                        ui.horizontal(|ui| {
                            let (crect, _) =
                                ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                            ui.painter().circle_filled(
                                crect.center(),
                                9.0,
                                parse_hex_color(&profile.color),
                            );
                            ui.painter().text(
                                crect.center(),
                                egui::Align2::CENTER_CENTER,
                                profile
                                    .name
                                    .chars()
                                    .next()
                                    .unwrap_or('P')
                                    .to_uppercase()
                                    .to_string(),
                                egui::FontId::proportional(10.5),
                                Color32::WHITE,
                            );
                            if ui.button(&profile.name).clicked() {
                                actions.push(Action::SwitchProfile(profile.id.clone()));
                                self.close_panel();
                            }
                            if ui.small_button("Delete").clicked() {
                                actions.push(Action::DeleteProfile(profile.id));
                            }
                        });
                    }
                    if menu_button(ui, "Add profile", "", true) {
                        self.draft_name.clear();
                        self.draft_color = "#4285f4".into();
                        self.panel = Some(Panel::ProfileName(true));
                    }
                }
                ui.separator();
                if menu_button(
                    ui,
                    if view.private {
                        "New window"
                    } else {
                        "New Incognito window"
                    },
                    "",
                    true,
                ) {
                    actions.push(if view.private {
                        Action::NewWindow
                    } else {
                        Action::NewPrivateWindow
                    });
                    self.close_panel();
                }
            }
            Panel::Site => {
                let Some(origin) = nexora::security::PermissionFirewall::origin(&active.url) else {
                    self.close_panel();
                    return;
                };
                ui.strong(&origin);
                let shield = &view.security.shield;
                let mut enabled = shield.site_enabled(&origin);
                ui.add_enabled_ui(shield.is_enabled(), |ui| {
                    let checkbox = ui.checkbox(&mut enabled, "Block known trackers for this site");
                    if checkbox.changed() {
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
                #[cfg(target_os = "windows")]
                for kind in PermissionKind::ALL {
                    let state = view.security.permissions.state(view.db, &origin, kind);
                    ui.horizontal_wrapped(|ui| {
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
                #[cfg(not(target_os = "windows"))]
                ui.weak("WebKit handles site permissions with its native prompt on this platform.");
            }
            Panel::Tab(id) => {
                let Some(tab) = view.tabs.records().iter().find(|t| t.id == id).cloned() else {
                    self.close_panel();
                    return;
                };
                if menu_button(ui, "New tab to the right", "", true) {
                    actions.push(Action::NewTabAfter {
                        id: id.clone(),
                        url: "nexora://home".into(),
                    });
                    self.close_panel();
                }
                if !tab.pinned {
                    if menu_button(ui, "Add tab to new group", "", true) {
                        self.draft_name.clear();
                        self.draft_color = "#4285f4".into();
                        self.panel = Some(Panel::TabGroup(None, id.clone()));
                    }
                    if !view.tabs.groups().is_empty() {
                        for group in view.tabs.groups() {
                            if tab.group_id.as_deref() != Some(&group.id)
                                && ui
                                    .button(format!(
                                        "Move to group: {}",
                                        if group.title.is_empty() {
                                            "Group"
                                        } else {
                                            &group.title
                                        }
                                    ))
                                    .clicked()
                            {
                                actions.push(Action::SetTabGroup {
                                    tab_id: id.clone(),
                                    group_id: Some(group.id.clone()),
                                });
                                self.close_panel();
                            }
                        }
                    }
                    if tab.group_id.is_some() && menu_button(ui, "Remove from group", "", true) {
                        actions.push(Action::SetTabGroup {
                            tab_id: id.clone(),
                            group_id: None,
                        });
                        self.close_panel();
                    }
                }
                if menu_button(ui, "Reload tab", "", true) {
                    actions.push(Action::ReloadTab(id.clone()));
                    self.close_panel();
                }
                if menu_button(ui, "Duplicate tab", "", true) {
                    actions.push(Action::NewTabAfter {
                        id: id.clone(),
                        url: tab.url.clone(),
                    });
                    self.close_panel();
                }
                if menu_button(
                    ui,
                    if tab.pinned { "Unpin tab" } else { "Pin tab" },
                    "",
                    true,
                ) {
                    actions.push(Action::PinTab {
                        id: id.clone(),
                        pinned: !tab.pinned,
                    });
                    self.close_panel();
                }
                #[cfg(target_os = "windows")]
                {
                    let muted = view.audio.get(&id).is_some_and(|a| a.1);
                    if menu_button(
                        ui,
                        if muted { "Unmute site" } else { "Mute site" },
                        "",
                        true,
                    ) {
                        actions.push(Action::MuteTab {
                            id: id.clone(),
                            muted: !muted,
                        });
                        self.close_panel();
                    }
                }
                ui.separator();
                if menu_button(ui, "Reopen closed tab", "Ctrl+Shift+T", true) {
                    actions.push(Action::ReopenClosedTab);
                    self.close_panel();
                }
                let other_tabs: Vec<_> = view
                    .tabs
                    .records()
                    .iter()
                    .filter(|tab| tab.id != id && !tab.pinned)
                    .map(|tab| tab.id.clone())
                    .collect();
                if menu_button(ui, "Close tab", "Ctrl+W", true) {
                    actions.push(Action::CloseTab(id.clone()));
                    self.close_panel();
                }
                if !other_tabs.is_empty() && menu_button(ui, "Close other tabs", "", true) {
                    actions.extend(other_tabs.into_iter().map(Action::CloseTab));
                    self.close_panel();
                }
                let right_tabs: Vec<_> = view
                    .tabs
                    .records()
                    .iter()
                    .skip_while(|tab| tab.id != id)
                    .skip(1)
                    .filter(|tab| !tab.pinned)
                    .map(|tab| tab.id.clone())
                    .collect();
                if !right_tabs.is_empty() && menu_button(ui, "Close tabs to the right", "", true) {
                    actions.extend(right_tabs.into_iter().map(Action::CloseTab));
                    self.close_panel();
                }
            }
            Panel::TabGroup(group_id, tab_id) => {
                ui.label("Group name");
                ui.text_edit_singleline(&mut self.draft_name);
                ui.label("Color");
                ui.horizontal_wrapped(|ui| {
                    for &(label, hex) in GROUP_COLORS {
                        let color = parse_hex_color(hex);
                        let selected = self.draft_color.eq_ignore_ascii_case(hex);
                        let (crect, cresp) =
                            ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                        ui.painter().circle_filled(crect.center(), 10.0, color);
                        if selected {
                            ui.painter().circle_stroke(
                                crect.center(),
                                12.0,
                                Stroke::new(2.0_f32, ui.visuals().text_color()),
                            );
                        }
                        if cresp.on_hover_text(label).clicked() {
                            self.draft_color = hex.to_owned();
                        }
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button("Save group").clicked() {
                        if let Some(gid) = group_id.clone() {
                            actions.push(Action::UpdateTabGroup {
                                id: gid,
                                title: self.draft_name.clone(),
                                color: self.draft_color.clone(),
                            });
                        } else {
                            actions.push(Action::CreateTabGroup {
                                tab_id,
                                title: self.draft_name.clone(),
                                color: self.draft_color.clone(),
                            });
                        }
                        self.close_panel();
                    }
                    if let Some(gid) = group_id {
                        if ui.button("Ungroup / Delete").clicked() {
                            actions.push(Action::DeleteTabGroup(gid));
                            self.close_panel();
                        }
                    }
                });
            }
            Panel::BookmarkBarItem(url) => {
                if menu_button(ui, "Open in new tab", "", true) {
                    actions.push(Action::NewTab(url.clone()));
                    self.close_panel();
                }
                if menu_button(ui, "Open in Incognito window", "", true) {
                    actions.push(Action::OpenLinkPrivate(url.clone()));
                    self.close_panel();
                }
                if menu_button(ui, "Edit bookmark", "", true) {
                    let title = view
                        .db
                        .get_bookmark(&url)
                        .ok()
                        .flatten()
                        .map_or_else(|| url.clone(), |b| b.title);
                    self.bookmark(&url, &title, view.db);
                }
                if menu_button(ui, "Remove bookmark", "", true) {
                    actions.push(Action::RemoveBookmark(url));
                    self.close_panel();
                }
                ui.separator();
                if menu_button(ui, "Hide bookmarks bar", "Ctrl+Shift+B", true) {
                    actions.push(Action::SetSetting(
                        "show_bookmarks_bar".into(),
                        "false".into(),
                    ));
                    self.close_panel();
                }
            }
            Panel::BookmarkBarOverflow => {
                for b in view.db.get_bookmarks_bar().unwrap_or_default() {
                    if ui.button(format!("{}  ·  {}", b.title, b.url)).clicked() {
                        actions.push(Action::Navigate(b.url));
                        self.close_panel();
                    }
                }
            }
            Panel::Downloads => {
                let records = view.db.get_downloads().unwrap_or_default();
                if records.is_empty() {
                    ui.label("No downloads yet. Files you download appear here.");
                } else {
                    for record in records.into_iter().take(6) {
                        ui.group(|ui| {
                            ui.strong(&record.filename);
                            let size_label = if record.bytes_total > 0 {
                                format!(
                                    "{} / {} ({})",
                                    format_bytes(record.bytes_received),
                                    format_bytes(record.bytes_total),
                                    record.status
                                )
                            } else if record.file_size > 0 {
                                format!("{} ({})", format_bytes(record.file_size), record.status)
                            } else {
                                record.status.clone()
                            };
                            ui.weak(size_label);
                            if record.status == "downloading" && record.bytes_total > 0 {
                                let progress = (record.bytes_received as f32
                                    / record.bytes_total as f32)
                                    .clamp(0.0, 1.0);
                                ui.add(egui::ProgressBar::new(progress));
                            }
                            ui.horizontal(|ui| {
                                if record.status == "completed" && ui.small_button("Open").clicked()
                                {
                                    actions.push(Action::OpenDownload(record.target_path.clone()));
                                }
                                if ui.small_button("Show in folder").clicked() {
                                    actions.push(Action::ShowDownloadInFolder(record.target_path));
                                }
                            });
                        });
                    }
                }
                ui.separator();
                if ui.button("Full download history").clicked() {
                    actions.push(Action::Navigate("nexora://downloads".into()));
                    self.close_panel();
                }
            }
            Panel::ConfirmDownload(path) => {
                let filename = std::path::Path::new(&path)
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("This file");
                ui.strong("This file can run code on your device.");
                ui.label(format!("Only open it if you trust its source.\n{filename}"));
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        self.close_panel();
                    }
                    if ui.button("Open anyway").clicked() {
                        actions.push(Action::ConfirmOpenDownload(path.clone()));
                        self.close_panel();
                    }
                });
            }
            Panel::Suggestions => {
                let items = self.collect_suggestions(view);
                for (idx, (label, target, tab_id)) in items.iter().enumerate() {
                    let selected = self.suggestion_index == idx as isize;
                    if ui.selectable_label(selected, label).clicked() {
                        if let Some(tid) = tab_id {
                            actions.push(Action::SwitchTab(tid.clone()));
                        } else {
                            actions.push(Action::Navigate(target.clone()));
                        }
                        self.suggestion_index = -1;
                        self.close_panel();
                    }
                }
                if ui
                    .button(format!("Search or open: {}", self.address))
                    .clicked()
                {
                    actions.push(Action::Navigate(self.address.clone()));
                    self.suggestion_index = -1;
                    self.close_panel();
                }
                ui.weak("Tip: type @tabs, @bookmarks, or @history to filter.");
            }
            Panel::Bookmark => {
                if self.bookmark_new {
                    ui.label("Website address");
                    ui.text_edit_singleline(&mut self.draft_url);
                }
                ui.label("Name");
                ui.text_edit_singleline(&mut self.draft_name);
                ui.label("Folder");
                let mut folders = vec![
                    nexora::vault::BOOKMARKS_BAR_FOLDER.to_owned(),
                    "Other Bookmarks".to_owned(),
                    "New tab".to_owned(),
                ];
                for existing in view.db.bookmark_folders().unwrap_or_default() {
                    if !folders.iter().any(|f| f.eq_ignore_ascii_case(&existing)) {
                        folders.push(existing);
                    }
                }
                egui::ComboBox::from_id_salt("bm_folder_pick")
                    .selected_text(&self.draft_folder)
                    .show_ui(ui, |ui| {
                        for folder in &folders {
                            ui.selectable_value(&mut self.draft_folder, folder.clone(), folder);
                        }
                    });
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
                ui.label("Theme color");
                ui.horizontal_wrapped(|ui| {
                    for &(label, hex) in PROFILE_COLORS {
                        let color = parse_hex_color(hex);
                        let selected = self.draft_color.eq_ignore_ascii_case(hex);
                        let (crect, cresp) =
                            ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                        ui.painter().circle_filled(crect.center(), 10.0, color);
                        if selected {
                            ui.painter().circle_stroke(
                                crect.center(),
                                12.0,
                                Stroke::new(2.0_f32, ui.visuals().text_color()),
                            );
                        }
                        if cresp.on_hover_text(label).clicked() {
                            self.draft_color = hex.to_owned();
                        }
                    }
                });
                if ui
                    .add_enabled(
                        !self.draft_name.trim().is_empty(),
                        egui::Button::new("Save profile"),
                    )
                    .clicked()
                {
                    let name = self.draft_name.trim().to_owned();
                    let color = self.draft_color.clone();
                    actions.push(if create {
                        Action::AddProfile { name, color }
                    } else {
                        Action::UpdateProfile { name, color }
                    });
                    self.close_panel();
                }
            }
            Panel::Import => {
                ui.label("Import Nexora JSON or Chrome/Firefox HTML bookmark file");
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.draft_path);
                    if ui.button("Browse...").clicked() {
                        actions.push(Action::PickBookmarkImport);
                        self.close_panel();
                    }
                });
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
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.extension_path)
                        .on_hover_text("Absolute folder path containing manifest.json");
                    if ui
                        .add_enabled(!view.extension_busy, egui::Button::new("Browse..."))
                        .clicked()
                    {
                        actions.push(Action::PickExtensionFolder);
                    }
                });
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
            self.selected_history.clear();
            self.bookmark_folder_filter.clear();
            self.draft_folder_rename.clear();
            self.limit = 50;
        }
        egui::ScrollArea::vertical()
            .id_salt(("page_scroll", page, view.tabs.active_id()))
            .show(ui, |ui| {
                let mut contents = |ui: &mut Ui| {
                    ui.add_space(if page == "nexora://home" { 0.0 } else { 18.0 });
                    if !self.notice.is_empty() {
                        ui.horizontal(|ui| {
                            ui.label(&self.notice);
                            if ui.button("Dismiss").clicked() {
                                self.notice.clear();
                            }
                        });
                    }
                    match page {
                        "nexora://home" if view.private => {
                            let width = (ui.available_width() - 16.0).clamp(120.0, 560.0);
                            let height = ui.ctx().content_rect().height();
                            ui.vertical_centered(|ui| {
                                ui.add_space(((height - 260.0) * 0.36).clamp(12.0, 120.0));
                                ui.heading(
                                    RichText::new("You are in Incognito")
                                        .size(30.0)
                                        .strong()
                                        .color(ui.visuals().text_color()),
                                );
                                ui.add_space(10.0);
                                ui.label(
                                    "Pages you view in Incognito windows do not stay in local history, cookies, site data, or saved form entries once all Incognito windows close.",
                                );
                                ui.add_space(4.0);
                                ui.weak(
                                    "Downloads and bookmarks you explicitly save remain stored locally.",
                                );
                                ui.add_space(18.0);
                                let (bar, _) =
                                    ui.allocate_exact_size(vec2(width, 42.0), Sense::hover());
                                ui.painter()
                                    .rect_filled(bar, 21.0, ui.visuals().extreme_bg_color);
                                let ink = ui.visuals().text_color();
                                let mut search_ui =
                                    ui.new_child(egui::UiBuilder::new().max_rect(bar));
                                let response = search_ui.put(
                                    egui::Rect::from_min_max(
                                        bar.min + vec2(40.0, 4.0),
                                        bar.max - vec2(16.0, 4.0),
                                    ),
                                    egui::TextEdit::singleline(&mut self.page_query)
                                        .frame(egui::Frame::NONE)
                                        .align(egui::Align2::LEFT_CENTER)
                                        .text_color(ink)
                                        .margin(vec2(0.0, 0.0))
                                        .desired_width(width - 56.0)
                                        .hint_text("Search privately or enter a URL"),
                                );
                                let icon = egui::Rect::from_center_size(
                                    bar.left_center() + vec2(21.0, 0.0),
                                    vec2(30.0, 32.0),
                                );
                                let search = ui.interact(
                                    icon,
                                    ui.scope_id().with("private-home-search"),
                                    Sense::click(),
                                );
                                let center = icon.center() + vec2(-1.0, -1.0);
                                let stroke = Stroke::new(1.8_f32, ink);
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
                            });
                        }
                        "nexora://source" => {
                            ui.heading("Rendered page source");
                            ui.label("Source data is available only while the source tab remains open.");
                        }
                        "nexora://home" => {
                            let width = (ui.available_width() - 16.0).clamp(120.0, 560.0);
                            let height = ui.ctx().content_rect().height();
                            let compact = height < 300.0;
                            ui.vertical_centered(|ui| {
                                ui.add_space(
                                    ((height - if compact { 165.0 } else { 290.0 }) * 0.36)
                                        .clamp(0.0, 130.0),
                                );
                                if !compact {
                                    if let Some(logo) = &self.home_logo {
                                        ui.add(
                                            egui::Image::from_texture((
                                                logo.id(),
                                                vec2(64.0, 64.0),
                                            ))
                                            .corner_radius(32.0),
                                        );
                                    }
                                }
                                ui.heading(
                                    RichText::new("Nexora")
                                        .size(if compact { 22.0 } else { 36.0 })
                                        .strong()
                                        .color(if self.landscape.is_some() {
                                            Color32::WHITE
                                        } else {
                                            ui.visuals().text_color()
                                        }),
                                );
                                ui.add_space(if compact { 3.0 } else { 16.0 });

                                let (bar, _) =
                                    ui.allocate_exact_size(vec2(width, 42.0), Sense::hover());
                                ui.painter()
                                    .rect_filled(bar, 21.0, ui.visuals().extreme_bg_color);
                                let ink = if ui.visuals().dark_mode { Color32::WHITE } else { Color32::from_rgb(32, 33, 36) };
                                let mut search_ui =
                                    ui.new_child(egui::UiBuilder::new().max_rect(bar));
                                let response = search_ui.put(
                                    egui::Rect::from_min_max(
                                        bar.min + vec2(40.0, 4.0),
                                        bar.max - vec2(16.0, 4.0),
                                    ),
                                    egui::TextEdit::singleline(&mut self.page_query)
                                        .frame(egui::Frame::NONE)
                                        .align(egui::Align2::LEFT_CENTER)
                                        .text_color(ink)
                                        .margin(vec2(0.0, 0.0))
                                        .desired_width(width - 56.0)
                                        .hint_text(RichText::new("Search the web").color(ink)),
                                );
                                let icon = egui::Rect::from_center_size(
                                    bar.left_center() + vec2(21.0, 0.0),
                                    vec2(30.0, 32.0),
                                );
                                let search =
                                    ui.interact(icon, ui.scope_id().with("home-search"), Sense::click());
                                let center = icon.center() + vec2(-1.0, -1.0);
                                let stroke = Stroke::new(1.8_f32, ink);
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
                                ui.add_space(if compact { 5.0 } else { 18.0 });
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
                                                        egui::Button::new(title).corner_radius(16.0),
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
                                                egui::Button::new(
                                                    RichText::new("Add shortcut")
                                                        .color(Color32::WHITE),
                                                )
                                                        .fill(Color32::from_black_alpha(112))
                                                        .corner_radius(16.0),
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
                                if !compact {
                                    ui.add_space(20.0);
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new("Customize appearance")
                                                    .color(Color32::WHITE),
                                            )
                                                .fill(Color32::from_black_alpha(112))
                                                .corner_radius(14.0),
                                        )
                                        .clicked()
                                    {
                                        self.settings_section = "appearance".into();
                                        actions.push(Action::Navigate("nexora://settings".into()));
                                    }
                                }
                            });
                        }
                        "nexora://history" => {
                            ui.heading(RichText::new("History").size(24.0));
                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                if ui.add(
                                    egui::TextEdit::singleline(&mut self.page_query)
                                        .hint_text("Search history")
                                        .desired_width(ui.available_width().min(420.0)),
                                ).changed() {
                                    self.selected_history.clear();
                                    self.limit = 50;
                                }
                                if ui.button("Delete browsing data").clicked() {
                                    self.clear_data();
                                }
                                if !self.selected_history.is_empty() {
                                    let count = self.selected_history.len();
                                    if ui
                                        .button(format!("Delete selected ({count})"))
                                        .clicked()
                                    {
                                        let ids: Vec<i64> =
                                            self.selected_history.drain().collect();
                                        actions.push(Action::DeleteHistoryBatch(ids));
                                    }
                                    if ui.button("Clear selection").clicked() {
                                        self.selected_history.clear();
                                    }
                                }
                            });
                            let records = view
                                .db
                                .visits(&self.page_query, self.limit)
                                .unwrap_or_default();
                            if records.is_empty() {
                                ui.add_space(12.0);
                                if self.page_query.trim().is_empty() {
                                    ui.label("No browsing history yet. Pages you visit appear here.");
                                } else {
                                    ui.label("No history entries match your search.");
                                }
                            }
                            let mut day = String::new();
                            for record in &records {
                                let (date, time) =
                                    chrono::DateTime::from_timestamp_millis(record.visit_time)
                                        .map(|utc| utc.with_timezone(&chrono::Local))
                                        .map(|d| {
                                            (
                                                d.format("%Y-%m-%d").to_string(),
                                                d.format("%H:%M").to_string(),
                                            )
                                        })
                                        .unwrap_or_default();
                                if date != day {
                                    ui.separator();
                                    ui.add_space(8.0);
                                    ui.strong(&date);
                                    ui.add_space(6.0);
                                    day = date;
                                }
                                ui.horizontal(|ui| {
                                    let mut checked = self.selected_history.contains(&record.id);
                                    if ui.checkbox(&mut checked, "").changed() {
                                        if checked {
                                            self.selected_history.insert(record.id);
                                        } else {
                                            self.selected_history.remove(&record.id);
                                        }
                                    }
                                    ui.weak(&time);
                                    let host = url::Url::parse(&record.url).ok()
                                        .and_then(|url| url.host_str().map(str::to_owned))
                                        .unwrap_or_default();
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.push_id(record.id, |ui| ui.menu_button("•••", |ui| {
                                            for (label, action) in [
                                                ("Open in new tab", Action::NewTab(record.url.clone())),
                                                ("Open in Incognito", Action::OpenLinkPrivate(record.url.clone())),
                                                ("Delete visit", Action::DeleteHistory(record.id)),
                                            ] {
                                                if ui.button(label).clicked() {
                                                    if matches!(action, Action::DeleteHistory(_)) {
                                                        self.selected_history.remove(&record.id);
                                                    }
                                                    actions.push(action);
                                                    ui.close();
                                                }
                                            }
                                        }));
                                        ui.vertical(|ui| {
                                            ui.set_width(ui.available_width());
                                            let title = if record.title.trim().is_empty() { &record.url } else { &record.title };
                                            if ui.add(egui::Label::new(title).truncate().sense(Sense::click()))
                                                .on_hover_text(&record.url).clicked() {
                                                actions.push(Action::Navigate(record.url.clone()));
                                            }
                                            ui.add(egui::Label::new(RichText::new(host).weak().small()).truncate());
                                        });
                                    });
                                });
                            }
                            if records.len() == self.limit && ui.button("Load more").clicked() {
                                self.limit = self.limit.saturating_add(50);
                            }
                        }
                        "nexora://bookmarks" => {
                            ui.heading(RichText::new("Bookmarks").size(24.0));
                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.page_query)
                                        .hint_text("Search bookmarks")
                                        .desired_width(ui.available_width().min(360.0)),
                                );
                                if !view.private {
                                    if ui.button("Add bookmark").clicked() {
                                        self.bookmark_new = true;
                                        self.draft_url.clear();
                                        self.draft_name.clear();
                                        self.draft_folder = if self.bookmark_folder_filter.is_empty()
                                        {
                                            nexora::vault::BOOKMARKS_BAR_FOLDER.into()
                                        } else {
                                            self.bookmark_folder_filter.clone()
                                        };
                                        self.panel = Some(Panel::Bookmark);
                                    }
                                    if ui.button("Import (JSON/HTML)").clicked() {
                                        actions.push(Action::PickBookmarkImport);
                                    }
                                    if ui.button("Import by path").clicked() {
                                        self.draft_path.clear();
                                        self.panel = Some(Panel::Import);
                                    }
                                    if ui.button("Export JSON").clicked() {
                                        actions.push(Action::ExportBookmarks);
                                    }
                                    if ui.button("Export HTML").clicked() {
                                        actions.push(Action::ExportBookmarksHtml);
                                    }
                                }
                            });
                            let folders = view.db.bookmark_folders().unwrap_or_default();
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                if ui
                                    .selectable_label(
                                        self.bookmark_folder_filter.is_empty(),
                                        "All folders",
                                    )
                                    .clicked()
                                {
                                    self.bookmark_folder_filter.clear();
                                    self.draft_folder_rename.clear();
                                }
                                for f in &folders {
                                    let active_filter = self
                                        .bookmark_folder_filter
                                        .eq_ignore_ascii_case(f);
                                    if ui.selectable_label(active_filter, f).clicked() {
                                        self.bookmark_folder_filter.clone_from(f);
                                        self.draft_folder_rename.clone_from(f);
                                    }
                                }
                            });
                            if !view.private
                                && !self.bookmark_folder_filter.is_empty()
                                && !self
                                    .bookmark_folder_filter
                                    .eq_ignore_ascii_case(nexora::vault::BOOKMARKS_BAR_FOLDER)
                                && !self
                                    .bookmark_folder_filter
                                    .eq_ignore_ascii_case("Other Bookmarks")
                                && !self.bookmark_folder_filter.eq_ignore_ascii_case("New tab")
                            {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label("Rename folder:");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.draft_folder_rename)
                                            .desired_width(180.0),
                                    );
                                    if ui
                                        .add_enabled(
                                            !self.draft_folder_rename.trim().is_empty()
                                                && self.draft_folder_rename.trim()
                                                    != self.bookmark_folder_filter,
                                            egui::Button::new("Rename"),
                                        )
                                        .clicked()
                                    {
                                        let new_name =
                                            self.draft_folder_rename.trim().to_owned();
                                        actions.push(Action::RenameBookmarkFolder {
                                            old_name: self.bookmark_folder_filter.clone(),
                                            new_name: new_name.clone(),
                                        });
                                        self.bookmark_folder_filter = new_name;
                                    }
                                    if ui
                                        .button("Delete folder")
                                        .on_hover_text(
                                            "Moves bookmarks in this folder to Other Bookmarks",
                                        )
                                        .clicked()
                                    {
                                        actions.push(Action::DeleteBookmarkFolder(
                                            self.bookmark_folder_filter.clone(),
                                        ));
                                        self.bookmark_folder_filter.clear();
                                        self.draft_folder_rename.clear();
                                    }
                                });
                            }
                            let query = self.page_query.to_lowercase();
                            let mut bookmarks = view.db.get_bookmarks().unwrap_or_default();
                            bookmarks
                                .sort_by(|a, b| (&a.folder, &a.title).cmp(&(&b.folder, &b.title)));
                            let filtered: Vec<_> = bookmarks
                                .iter()
                                .filter(|b| {
                                    (self.bookmark_folder_filter.is_empty()
                                        || b.folder
                                            .eq_ignore_ascii_case(&self.bookmark_folder_filter))
                                        && format!("{} {} {}", b.title, b.url, b.folder)
                                            .to_lowercase()
                                            .contains(&query)
                                })
                                .collect();
                            if filtered.is_empty() {
                                ui.add_space(12.0);
                                if bookmarks.is_empty() {
                                    ui.label("No bookmarks yet. Click the star in the address bar or Add bookmark above.");
                                } else {
                                    ui.label("No bookmarks match this folder or search filter.");
                                }
                            }
                            let mut folder = String::new();
                            for b in filtered {
                                if folder != b.folder {
                                    ui.separator();
                                    ui.strong(&b.folder);
                                    folder.clone_from(&b.folder);
                                }
                                let icon_id =
                                    self.bookmark_icon(ui.ctx(), &b.url, b.favicon.as_deref());
                                ui.horizontal(|ui| {
                                    if let Some(tex) = icon_id {
                                        ui.add(egui::Image::from_texture((tex, vec2(16.0, 16.0))));
                                    }
                                    if ui.button(&b.title).on_hover_text(&b.url).clicked() {
                                        actions.push(Action::Navigate(b.url.clone()));
                                    }
                                    let short_url: String = b.url.chars().take(48).collect();
                                    ui.weak(short_url);
                                    if ui.small_button("New tab").clicked() {
                                        actions.push(Action::NewTab(b.url.clone()));
                                    }
                                    if ui.small_button("Edit").clicked() {
                                        self.bookmark(&b.url, &b.title, view.db);
                                    }
                                    if ui.small_button("Remove").clicked() {
                                        actions.push(Action::RemoveBookmark(b.url.clone()));
                                    }
                                });
                            }
                        }
                        "nexora://downloads" => {
                            ui.heading(RichText::new("Downloads").size(24.0));
                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.page_query)
                                        .hint_text("Search downloads")
                                        .desired_width(ui.available_width().min(360.0)),
                                );
                                if ui.button("Clear completed").clicked() {
                                    actions.push(Action::ClearCompletedDownloads);
                                }
                            });
                            let query = self.page_query.to_lowercase();
                            let all_records = view.db.get_downloads().unwrap_or_default();
                            let records: Vec<_> = all_records
                                .into_iter()
                                .filter(|r| {
                                    format!("{} {} {} {}", r.filename, r.url, r.target_path, r.status)
                                        .to_lowercase()
                                        .contains(&query)
                                })
                                .collect();
                            if records.is_empty() {
                                ui.add_space(12.0);
                                if query.trim().is_empty() {
                                    ui.label("No downloads yet. Files you download appear here.");
                                } else {
                                    ui.label("No downloads match your search.");
                                }
                            }
                            for record in records {
                                ui.group(|ui| {
                                    ui.strong(&record.filename);
                                    let size_text = if record.bytes_total > 0 {
                                        format!(
                                            "{} / {}",
                                            format_bytes(record.bytes_received),
                                            format_bytes(record.bytes_total)
                                        )
                                    } else if record.file_size > 0 {
                                        format_bytes(record.file_size)
                                    } else {
                                        "Size unknown".to_owned()
                                    };
                                    ui.weak(format!("{} | {}", record.status, size_text));
                                    if record.status == "downloading" && record.bytes_total > 0 {
                                        let progress = (record.bytes_received as f32
                                            / record.bytes_total as f32)
                                            .clamp(0.0, 1.0);
                                        ui.add(egui::ProgressBar::new(progress));
                                    }
                                    if !record.error_message.is_empty() {
                                        ui.label(&record.error_message);
                                    }
                                    ui.horizontal(|ui| {
                                        if ui
                                            .add_enabled(
                                                record.status == "completed",
                                                egui::Button::new("Open"),
                                            )
                                            .clicked()
                                        {
                                            actions.push(Action::OpenDownload(
                                                record.target_path.clone(),
                                            ));
                                        }
                                        if ui.button("Show in folder").clicked() {
                                            actions.push(Action::ShowDownloadInFolder(
                                                record.target_path.clone(),
                                            ));
                                        }
                                        if ui.button("Remove").clicked() {
                                            actions.push(Action::DeleteDownload(record.id));
                                        }
                                    });
                                });
                            }
                        }
                        "nexora://settings" => self.settings_page(ui, view, actions),
                        #[cfg(target_os = "windows")]
                        "nexora://passwords" if !view.private => {
                            ui.heading(RichText::new("Password manager").size(24.0));
                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.page_query)
                                        .hint_text("Search saved sites or usernames")
                                        .desired_width(ui.available_width().min(360.0)),
                                );
                                if ui.button("Add password").clicked() {
                                    self.draft_url.clear();
                                    self.draft_name.clear();
                                    self.draft_id = None;
                                    self.panel = Some(Panel::Credential);
                                }
                            });
                            let query = self.page_query.to_lowercase();
                            match nexora::vault::windows_key::open_vault(view.db)
                                .and_then(|key| nexora::vault::credentials::list(view.db, &key))
                            {
                                Ok(entries) if entries.is_empty() => {
                                    ui.add_space(12.0);
                                    ui.label("No saved passwords yet. Click Add password or save when signing in.");
                                }
                                Ok(entries) => {
                                    let matching: Vec<_> = entries
                                        .into_iter()
                                        .filter(|e| {
                                            format!("{} {}", e.origin, e.username)
                                                .to_lowercase()
                                                .contains(&query)
                                        })
                                        .collect();
                                    if matching.is_empty() {
                                        ui.add_space(12.0);
                                        ui.label("No saved passwords match your search.");
                                    }
                                    for entry in matching {
                                        ui.group(|ui| {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.strong(&entry.origin);
                                                ui.label(&entry.username);
                                                if ui.small_button("Copy password").clicked() {
                                                    actions.push(Action::CopyCredentialPassword(
                                                        entry.id.clone(),
                                                    ));
                                                }
                                                if ui.small_button("Edit").clicked() {
                                                    self.draft_id = Some(entry.id.clone());
                                                    self.draft_url = entry.origin.clone();
                                                    self.draft_name = entry.username.clone();
                                                    self.panel = Some(Panel::Credential);
                                                }
                                                if ui.small_button("Delete").clicked() {
                                                    actions.push(Action::DeleteCredential(
                                                        entry.id.clone(),
                                                    ));
                                                }
                                            });
                                        });
                                    }
                                }
                                Err(_) => {
                                    ui.label("Unable to open the local password vault.");
                                }
                            }
                        }
                        #[cfg(target_os = "windows")]
                        "nexora://extensions" if !view.private => {
                            ui.heading(RichText::new("Extensions").size(24.0));
                            ui.add_space(8.0);
                            if !view.extension_status.is_empty() {
                                ui.label(view.extension_status);
                            }
                            if view.extensions.is_empty() {
                                ui.label("No unpacked extensions installed yet.");
                            }
                            for extension in view.extensions {
                                ui.group(|ui| {
                                    ui.push_id(&extension.id, |ui| {
                                        let mut enabled = extension.enabled;
                                        if ui
                                            .add_enabled(
                                                !view.extension_busy,
                                                egui::Checkbox::new(&mut enabled, &extension.name),
                                            )
                                            .changed()
                                        {
                                            actions.push(Action::ChangeExtension(
                                                extension.id.clone(),
                                                Some(enabled),
                                            ));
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
                                                    actions.push(Action::ChangeExtension(
                                                        extension.id.clone(),
                                                        None,
                                                    ));
                                                    self.remove_extension = None;
                                                }
                                                if ui.button("Cancel").clicked() {
                                                    self.remove_extension = None;
                                                }
                                            });
                                        } else if ui
                                            .add_enabled(
                                                !view.extension_busy,
                                                egui::Button::new("Remove"),
                                            )
                                            .clicked()
                                        {
                                            self.remove_extension = Some(extension.id.clone());
                                        }
                                    });
                                });
                            }
                            ui.separator();
                            ui.strong("Install an unpacked extension");
                            ui.label("Extensions can read and change website data. Install only folders you trust.");
                            ui.horizontal_wrapped(|ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.extension_path)
                                        .desired_width(340.0)
                                        .hint_text("Folder path containing manifest.json"),
                                );
                                if ui
                                    .add_enabled(
                                        !view.extension_busy,
                                        egui::Button::new("Browse..."),
                                    )
                                    .clicked()
                                {
                                    actions.push(Action::PickExtensionFolder);
                                }
                            });
                            ui.checkbox(
                                &mut self.trust_extension,
                                "I trust this extension and its permissions",
                            );
                            ui.horizontal(|ui| {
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
                            });
                        }
                        "nexora://shortcuts" => {
                            ui.heading(RichText::new("Keyboard shortcuts").size(24.0));
                            ui.add_space(8.0);
                            egui::Grid::new("shortcuts_grid")
                                .striped(true)
                                .spacing(vec2(24.0, 6.0))
                                .show(ui, |ui| {
                                    ui.strong("Shortcut");
                                    ui.strong("Action");
                                    ui.end_row();
                                    for binding in nexora::shortcuts::BINDINGS {
                                        let mut parts = Vec::new();
                                        if binding.ctrl {
                                            parts.push(if cfg!(target_os = "macos") {
                                                "⌘".to_owned()
                                            } else {
                                                "Ctrl".to_owned()
                                            });
                                        }
                                        if binding.shift {
                                            parts.push(if cfg!(target_os = "macos") {
                                                "⇧".to_owned()
                                            } else {
                                                "Shift".to_owned()
                                            });
                                        }
                                        if binding.alt {
                                            parts.push(if cfg!(target_os = "macos") {
                                                "⌥".to_owned()
                                            } else {
                                                "Alt".to_owned()
                                            });
                                        }
                                        parts.push(format_key(binding.key));
                                        ui.label(parts.join(if cfg!(target_os = "macos") {
                                            ""
                                        } else {
                                            "+"
                                        }));
                                        ui.label(format_shortcut_action(binding.action));
                                        ui.end_row();
                                    }
                                });
                        }
                        "nexora://help" => {
                            ui.heading(RichText::new("Help and feedback").size(24.0));
                            ui.add_space(8.0);
                            ui.label("Find help for Nexora, review shortcuts, or report a problem in the project repository.");
                            ui.horizontal_wrapped(|ui| {
                                if ui.button("Keyboard shortcuts").clicked() {
                                    actions.push(Action::Navigate("nexora://shortcuts".into()));
                                }
                                if ui.button("Privacy settings").clicked() {
                                    actions.push(Action::Navigate("nexora://settings".into()));
                                }
                                if ui.button("Nexora documentation").clicked() {
                                    actions.push(Action::OpenLink("https://github.com/Dardcor/Nexora".into()));
                                }
                                if ui.button("Report an issue").clicked() {
                                    actions.push(Action::OpenLink("https://github.com/Dardcor/Nexora/issues".into()));
                                }
                            });
                        }
                        "nexora://about" => {
                            ui.heading(RichText::new("About Nexora").size(24.0));
                            ui.add_space(10.0);
                            ui.label(format!("Version: {}", env!("CARGO_PKG_VERSION")));
                            ui.label("Storage mode: 100% local SQLite on this device");
                            ui.label(format!("Database path: {}", view.db.db_path.display()));
                            if let Some(parent) = view.db.db_path.parent() {
                                ui.label(format!("Profile data folder: {}", parent.display()));
                            }
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                if ui.button("Keyboard shortcuts").clicked() {
                                    actions.push(Action::Navigate("nexora://shortcuts".into()));
                                }
                                if ui.button("Settings").clicked() {
                                    actions.push(Action::Navigate("nexora://settings".into()));
                                }
                            });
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
        ui.heading(RichText::new("Settings").size(24.0));
        ui.add_space(10.0);
        if view.private && self.settings_section == "startup" {
            self.settings_section = "appearance".into();
        }
        #[cfg(not(target_os = "windows"))]
        if self.settings_section == "system" {
            self.settings_section = "appearance".into();
        }
        #[cfg(target_os = "windows")]
        let sections: &[(&str, &str)] = if view.private {
            &[
                ("appearance", "Appearance"),
                ("search", "Search engine"),
                ("downloads", "Downloads"),
                ("privacy", "Privacy & security"),
                ("system", "System"),
                ("about", "About Nexora"),
            ]
        } else {
            &[
                ("appearance", "Appearance"),
                ("search", "Search engine"),
                ("startup", "On startup"),
                ("downloads", "Downloads"),
                ("privacy", "Privacy & security"),
                ("system", "System"),
                ("about", "About Nexora"),
            ]
        };
        #[cfg(not(target_os = "windows"))]
        let sections: &[(&str, &str)] = if view.private {
            &[
                ("appearance", "Appearance"),
                ("search", "Search engine"),
                ("downloads", "Downloads"),
                ("privacy", "Privacy & security"),
                ("about", "About Nexora"),
            ]
        } else {
            &[
                ("appearance", "Appearance"),
                ("search", "Search engine"),
                ("startup", "On startup"),
                ("downloads", "Downloads"),
                ("privacy", "Privacy & security"),
                ("about", "About Nexora"),
            ]
        };
        let compact = ui.available_width() < 620.0;
        let layout = if compact {
            egui::Layout::top_down(egui::Align::Min)
        } else {
            egui::Layout::left_to_right(egui::Align::Min)
        };
        ui.with_layout(layout, |ui| {
            if compact {
                egui::ComboBox::from_id_salt("settings_navigation")
                    .width(ui.available_width())
                    .selected_text(sections.iter().find(|(id, _)| *id == self.settings_section).map_or("Settings", |s| s.1))
                    .show_ui(ui, |ui| {
                        for &(id, label) in sections {
                            ui.selectable_value(&mut self.settings_section, id.to_owned(), label);
                        }
                    });
            } else {
                ui.vertical(|ui| {
                    ui.set_min_width(170.0);
                    ui.set_max_width(180.0);
                    for &(id, label) in sections {
                        let selected = self.settings_section == id;
                        if ui
                            .add_sized(
                                vec2(168.0, 30.0),
                                egui::Button::selectable(selected, label),
                            )
                            .clicked()
                        {
                            self.settings_section = id.to_owned();
                        }
                    }
                });
            }
            ui.separator();
            ui.vertical(|ui| {
                ui.set_width(ui.available_width().max(1.0));
                ui.spacing_mut().item_spacing.y = 8.0;
                match self.settings_section.as_str() {
                    "search" => {
                        ui.strong("Search engine");
                        ui.add_space(6.0);
                        let value = view.db.get_setting("search_engine", "google");
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Default search engine");
                            egui::ComboBox::from_id_salt("search_engine")
                                .selected_text(&value)
                                .show_ui(ui, |ui| {
                                    for option in ["google", "duckduckgo", "brave", "bing"] {
                                        if ui.selectable_label(value == option, option).clicked()
                                            && value != option
                                        {
                                            actions.push(Action::SetSetting(
                                                "search_engine".into(),
                                                option.into(),
                                            ));
                                        }
                                    }
                                });
                        });
                        if !view.private {
                            ui.add_space(6.0);
                            let mut online =
                                view.db.get_setting("online_suggestions", "false") == "true";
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
                    }
                    "startup" if !view.private => {
                        ui.strong("On startup");
                        ui.add_space(6.0);
                        let value = view.db.get_setting("startup", "restore");
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Startup behavior");
                            egui::ComboBox::from_id_salt("startup")
                                .selected_text(&value)
                                .show_ui(ui, |ui| {
                                    for option in ["restore", "home", "pages"] {
                                        if ui.selectable_label(value == option, option).clicked()
                                            && value != option
                                        {
                                            actions.push(Action::SetSetting(
                                                "startup".into(),
                                                option.into(),
                                            ));
                                        }
                                    }
                                });
                        });
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Home page:");
                            ui.label(view.db.get_setting("home_page", "nexora://home"));
                            if ui.button("Edit").clicked() {
                                self.draft_name =
                                    view.db.get_setting("home_page", "nexora://home");
                                self.panel = Some(Panel::Setting("home_page".into()));
                            }
                        });
                        ui.separator();
                        ui.strong("Startup pages");
                        let raw_pages =
                            view.db.get_setting("startup_pages", "[\"nexora://home\"]");
                        let mut pages: Vec<String> =
                            serde_json::from_str(&raw_pages).unwrap_or_default();
                        let mut remove_idx = None;
                        for (idx, page_url) in pages.iter().enumerate() {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(page_url);
                                if ui.small_button("Remove").clicked() {
                                    remove_idx = Some(idx);
                                }
                            });
                        }
                        if let Some(idx) = remove_idx {
                            pages.remove(idx);
                            if pages.is_empty() {
                                pages.push("nexora://home".to_owned());
                            }
                            if let Ok(json) = serde_json::to_string(&pages) {
                                actions.push(Action::SetSetting("startup_pages".into(), json));
                            }
                        }
                        ui.horizontal_wrapped(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.draft_startup_url)
                                    .hint_text("https://example.com or nexora://home")
                                    .desired_width(ui.available_width().min(280.0)),
                            );
                            let candidate = self.draft_startup_url.trim();
                            let valid = is_web_url(candidate) || internal_page(candidate);
                            if ui
                                .add_enabled(valid, egui::Button::new("Add page"))
                                .clicked()
                            {
                                pages.push(candidate.to_owned());
                                if let Ok(json) = serde_json::to_string(&pages) {
                                    actions.push(Action::SetSetting("startup_pages".into(), json));
                                }
                                self.draft_startup_url.clear();
                            }
                        });
                    }
                    "downloads" => {
                        ui.strong("Downloads");
                        ui.add_space(6.0);
                        let current = view.db.get_setting("download_directory", "");
                        ui.label(if current.is_empty() {
                            "Location: System default Downloads folder".to_owned()
                        } else {
                            format!("Location: {current}")
                        });
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Browse...").clicked() {
                                actions.push(Action::PickDownloadFolder);
                            }
                            if !current.is_empty() && ui.button("Reset to default").clicked() {
                                actions.push(Action::SetSetting(
                                    "download_directory".into(),
                                    String::new(),
                                ));
                            }
                        });
                    }
                    "privacy" => {
                        ui.strong("Nexora Shield dashboard");
                        ui.add_space(6.0);
                        let total_blocked = view.db.get_shield_total_blocked();
                        let top_domains =
                            view.db.get_shield_top_domains(10).unwrap_or_default();
                        ui.label(format!("Total requests blocked (local): {total_blocked}"));
                        if top_domains.is_empty() {
                            ui.weak("No blocked tracker requests recorded yet.");
                        } else {
                            ui.group(|ui| {
                                ui.strong("Top blocked domains");
                                for (domain, count) in top_domains {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(domain);
                                        ui.weak(count.to_string());
                                    });
                                }
                            });
                        }
                        ui.separator();
                        for (key, label, default) in [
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
                        #[cfg(target_os = "windows")]
                        if !view.private {
                            let mut reputation =
                                view.db.get_setting("online_reputation", "false") == "true";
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
                            ui.weak(
                                "SmartScreen may send site and download information to Microsoft.",
                            );
                        }
                        ui.separator();
                        ui.strong("Custom block rules");
                        ui.weak("Supports plain domains (example.com) or EasyList rules (||example.com^).");
                        ui.horizontal_wrapped(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.draft_rule)
                                    .hint_text("||ads.example.com^")
                                    .desired_width(240.0),
                            );
                            if ui
                                .add_enabled(
                                    !self.draft_rule.trim().is_empty(),
                                    egui::Button::new("Add rule"),
                                )
                                .clicked()
                            {
                                actions.push(Action::AddBlockRule(
                                    self.draft_rule.trim().to_owned(),
                                ));
                                self.draft_rule.clear();
                            }
                            if ui.button("Import filter list...").clicked() {
                                actions.push(Action::PickFilterList);
                            }
                        });
                        let rules = view.db.get_custom_block_rules().unwrap_or_default();
                        if rules.is_empty() {
                            ui.weak("No custom block rules added yet.");
                        } else {
                            for rule in rules {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(&rule);
                                    if ui.small_button("Remove").clicked() {
                                        actions.push(Action::RemoveBlockRule(rule));
                                    }
                                });
                            }
                        }
                        ui.separator();
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Delete browsing data").clicked() {
                                self.clear_data();
                            }
                            #[cfg(target_os = "windows")]
                            if !view.private && ui.button("Manage passwords").clicked() {
                                actions.push(Action::Navigate("nexora://passwords".into()));
                            }
                        });
                        #[cfg(target_os = "windows")]
                        {
                            ui.separator();
                            let firewall = nexora::security::PermissionFirewall::new();
                            ui.strong("Site permissions");
                            for kind in PermissionKind::ALL {
                                let state = firewall.default_state(view.db, kind);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(kind.label());
                                    for (option, label) in [
                                        (PermissionState::Prompt, "Ask"),
                                        (PermissionState::Deny, "Block"),
                                    ] {
                                        if ui.selectable_label(state == option, label).clicked()
                                            && state != option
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
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(format!(
                                        "{} | {} | {:?}",
                                        exception.origin,
                                        exception.kind.label(),
                                        exception.state
                                    ));
                                    if ui.small_button("Reset").clicked() {
                                        actions.push(Action::ResetPermission {
                                            origin: exception.origin.clone(),
                                            kind: exception.kind,
                                        });
                                    }
                                });
                            }
                        }
                    }
                    "system" => {
                        #[cfg(target_os = "windows")]
                        {
                        ui.strong("System");
                        ui.add_space(6.0);
                        let mut memory_saver =
                            view.db.get_setting("memory_saver", "true") == "true";
                        if ui
                            .checkbox(
                                &mut memory_saver,
                                "Memory Saver (unload inactive background tabs)",
                            )
                            .changed()
                        {
                            actions.push(Action::SetSetting(
                                "memory_saver".into(),
                                memory_saver.to_string(),
                            ));
                        }
                        }
                    }
                    "about" => {
                        ui.strong("About Nexora");
                        ui.add_space(6.0);
                        ui.label(format!("Version: {}", env!("CARGO_PKG_VERSION")));
                        ui.label("Storage: Local SQLite only (no cloud sync)");
                        ui.label(format!("Database: {}", view.db.db_path.display()));
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Open shortcuts").clicked() {
                                actions.push(Action::Navigate("nexora://shortcuts".into()));
                            }
                            if ui.button("Open about page").clicked() {
                                actions.push(Action::Navigate("nexora://about".into()));
                            }
                        });
                    }
                    _ => {
                        ui.strong("Appearance");
                        ui.add_space(6.0);
                        for (key, label, default, options) in [
                            (
                                "theme",
                                "Theme",
                                "system",
                                &["system", "light", "dark"][..],
                            ),
                            (
                                "accent",
                                "Accent color",
                                "blue",
                                &[
                                    "blue", "teal", "green", "olive", "amber", "orange", "red",
                                    "rose", "purple", "indigo",
                                ][..],
                            ),
                            (
                                "default_zoom",
                                "Default page zoom (%)",
                                "100",
                                &[
                                    "50", "67", "75", "80", "90", "100", "110", "125", "150",
                                    "175", "200",
                                ][..],
                            ),
                        ] {
                            let value = view.db.get_setting(key, default);
                            ui.horizontal_wrapped(|ui| {
                                ui.label(label);
                                egui::ComboBox::from_id_salt(key)
                                    .selected_text(setting_display_value(key, &value))
                                    .show_ui(ui, |ui| {
                                        for option in options {
                                            if ui
                                                .selectable_label(
                                                    value == *option,
                                                    setting_display_value(key, option),
                                                )
                                                .clicked()
                                                && value != *option
                                            {
                                                actions.push(Action::SetSetting(
                                                    key.into(),
                                                    (*option).into(),
                                                ));
                                            }
                                        }
                                    });
                            });
                        }
                        ui.add_space(6.0);
                        for (key, label, default) in [
                            ("show_home_button", "Show home button", false),
                            ("show_bookmarks_bar", "Show bookmarks bar", false),
                            ("show_landscape", "Show landscape on new tabs", true),
                        ] {
                            let mut value = view
                                .db
                                .get_setting(key, if default { "true" } else { "false" })
                                == "true";
                            if ui.checkbox(&mut value, label).changed() {
                                actions.push(Action::SetSetting(key.into(), value.to_string()));
                            }
                        }
                        ui.add_space(8.0);
                        let ntp_image = view.db.get_setting("custom_ntp_image", "");
                        ui.horizontal_wrapped(|ui| {
                            ui.label("New tab background PNG:");
                            if ui.button("Choose PNG...").clicked() {
                                actions.push(Action::PickNtpImage);
                            }
                            if !ntp_image.is_empty() && ui.button("Reset image").clicked() {
                                actions.push(Action::SetSetting(
                                    "custom_ntp_image".into(),
                                    String::new(),
                                ));
                            }
                        });
                        if !ntp_image.is_empty() {
                            ui.weak(ntp_image);
                        }
                    }
                }
            });
        });
    }
}

fn enter_submitted(response: &egui::Response) -> bool {
    (response.has_focus() || response.lost_focus())
        && response
            .ctx
            .input(|input| input.key_pressed(egui::Key::Enter))
}

fn menu_button(ui: &mut Ui, label: &str, shortcut: &str, enabled: bool) -> bool {
    if !enabled {
        return false;
    }
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let p = ui.painter();
    if response.hovered() || response.has_focus() {
        p.rect_filled(rect, 7.0, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let color = ui.visuals().text_color();
    let shortcut = display_shortcut(shortcut);
    let center = rect.left_center() + vec2(17.0, 0.0);
    let stroke = Stroke::new(1.45_f32, color);
    let line = |x: f32, y: f32, a: f32, b: f32| {
        p.line_segment([center + vec2(x, y), center + vec2(a, b)], stroke);
    };
    let circle = |x: f32, y: f32, r: f32| {
        p.circle_stroke(center + vec2(x, y), r, stroke);
    };
    let box_at = |w: f32, h: f32| {
        p.rect_stroke(
            egui::Rect::from_center_size(center, vec2(w, h)),
            2.0,
            stroke,
            egui::StrokeKind::Inside,
        );
    };
    match label {
        "New tab" | "Add profile" | "New tab to the right" | "Add tab to new group" => {
            line(-5., 0., 5., 0.);
            line(0., -5., 0., 5.);
            if label == "Add profile" {
                circle(0., 0., 8.);
            }
        }
        "New window" | "Close window" | "Exit" | "Open in new tab" | "Duplicate tab" => {
            box_at(15., 12.);
            if label == "New window" || label == "Open in new tab" || label == "Duplicate tab" {
                line(-7., -2., 7., -2.);
            } else {
                line(-3., -3., 3., 3.);
                line(3., -3., -3., 3.);
            }
        }
        "New private window" | "New Incognito window" | "Open in Incognito window" => {
            circle(-4., 3., 3.);
            circle(4., 3., 3.);
            line(-1., 3., 1., 3.);
            line(-8., -2., 8., -2.);
            line(-4., -2., -3., -6.);
            line(-3., -6., 3., -6.);
            line(3., -6., 4., -2.);
        }
        "History" | "Reopen closed tab" => {
            circle(0., 0., 7.);
            line(0., -4., 0., 0.);
            line(0., 0., 4., 2.);
        }
        "Downloads" | "Save page as HTML" => {
            line(0., -7., 0., 3.);
            line(-4., -1., 0., 3.);
            line(4., -1., 0., 3.);
            line(-6., 7., 6., 7.);
        }
        "Bookmarks" | "Hide bookmarks bar" => {
            for n in 0..10 {
                let v = |i: i32| {
                    let a = i as f32 * std::f32::consts::PI / 5.;
                    vec2(a.sin(), -a.cos()) * if i % 2 == 0 { 8. } else { 4. }
                };
                p.line_segment([center + v(n), center + v(n + 1)], stroke);
            }
        }
        "Settings" => {
            circle(0., 0., 6.);
            circle(0., 0., 2.);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                line(a.cos() * 6., a.sin() * 6., a.cos() * 8., a.sin() * 8.);
            }
        }
        "Search tabs" | "Find in page" => {
            circle(-2., -2., 5.);
            line(2., 2., 7., 7.);
        }
        "Clear browsing data"
        | "Delete browsing data"
        | "Remove bookmark"
        | "Remove from group" => {
            box_at(10., 13.);
            line(-7., -6., 7., -6.);
            line(-2., -8., 2., -8.);
            line(0., -3., 0., 3.);
        }
        "Close tab" | "Close other tabs" | "Close tabs to the right" => {
            line(-4., -4., 4., 4.);
            line(4., -4., -4., 4.);
        }
        "Reload tab" => {
            circle(0., 0., 6.);
            line(3., -6., 6., -2.);
            line(2., -2., 6., -2.);
        }
        "Copy URL" => {
            box_at(10., 12.);
            line(-3., -2., 3., -2.);
            line(-3., 2., 3., 2.);
        }
        "Pin tab" | "Unpin tab" => {
            line(0., 0., 0., 7.);
            box_at(8., 5.);
        }
        "Mute site" | "Unmute site" => {
            line(-5., -3., -1., -3.);
            line(-1., -3., 3., -6.);
            line(3., -6., 3., 6.);
            line(3., 6., -1., 3.);
            line(-1., 3., -5., 3.);
            if label == "Mute site" {
                line(-6., -6., 6., 6.);
            }
        }
        "Keyboard shortcuts" => {
            box_at(15., 10.);
            line(-4., -1., 4., -1.);
            line(-5., 2., 5., 2.);
        }
        "About Nexora" => {
            circle(0., 0., 7.);
            line(0., -1., 0., 4.);
            p.circle_filled(center + vec2(0., -4.), 1.0, color);
        }
        "Password manager" => {
            circle(-4., 0., 4.);
            line(0., 0., 8., 0.);
            line(6., 0., 6., 3.);
        }
        "Full screen" => {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    line(x * 7., y * 3., x * 7., y * 6.);
                    line(x * 7., y * 6., x * 4., y * 6.);
                }
            }
        }
        "Developer tools" => {
            for x in [-1., 1.] {
                line(x * 3., -5., x * 8., 0.);
                line(x * 8., 0., x * 3., 5.);
            }
        }
        "Print" => {
            box_at(15., 8.);
            line(-5., -7., 5., -7.);
            line(-5., 7., 5., 7.);
        }
        "Extensions" => {
            box_at(12., 12.);
            circle(0., -6., 2.);
            circle(6., 0., 2.);
        }
        "Reader mode" | "Exit reader mode" => {
            box_at(16., 12.);
            line(0., -6., 0., 6.);
        }
        "Edit current profile" | "Edit bookmark" => {
            line(-6., 5., 5., -6.);
            line(-4., 7., 7., -4.);
            line(5., -6., 7., -4.);
            line(-6., 5., -4., 7.);
        }
        _ => {
            circle(0., -4., 3.);
            line(-6., 6., -4., 2.);
            line(-4., 2., 4., 2.);
            line(4., 2., 6., 6.);
        }
    }
    let right = p.text(
        rect.right_center() - vec2(10., 0.),
        egui::Align2::RIGHT_CENTER,
        &shortcut,
        egui::FontId::proportional(12.),
        color.gamma_multiply(0.78),
    );
    let text = rect.left_center() + vec2(36., 0.);
    let mut clip = rect.intersect(p.clip_rect());
    clip.max.x = clip.max.x.min(right.left() - 6.);
    p.with_clip_rect(clip).text(
        text,
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(13.),
        color,
    );
    response.clicked()
}

fn display_shortcut(value: &str) -> String {
    if cfg!(target_os = "macos") {
        value
            .replace("Ctrl", "⌘")
            .replace("Shift", "⇧")
            .replace("Alt", "⌥")
            .replace('+', "")
    } else {
        value.to_owned()
    }
}
fn site_zoom(db: &NexoraDatabase, url: &str) -> u32 {
    crate::desktop::site_zoom(db, url)
}

fn parse_hex_color(hex: &str) -> Color32 {
    let digits = hex.trim().trim_start_matches('#');
    if digits.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&digits[0..2], 16),
            u8::from_str_radix(&digits[2..4], 16),
            u8::from_str_radix(&digits[4..6], 16),
        ) {
            return Color32::from_rgb(r, g, b);
        }
    }
    Color32::from_rgb(66, 133, 244)
}

fn format_bytes(bytes: i64) -> String {
    if bytes < 0 {
        return "0 B".to_owned();
    }
    let val = bytes as f64;
    if val >= 1_073_741_824.0 {
        format!("{:.2} GB", val / 1_073_741_824.0)
    } else if val >= 1_048_576.0 {
        format!("{:.1} MB", val / 1_048_576.0)
    } else if val >= 1024.0 {
        format!("{:.1} KB", val / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

fn format_key(code: u32) -> String {
    match code {
        0x09 => "Tab".to_owned(),
        0x21 => "PageUp".to_owned(),
        0x22 => "PageDown".to_owned(),
        0x24 => "Home".to_owned(),
        0x25 => "Left".to_owned(),
        0x27 => "Right".to_owned(),
        0x2E => "Delete".to_owned(),
        0x72 => "F3".to_owned(),
        0x73 => "F4".to_owned(),
        0x74 => "F5".to_owned(),
        0x7A => "F11".to_owned(),
        0x7B => "F12".to_owned(),
        0xBB => "+".to_owned(),
        0xBD => "-".to_owned(),
        b if (0x30..=0x5A).contains(&b) => (b as u8 as char).to_string(),
        other => format!("0x{other:X}"),
    }
}

fn format_shortcut_action(action: &str) -> &'static str {
    match action {
        "new_tab" => "Open a new tab",
        "reopen_closed_tab" => "Reopen last closed tab",
        "new_window" => "Open a new window",
        "new_incognito" => "Open a new Incognito window",
        "close_tab" => "Close current tab",
        "close_window" => "Close current window",
        "next_tab" => "Switch to next tab",
        "previous_tab" => "Switch to previous tab",
        "1" => "Switch to tab 1",
        "2" => "Switch to tab 2",
        "3" => "Switch to tab 3",
        "4" => "Switch to tab 4",
        "5" => "Switch to tab 5",
        "6" => "Switch to tab 6",
        "7" => "Switch to tab 7",
        "8" => "Switch to tab 8",
        "9" => "Switch to last tab",
        "focus_omnibox" => "Focus address bar",
        "go_back" => "Go back",
        "go_forward" => "Go forward",
        "home" => "Open home page",
        "reload" => "Reload page",
        "hard_reload" => "Hard reload page",
        "history" => "Open history",
        "downloads" => "Open downloads",
        "bookmarks" => "Open bookmarks manager",
        "bookmarks_bar" => "Toggle bookmarks bar",
        "bookmark_current" => "Bookmark current page",
        "find" => "Find in page",
        "find_next" => "Find next match",
        "find_previous" => "Find previous match",
        "print" => "Print page",
        "save_page" => "Save page as HTML",
        "view_source" => "View rendered page source",
        "devtools" => "Toggle developer tools",
        "clear_browsing_data" => "Delete browsing data",
        "fullscreen" => "Toggle full screen",
        "zoom_in" => "Zoom in",
        "zoom_out" => "Zoom out",
        "zoom_reset" => "Reset zoom",
        "more_menu" => "Open menu",
        "reader_mode" => "Toggle reader mode",
        "search_tabs" => "Search open tabs",
        "profile" => "Open profile menu",
        _ => "Browser action",
    }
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

fn setting_display_value(key: &str, value: &str) -> String {
    match (key, value) {
        ("theme", "system") => "Follow system theme".into(),
        ("theme", "light") => "Light".into(),
        ("theme", "dark") => "Dark".into(),
        ("accent", "blue") => "Blue".into(),
        ("accent", "teal") => "Teal".into(),
        ("accent", "green") => "Green".into(),
        ("accent", "olive") => "Olive".into(),
        ("accent", "amber") => "Amber".into(),
        ("accent", "orange") => "Orange".into(),
        ("accent", "red") => "Red".into(),
        ("accent", "rose") => "Rose".into(),
        ("accent", "purple") => "Purple".into(),
        ("accent", "indigo") => "Indigo".into(),
        ("default_zoom", _) => format!("{value}%"),
        _ => value.to_owned(),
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
            ui.painter().rect_filled(rect, 14.0, visuals.bg_fill);
        }
        let stroke = Stroke::new(1.5_f32, visuals.fg_stroke.color);
        let center = rect.center();
        let point = |x: f32, y: f32| center + vec2(x, y);
        let line = |a: (f32, f32), b: (f32, f32)| {
            ui.painter()
                .line_segment([point(a.0, a.1), point(b.0, b.1)], stroke);
        };
        match self.0 {
            Icon::Download => {
                line((0.0, -6.5), (0.0, 2.5));
                line((-4.0, -1.5), (0.0, 2.5));
                line((4.0, -1.5), (0.0, 2.5));
                line((-6.0, 6.0), (6.0, 6.0));
            }
            Icon::Lock => {
                ui.painter().rect_stroke(
                    egui::Rect::from_center_size(point(0.0, 2.5), vec2(10.0, 7.5)),
                    1.5,
                    stroke,
                    egui::StrokeKind::Inside,
                );
                let shackle: Vec<_> = (0..=16)
                    .map(|i| {
                        let angle = std::f32::consts::PI + i as f32 * std::f32::consts::PI / 16.0;
                        point(3.0 * angle.cos(), -1.5 + 3.0 * angle.sin())
                    })
                    .collect();
                ui.painter().add(egui::Shape::line(shackle, stroke));
            }
            Icon::Warning => {
                let tri = vec![
                    point(0.0, -6.5),
                    point(6.5, 5.5),
                    point(-6.5, 5.5),
                    point(0.0, -6.5),
                ];
                ui.painter().add(egui::Shape::line(tri, stroke));
                line((0.0, -2.0), (0.0, 1.8));
                ui.painter()
                    .circle_filled(point(0.0, 3.8), 1.0, stroke.color);
            }
            Icon::Back | Icon::Forward => {
                let direction = if matches!(self.0, Icon::Back) {
                    -1.0
                } else {
                    1.0
                };
                line((-5.8 * direction, 0.0), (5.8 * direction, 0.0));
                line((5.8 * direction, 0.0), (0.3 * direction, -5.5));
                line((5.8 * direction, 0.0), (0.3 * direction, 5.5));
            }
            #[cfg(target_os = "windows")]
            Icon::Stop => {
                line((-5.0, -5.0), (5.0, 5.0));
                line((-5.0, 5.0), (5.0, -5.0));
            }
            Icon::Reload => {
                let points: Vec<_> = (0..=32)
                    .map(|i| {
                        let angle = 0.2 + i as f32 * 5.31 / 32.0;
                        point(5.4 * angle.cos(), 5.4 * angle.sin())
                    })
                    .collect();
                ui.painter().add(egui::Shape::line(points, stroke));
                ui.painter().add(egui::Shape::convex_polygon(
                    vec![point(6.0, -6.0), point(6.0, -1.0), point(1.0, -1.0)],
                    stroke.color,
                    Stroke::NONE,
                ));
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
            #[cfg(target_os = "windows")]
            Icon::TabSearch => {
                if !response.hovered() {
                    ui.painter()
                        .rect_filled(rect, 10.0, ui.visuals().window_fill);
                }
                line((-5.0, -2.0), (0.0, 3.0));
                line((0.0, 3.0), (5.0, -2.0));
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
            Icon::Download => "Downloads",
            Icon::Lock => "Site information (Secure)",
            Icon::Warning => "Site information (Not secure)",
            Icon::Back => "Back",
            Icon::Forward => "Forward",
            Icon::Reload => "Reload",
            #[cfg(target_os = "windows")]
            Icon::Stop => "Stop loading",
            Icon::Home => "Home",
            Icon::Star => "Bookmark",
            Icon::Menu => "Menu",
            Icon::Plus => "New tab",
            #[cfg(target_os = "windows")]
            Icon::TabSearch => "Search tabs",
            #[cfg(target_os = "windows")]
            Icon::Extensions => "Extensions",
        };
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
        response
    }
}

#[cfg(target_os = "windows")]
fn window_control(ui: &mut Ui, kind: u8) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(46.0, 38.0), Sense::click());
    if response.hovered() {
        let fill = if kind == 2 {
            Color32::from_rgb(196, 43, 28)
        } else {
            ui.visuals().widgets.hovered.bg_fill
        };
        ui.painter().rect_filled(rect, 0.0, fill);
    }
    let center = rect.center();
    let stroke = Stroke::new(1.2_f32, ui.visuals().text_color());
    match kind {
        0 => ui
            .painter()
            .line_segment([center - vec2(4.5, 0.0), center + vec2(4.5, 0.0)], stroke),
        1 => ui.painter().rect_stroke(
            egui::Rect::from_center_size(center, vec2(10.0, 10.0)),
            0.0,
            stroke,
            egui::StrokeKind::Inside,
        ),
        _ => {
            ui.painter()
                .line_segment([center - vec2(4.0, 4.0), center + vec2(4.0, 4.0)], stroke);
            ui.painter()
                .line_segment([center + vec2(-4.0, 4.0), center + vec2(4.0, -4.0)], stroke)
        }
    };
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_fits_responsive_windows() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        let mut tabs = TabManager::new("prof-default");
        let id = tabs.active_id().to_owned();
        tabs.update(&id, |tab| tab.url = "https://example.org/".into());
        let context = Context::default();
        let mut ui = NativeUi::default();
        let panels = vec![Panel::Menu, Panel::Site];
        for count in [1, 10, 26, 50, 100] {
            while tabs.records().len() < count {
                tabs.create(
                    "https://example.org/",
                    "検索 نتائج · A long title for a narrow tab",
                    None,
                );
            }
            for panel in &panels {
                ui.panel = Some(panel.clone());
                for (width, height) in [
                    (360., 480.),
                    (500., 600.),
                    (800., 600.),
                    (1280., 720.),
                    (1920., 1080.),
                    (2560., 1440.),
                ] {
                    for scale in [1., 1.25, 1.5, 2.] {
                        let screen =
                            egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(width, height));
                        context.set_pixels_per_point(scale);
                        let view = BrowserView {
                            tabs: &tabs,
                            db: &db,
                            security: &nexora::security::NexoraSecurityManager::new(),
                            private: count == 50,
                            can_back: false,
                            can_forward: false,
                            #[cfg(target_os = "windows")]
                            loading: false,
                            system_dark: count != 10,
                            audio: &Default::default(),
                            reader: None,
                            source: None,
                            online_terms: &[],
                            online_query: "",
                            active_downloads: 0,
                            #[cfg(target_os = "windows")]
                            pending_permission: None,
                            #[cfg(target_os = "windows")]
                            extensions: &[],
                            #[cfg(target_os = "windows")]
                            extension_status: "",
                            #[cfg(target_os = "windows")]
                            extension_busy: false,
                        };
                        for _ in 0..3 {
                            let input = egui::RawInput {
                                screen_rect: Some(screen),
                                ..Default::default()
                            };
                            context
                                .run_pass(input, |ctx| {
                                    ui.draw(ctx, view);
                                })
                                .drop_without_applying_deltas();
                        }
                        let panel_rect = *ui.overlays.last().unwrap();
                        assert!(
                            screen.expand(1.).contains_rect(panel_rect),
                            "{screen:?} {panel_rect:?} {scale}"
                        );
                        if *panel == Panel::Site {
                            let anchor = ui.site_anchor.unwrap();
                            assert!(panel_rect.left() <= anchor.left());
                            assert!(panel_rect.left() >= screen.left() - 1.0);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn enter_submits_a_single_line_edit_after_focus_is_released() {
        let ctx = Context::default();
        let mut value = String::from("example");
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.text_edit_singleline(&mut value).request_focus();
            });
        });
        output.drop_without_applying_deltas();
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
        let output = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                submitted = enter_submitted(&ui.text_edit_singleline(&mut value));
            });
        });
        output.drop_without_applying_deltas();
        assert!(submitted);
    }

    #[test]
    fn settings_values_use_readable_labels() {
        assert_eq!(
            setting_display_value("theme", "system"),
            "Follow system theme"
        );
        assert_eq!(setting_display_value("theme", "dark"), "Dark");
        assert_eq!(setting_display_value("accent", "blue"), "Blue");
        assert_eq!(setting_display_value("default_zoom", "125"), "125%");
    }
}
