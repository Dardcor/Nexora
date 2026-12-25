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
    #[cfg(target_os = "windows")]
    Stop,
    Home,
    Profile(bool),
    #[cfg(target_os = "windows")]
    Site,
    Star,
    Menu,
    Plus,
    #[cfg(target_os = "windows")]
    TabSearch,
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
    #[cfg(target_os = "windows")]
    pub loading: bool,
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
            Color32::from_rgb(29, 30, 34)
        } else {
            Color32::from_rgb(229, 235, 246)
        };
        visuals.window_fill = if dark {
            Color32::from_rgb(54, 56, 64)
        } else {
            Color32::from_rgb(248, 250, 255)
        };
        visuals.extreme_bg_color = if dark {
            Color32::from_rgb(34, 35, 40)
        } else {
            Color32::from_rgb(255, 255, 255)
        };
        visuals.hyperlink_color = accent;
        visuals.window_rounding = 10.0.into();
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
            self.close_panel();
        }
        let width = ctx.screen_rect().width();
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
        let tabs_panel = egui::TopBottomPanel::top("tabs")
            .frame(
                egui::Frame::none()
                    .fill(strip)
                    .inner_margin(egui::Margin::symmetric(6.0, 0.0)),
            )
            .exact_height(38.0)
            .show(ctx, |ui| {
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
                        180.0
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
                        let key = egui::Id::new("previous_tab_space");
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
                            for (index, tab) in view.tabs.records().iter().enumerate() {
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
                                        egui::Rounding {
                                            nw: 10.0,
                                            ne: 10.0,
                                            sw: 0.0,
                                            se: 0.0,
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
                                    let label =
                                        if view.audio.get(&tab.id).is_some_and(|audio| audio.0) {
                                            format!("♪ {title}")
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
                                            egui::WidgetType::Button,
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
                        .on_hover_text("New tab · Ctrl+T")
                        .clicked()
                    {
                        actions.push(Action::NewTab("nexora://home".into()));
                        self.close_panel();
                    }
                    #[cfg(target_os = "windows")]
                    {
                        let drag_width = (ui.available_width() - 141.0).max(0.0);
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
        let address_panel = egui::TopBottomPanel::top("address")
            .frame(
                egui::Frame::none()
                    .fill(toolbar)
                    .inner_margin(egui::Margin::symmetric(6.0, 0.0)),
            )
            .exact_height(46.0)
            .show(ctx, |ui| {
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
                            "Reload · Ctrl+R"
                        } else {
                            "Stop loading"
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
                    let ext = cfg!(target_os = "windows") && !view.private && width > 480.0;
                    let trailing =
                        36.0 * (1 + usize::from(width > 540.0) + usize::from(ext)) as f32;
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
                        #[cfg(target_os = "windows")]
                        let left = if is_web_url(&active.url) {
                            let site = egui::Rect::from_center_size(
                                pill.left_center() + vec2(17.0, 0.0),
                                vec2(28.0, 28.0),
                            );
                            if ui
                                .put(site, icon_button(Icon::Site))
                                .on_hover_text("Site settings")
                                .clicked()
                            {
                                self.toggle(Panel::Site);
                            }
                            site.right() + 6.0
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
                                .frame(false)
                                .font(egui::FontId::proportional(14.0))
                                .desired_width(input.width())
                                .hint_text("Search or type a URL")
                                .margin(vec2(0.0, 5.0)),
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
                            self.panel =
                                (!self.address.trim().is_empty()).then_some(Panel::Suggestions);
                        }
                        if enter_submitted(&edit) {
                            actions.push(Action::Navigate(self.address.clone()));
                            self.close_panel();
                            edit.surrender_focus();
                        }
                        if is_web_url(&active.url)
                            && ui
                                .put(
                                    egui::Rect::from_center_size(
                                        pill.right_center() - vec2(20.0, 0.0),
                                        vec2(28.0, 28.0),
                                    ),
                                    icon_button(Icon::Star),
                                )
                                .on_hover_text("Bookmark this page")
                                .clicked()
                        {
                            self.bookmark(&active.url, &active.title, view.db);
                        }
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
                    if width > 540.0
                        && ui
                            .add(icon_button(Icon::Profile(view.private)))
                            .on_hover_text(if view.private { "Private" } else { "Profile" })
                            .clicked()
                    {
                        self.toggle(Panel::Profile);
                    }
                    if ui
                        .add(icon_button(Icon::Menu))
                        .on_hover_text("Nexora menu")
                        .clicked()
                    {
                        self.toggle(Panel::Menu);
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
            let limit = match self.panel {
                Some(Panel::Menu) => 710.0,
                Some(Panel::Profile) => 320.0,
                _ => 330.0,
            };
            let height = (ctx.screen_rect().height() - bottom - 12.0).clamp(60.0, limit);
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
            egui::Area::new(egui::Id::new((
                "internal_popup",
                self.panel.as_ref().map(std::mem::discriminant),
            )))
            .default_size(vec2(panel_width, available_height))
            .movable(false)
            .fade_in(false)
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
            Some(Panel::Menu | Panel::Profile) => 336.0,
            Some(Panel::Tab(_)) => 310.0,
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
        ui.set_max_height(height);
        egui::Frame::popup(ui.style())
            .rounding(14.0)
            .show(ui, |ui| {
                ui.set_width((width - 16.0).max(1.0));
                ui.spacing_mut().item_spacing.y = 1.0;
                egui::ScrollArea::vertical()
                    .id_salt(self.panel.as_ref().map(std::mem::discriminant))
                    .min_scrolled_height(24.0)
                    .max_height((height - 16.0).max(20.0))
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
                    ("Reopen closed tab", "Ctrl+Shift+T", Action::ReopenClosedTab),
                    ("Settings", "", Action::Navigate("nexora://settings".into())),
                    ("Print", "Ctrl+P", Action::Print),
                    ("Developer tools", "F12", Action::DevTools),
                    ("Full screen", "F11", Action::ToggleFullscreen),
                ];
                for (index, (label, shortcut, action)) in items.into_iter().enumerate() {
                    if matches!(index, 3 | 7) {
                        ui.separator();
                    }
                    let enabled = !matches!(action, Action::Print | Action::DevTools)
                        || is_web_url(&active.url);
                    if enabled && menu_button(ui, label, shortcut, true) {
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
                ui.separator();
                if menu_button(ui, "Close window", "Ctrl+Shift+W", true) {
                    actions.push(Action::CloseWindow);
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
                    "Private window"
                } else {
                    "Local profile"
                });
                ui.vertical_centered(|ui| {
                    ui.add_space(8.0);
                    let (rect, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
                    ui.painter()
                        .circle_filled(rect.center(), 24.0, ui.visuals().selection.bg_fill);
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
                    if !view.private {
                        ui.weak("Local profile");
                    }
                    ui.add_space(8.0);
                });
                if current.is_some() && menu_button(ui, "Edit current profile", "", true) {
                    self.draft_name = name.to_owned();
                    self.panel = Some(Panel::ProfileName(false));
                }
                if menu_button(ui, "Settings", "", true) {
                    actions.push(Action::Navigate("nexora://settings".into()));
                    self.close_panel();
                }
                if !view.private {
                    ui.separator();
                    if profiles.len() > 1 {
                        ui.weak("Other profiles");
                    }
                    for profile in profiles.into_iter().filter(|p| !p.is_active) {
                        if menu_button(ui, &profile.name, "", true) {
                            actions.push(Action::SwitchProfile(profile.id));
                            self.close_panel();
                        }
                    }
                    if menu_button(ui, "Add profile", "", true) {
                        self.draft_name.clear();
                        self.panel = Some(Panel::ProfileName(true));
                    }
                }
                ui.separator();
                if menu_button(
                    ui,
                    if view.private {
                        "New window"
                    } else {
                        "New private window"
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
                if ui.button("New tab to the right").clicked() {
                    actions.push(Action::NewTabAfter {
                        id: id.clone(),
                        url: "nexora://home".into(),
                    });
                    self.close_panel();
                }
                if ui.button("Duplicate tab").clicked() {
                    actions.push(Action::NewTabAfter {
                        id: id.clone(),
                        url: tab.url.clone(),
                    });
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
                let other_tabs: Vec<_> = view
                    .tabs
                    .records()
                    .iter()
                    .filter(|tab| tab.id != id && !tab.pinned)
                    .map(|tab| tab.id.clone())
                    .collect();
                if ui
                    .add_enabled(
                        !other_tabs.is_empty(),
                        egui::Button::new("Close other tabs"),
                    )
                    .clicked()
                {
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
                if ui
                    .add_enabled(
                        !right_tabs.is_empty(),
                        egui::Button::new("Close tabs to the right"),
                    )
                    .clicked()
                {
                    actions.extend(right_tabs.into_iter().map(Action::CloseTab));
                    self.close_panel();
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
                        "nexora://home" => {
                            let width = (ui.available_width() - 16.0).clamp(120.0, 560.0);
                            let height = ui.ctx().available_rect().height();
                            let compact = height < 300.0;
                            ui.vertical_centered(|ui| {
                                ui.add_space(
                                    ((height - if compact { 165.0 } else { 270.0 }) * 0.36)
                                        .clamp(0.0, 130.0),
                                );
                                if !compact {
                                    if let Some(logo) = &self.home_logo {
                                        ui.add(
                                            egui::Image::from_texture((
                                                logo.id(),
                                                vec2(64.0, 64.0),
                                            ))
                                            .rounding(32.0),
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
                                let mut search_ui =
                                    ui.new_child(egui::UiBuilder::new().max_rect(bar));
                                let response = search_ui.put(
                                    egui::Rect::from_min_max(
                                        bar.min + vec2(40.0, 4.0),
                                        bar.max - vec2(16.0, 4.0),
                                    ),
                                    egui::TextEdit::singleline(&mut self.page_query)
                                        .frame(false)
                                        .margin(vec2(0.0, 8.0))
                                        .desired_width(width - 56.0)
                                        .hint_text("Search the web"),
                                );
                                let icon = egui::Rect::from_center_size(
                                    bar.left_center() + vec2(21.0, 0.0),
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
                                                        egui::Button::new(title).rounding(16.0),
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
                                                    egui::Button::new("Add shortcut")
                                                        .rounding(16.0),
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
    if !enabled {
        return false;
    }
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    let p = ui.painter();
    if response.hovered() || response.has_focus() {
        p.rect_filled(rect, 7.0, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let color = ui.visuals().text_color();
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
        );
    };
    match label {
        "New tab" | "Add profile" => {
            line(-5., 0., 5., 0.);
            line(0., -5., 0., 5.);
            if label == "Add profile" {
                circle(0., 0., 8.);
            }
        }
        "New window" | "Close window" => {
            box_at(15., 12.);
            if label == "New window" {
                line(-7., -2., 7., -2.);
            } else {
                line(-3., -3., 3., 3.);
                line(3., -3., -3., 3.);
            }
        }
        "New private window" => {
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
        "Downloads" => {
            line(0., -7., 0., 3.);
            line(-4., -1., 0., 3.);
            line(4., -1., 0., 3.);
            line(-6., 7., 6., 7.);
        }
        "Bookmarks" => {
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
        "Search tabs" => {
            circle(-2., -2., 5.);
            line(2., 2., 7., 7.);
        }
        "Clear browsing data" => {
            box_at(10., 13.);
            line(-7., -6., 7., -6.);
            line(-2., -8., 2., -8.);
            line(0., -3., 0., 3.);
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
        "Edit current profile" => {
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
        shortcut,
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
            Icon::Profile(private) => {
                let fill = if private {
                    Color32::from_rgb(98, 73, 148)
                } else {
                    Color32::from_rgb(56, 110, 181)
                };
                ui.painter().circle_filled(center, 11.0, fill);
                ui.painter()
                    .circle_filled(point(0.0, -3.0), 3.2, Color32::WHITE);
                ui.painter().rect_filled(
                    egui::Rect::from_center_size(point(0.0, 4.0), vec2(12.0, 5.0)),
                    2.5,
                    Color32::WHITE,
                );
            }
            #[cfg(target_os = "windows")]
            Icon::Site => {
                for sign in [-1.0, 1.0] {
                    line((0.0, sign * 3.0), (-6.0 * sign, sign * 3.0));
                    ui.painter()
                        .circle_stroke(point(sign * 3.5, sign * 3.0), 2.0, stroke);
                }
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
            Icon::Profile(true) => "Private",
            Icon::Profile(false) => "Profile",
            #[cfg(target_os = "windows")]
            Icon::Site => "Site settings",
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
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
        });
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
