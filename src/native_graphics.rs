use egui_glow::{glow, Painter};
use glutin::{
    config::ConfigTemplateBuilder,
    context::{ContextAttributesBuilder, NotCurrentGlContext, PossiblyCurrentContext},
    display::{Display, DisplayApiPreference, GlDisplay},
    prelude::GlSurface,
    surface::{Surface, SurfaceAttributesBuilder, WindowSurface},
};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use std::{
    error::Error,
    num::NonZeroU32,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use tao::{
    dpi::PhysicalSize,
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    keyboard::ModifiersState,
    window::Window,
};

struct Overlay {
    surface: Surface<WindowSurface>,
    window: Window,
    rects: Vec<egui::Rect>,
    dirty: bool,
    focus_pending: bool,
    origin: tao::dpi::PhysicalPosition<i32>,
}

pub struct NativeGraphics {
    overlay: Overlay,
    painter: Painter,
    surface: Surface<WindowSurface>,
    context: PossiblyCurrentContext,
    ui: egui::Context,
    input: egui::RawInput,
    modifiers: egui::Modifiers,
    pointer: egui::Pos2,
    started: Instant,
    size: PhysicalSize<u32>,
    scale: f32,
    capture: Option<PathBuf>,
}

impl NativeGraphics {
    pub fn new(window: &Window, overlay_window: Window) -> Result<Self, Box<dyn Error>> {
        let raw_window = window.window_handle()?.as_raw();
        let raw_display = window.display_handle()?.as_raw();
        trace_ui(&format!(
            "main-window id={:?} handle={raw_window:?}",
            window.id()
        ));
        #[cfg(target_os = "windows")]
        let preference = DisplayApiPreference::Wgl(Some(raw_window));
        #[cfg(target_os = "macos")]
        let preference = DisplayApiPreference::Cgl;
        #[cfg(target_os = "linux")]
        let preference = DisplayApiPreference::Egl;
        let display = unsafe { Display::new(raw_display, preference)? };
        trace_ui("display-ready");
        let config = unsafe {
            display
                .find_configs(ConfigTemplateBuilder::new().with_alpha_size(8).build())?
                .next()
                .ok_or("No OpenGL configuration is available")?
        };
        trace_ui("config-ready");
        let attributes = ContextAttributesBuilder::new().build(Some(raw_window));
        let context = unsafe { display.create_context(&config, &attributes)? };
        let size = window.inner_size();
        let attributes = SurfaceAttributesBuilder::<WindowSurface>::new().build(
            raw_window,
            NonZeroU32::new(size.width.max(1)).unwrap(),
            NonZeroU32::new(size.height.max(1)).unwrap(),
        );
        let surface = unsafe { display.create_window_surface(&config, &attributes)? };
        trace_ui("surface-ready");
        #[cfg(target_os = "linux")]
        {
            use gtk::prelude::*;
            use tao::platform::unix::WindowExtUnix;

            overlay_window.gtk_window().realize();
            trace_ui("overlay-realized");
        }
        let overlay_handle = overlay_window.window_handle()?.as_raw();
        trace_ui(&format!(
            "overlay-window id={:?} handle={overlay_handle:?}",
            overlay_window.id()
        ));
        let overlay = {
            let one = NonZeroU32::MIN;
            let attrs =
                SurfaceAttributesBuilder::<WindowSurface>::new().build(overlay_handle, one, one);
            Overlay {
                surface: unsafe { display.create_window_surface(&config, &attrs)? },
                window: overlay_window,
                rects: Vec::new(),
                dirty: true,
                focus_pending: false,
                origin: Default::default(),
            }
        };
        trace_ui("overlay-surface-ready");
        let context = context.make_current(&surface)?;
        trace_ui("context-current");
        let gl = unsafe {
            glow::Context::from_loader_function(|name| {
                let name = std::ffi::CString::new(name).unwrap();
                display.get_proc_address(&name)
            })
        };
        let painter = Painter::new(Arc::new(gl), "", None, false)?;
        trace_ui("painter-ready");
        let ui = egui::Context::default();
        ui.options_mut(|options| options.zoom_with_keyboard = false);
        let system_font = {
            #[cfg(target_os = "windows")]
            {
                std::env::var_os("WINDIR")
                    .and_then(|root| {
                        std::fs::read(std::path::PathBuf::from(root).join("Fonts/segoeui.ttf")).ok()
                    })
                    .map(|bytes| ("Segoe UI", bytes))
            }
            #[cfg(target_os = "macos")]
            {
                [
                    "/System/Library/Fonts/Supplemental/Arial.ttf",
                    "/System/Library/Fonts/Helvetica.ttc",
                ]
                .into_iter()
                .find_map(|path| std::fs::read(path).ok())
                .map(|bytes| ("System Sans", bytes))
            }
            #[cfg(not(any(target_os = "windows", target_os = "macos")))]
            {
                [
                    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                    "/usr/share/fonts/TTF/DejaVuSans.ttf",
                ]
                .into_iter()
                .find_map(|path| std::fs::read(path).ok())
                .map(|bytes| ("System Sans", bytes))
            }
        };
        if let Some((name, bytes)) = system_font {
            let mut fonts = egui::FontDefinitions::default();
            fonts
                .font_data
                .insert(name.into(), egui::FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, name.into());
            ui.set_fonts(fonts);
        }
        let scale = window.scale_factor() as f32;
        ui.set_pixels_per_point(scale);
        Ok(Self {
            overlay,
            painter,
            surface,
            context,
            ui,
            input: egui::RawInput::default(),
            modifiers: egui::Modifiers::default(),
            pointer: egui::Pos2::ZERO,
            started: Instant::now(),
            size,
            scale,
            capture: None,
        })
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>, scale: f64) {
        self.overlay.dirty = true;
        self.size = size;
        self.scale = scale as f32;
        self.ui.set_pixels_per_point(self.scale);
        if let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        {
            self.surface.resize(&self.context, width, height);
        }
    }

    pub fn event(&mut self, event: &WindowEvent<'_>) {
        match event {
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers(*modifiers),
            WindowEvent::Focused(focused) => self.input.focused = *focused,
            WindowEvent::ReceivedImeText(text) => {
                if !text.chars().any(char::is_control) {
                    self.input.events.push(egui::Event::Text(text.clone()));
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer = egui::pos2(
                    position.x as f32 / self.scale,
                    position.y as f32 / self.scale,
                );
                self.input
                    .events
                    .push(egui::Event::PointerMoved(self.pointer));
            }
            WindowEvent::CursorLeft { .. } => self.input.events.push(egui::Event::PointerGone),
            WindowEvent::MouseInput { state, button, .. } => {
                let button = match button {
                    MouseButton::Left => egui::PointerButton::Primary,
                    MouseButton::Right => egui::PointerButton::Secondary,
                    MouseButton::Middle => egui::PointerButton::Middle,
                    _ => return,
                };
                self.input.events.push(egui::Event::PointerButton {
                    pos: self.pointer,
                    button,
                    pressed: *state == ElementState::Pressed,
                    modifiers: self.modifiers,
                });
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (unit, delta) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => {
                        (egui::MouseWheelUnit::Line, egui::vec2(*x, *y))
                    }
                    MouseScrollDelta::PixelDelta(p) => (
                        egui::MouseWheelUnit::Point,
                        egui::vec2(p.x as f32 / self.scale, p.y as f32 / self.scale),
                    ),
                    _ => return,
                };
                self.input.events.push(egui::Event::MouseWheel {
                    unit,
                    delta,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: self.modifiers,
                });
            }
            WindowEvent::Touch(touch) => {
                let position = egui::pos2(
                    touch.location.x as f32 / self.scale,
                    touch.location.y as f32 / self.scale,
                );
                self.pointer = position;
                let phase = match touch.phase {
                    tao::event::TouchPhase::Started => egui::TouchPhase::Start,
                    tao::event::TouchPhase::Moved => egui::TouchPhase::Move,
                    tao::event::TouchPhase::Ended => egui::TouchPhase::End,
                    tao::event::TouchPhase::Cancelled => egui::TouchPhase::Cancel,
                    _ => egui::TouchPhase::Cancel,
                };
                self.input.events.push(egui::Event::PointerMoved(position));
                self.input.events.push(egui::Event::Touch {
                    device_id: egui::TouchDeviceId(0),
                    id: egui::TouchId(touch.id),
                    phase,
                    pos: position,
                    force: touch.force.map(|force| match force {
                        tao::event::Force::Calibrated { force, .. } => force as f32,
                        _ => 0.0,
                    }),
                });
                if matches!(
                    phase,
                    egui::TouchPhase::Start | egui::TouchPhase::End | egui::TouchPhase::Cancel
                ) {
                    self.input.events.push(egui::Event::PointerButton {
                        pos: position,
                        button: egui::PointerButton::Primary,
                        pressed: phase == egui::TouchPhase::Start,
                        modifiers: self.modifiers,
                    });
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
                let modifiers = self.modifiers;
                let key = match &event.logical_key {
                    tao::keyboard::Key::Character(text) => egui::Key::from_name(text),
                    _ => None,
                }
                .or_else(|| {
                    let name = format!("{:?}", event.physical_key);
                    egui::Key::from_name(
                        name.strip_prefix("Key")
                            .or_else(|| name.strip_prefix("Digit"))
                            .unwrap_or(&name),
                    )
                });
                if let Some(key) = key {
                    self.input.events.push(egui::Event::Key {
                        key,
                        physical_key: None,
                        pressed,
                        repeat: event.repeat,
                        modifiers,
                    });
                }
                if pressed && !modifiers.command && !modifiers.alt {
                    if let Some(text) = event
                        .text
                        .filter(|text| !text.chars().any(char::is_control))
                    {
                        self.input.events.push(egui::Event::Text(text.to_owned()));
                    }
                }
                if pressed && modifiers.command {
                    match key {
                        Some(egui::Key::C) => self.input.events.push(egui::Event::Copy),
                        Some(egui::Key::X) => self.input.events.push(egui::Event::Cut),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    pub fn pointer(&self) -> egui::Pos2 {
        self.pointer
    }

    fn modifiers(&mut self, modifiers: ModifiersState) {
        self.modifiers = egui::Modifiers {
            alt: modifiers.alt_key(),
            ctrl: modifiers.control_key(),
            shift: modifiers.shift_key(),
            mac_cmd: cfg!(target_os = "macos") && modifiers.super_key(),
            command: if cfg!(target_os = "macos") {
                modifiers.super_key()
            } else {
                modifiers.control_key()
            },
        };
        self.input
            .events
            .push(egui::Event::ModifiersChanged(self.modifiers));
    }

    pub fn paste(&mut self, text: String) {
        self.input.events.push(egui::Event::Paste(text));
    }

    pub fn capture_next_frame(&mut self, path: PathBuf) {
        self.capture = Some(path);
    }

    pub fn overlay_window_id(&self) -> tao::window::WindowId {
        self.overlay.window.id()
    }

    pub fn draw(
        &mut self,
        owner: &Window,
        mut draw: impl FnMut(&egui::Context) -> Vec<egui::Rect>,
    ) -> Result<(String, Duration), Box<dyn Error>> {
        if self.size.width == 0 || self.size.height == 0 {
            self.overlay.window.set_visible(false);
            self.overlay.rects.clear();
            return Ok((String::new(), Duration::MAX));
        }
        self.input.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(
                self.size.width as f32 / self.scale,
                self.size.height as f32 / self.scale,
            ),
        ));
        self.input.time = Some(self.started.elapsed().as_secs_f64());
        let mut overlays = Vec::new();
        let mut output = self
            .ui
            .run_pass(self.input.take(), |ctx| overlays = draw(ctx));
        let repaint = output
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map_or(Duration::MAX, |viewport| viewport.repaint_delay);
        let shapes = self.ui.tessellate(output.shapes, output.pixels_per_point);
        let size = [self.size.width, self.size.height];
        self.painter.clear(size, [0.10, 0.11, 0.14, 1.0]);
        self.painter.paint_and_update_textures(
            size,
            output.pixels_per_point,
            &shapes,
            &mut output.textures_delta,
        );
        if let Some(path) = self.capture.take() {
            let image = self.painter.read_screen_rgba(size);
            let pixels: Vec<u8> = image
                .pixels()
                .iter()
                .flat_map(|color| color.to_array())
                .collect();
            let file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)?;
            let mut encoder = png::Encoder::new(file, size[0], size[1]);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.write_header()?.write_image_data(&pixels)?;
        }
        self.surface.swap_buffers(&self.context)?;
        {
            use glutin::context::PossiblyCurrentGlContext;
            let layer = &mut self.overlay;
            if overlays.is_empty() {
                if !layer.rects.is_empty() {
                    layer.window.set_visible(false);
                    layer.rects.clear();
                    layer.focus_pending = false;
                }
            } else {
                let focus_overlay = layer.rects.is_empty();
                let origin = owner.inner_position().unwrap_or(layer.origin);
                if layer.dirty || layer.rects != overlays || layer.origin != origin {
                    layer.origin = origin;
                    layer.window.set_outer_position(origin);
                    layer.window.set_inner_size(self.size);
                    #[cfg(target_os = "linux")]
                    set_linux_overlay_input_region(&layer.window, &overlays);
                    #[cfg(target_os = "windows")]
                    crate::native_windows::show_overlay(
                        &layer.window,
                        origin,
                        self.size,
                        self.scale,
                        &overlays,
                    )?;
                    layer.surface.resize(
                        &self.context,
                        NonZeroU32::new(self.size.width.max(1)).unwrap(),
                        NonZeroU32::new(self.size.height.max(1)).unwrap(),
                    );
                    layer.rects = overlays;
                    layer.dirty = false;
                }
                layer.window.set_visible(true);
                if focus_overlay {
                    layer.focus_pending = true;
                    owner.request_redraw();
                } else if layer.focus_pending {
                    layer.window.set_focus();
                    layer.focus_pending = false;
                }
                self.context.make_current(&layer.surface)?;
                let clear = if cfg!(target_os = "windows") {
                    [0.10, 0.11, 0.14, 1.0]
                } else {
                    [0.0, 0.0, 0.0, 0.0]
                };
                self.painter.clear(size, clear);
                self.painter
                    .paint_primitives(size, output.pixels_per_point, &shapes);
                let result = layer.surface.swap_buffers(&self.context);
                self.context.make_current(&self.surface)?;
                result?;
            }
        }
        let copied_text = output
            .platform_output
            .commands
            .iter()
            .find_map(|command| match command {
                egui::OutputCommand::CopyText(text) => Some(text.clone()),
                _ => None,
            })
            .unwrap_or_default();
        Ok((copied_text, repaint))
    }
}

fn trace_ui(stage: &str) {
    if std::env::var_os("NEXORA_UI_TRACE").is_some() {
        eprintln!("ui startup {stage}");
    }
}

#[cfg(target_os = "linux")]
fn set_linux_overlay_input_region(window: &Window, rects: &[egui::Rect]) {
    use gtk::prelude::*;
    use tao::platform::unix::WindowExtUnix;

    let rectangles: Vec<_> = rects
        .iter()
        .map(|rect| {
            let left = rect.min.x.floor() as i32;
            let top = rect.min.y.floor() as i32;
            let right = rect.max.x.ceil() as i32;
            let bottom = rect.max.y.ceil() as i32;
            gtk::cairo::RectangleInt::new(left, top, (right - left).max(1), (bottom - top).max(1))
        })
        .collect();
    let region = gtk::cairo::Region::create_rectangles(&rectangles);
    window
        .gtk_window()
        .input_shape_combine_region(Some(&region));
}

impl Drop for NativeGraphics {
    fn drop(&mut self) {
        self.painter.destroy();
    }
}
