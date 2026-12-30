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

#[cfg(target_os = "windows")]
struct Overlay {
    surface: Surface<WindowSurface>,
    window: Window,
    rects: Vec<egui::Rect>,
    dirty: bool,
    origin: tao::dpi::PhysicalPosition<i32>,
}

pub struct NativeGraphics {
    #[cfg(target_os = "windows")]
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
    pub fn new(
        window: &Window,
        #[cfg(target_os = "windows")] overlay_window: Window,
    ) -> Result<Self, Box<dyn Error>> {
        let raw_window = window.window_handle()?.as_raw();
        let raw_display = window.display_handle()?.as_raw();
        #[cfg(target_os = "windows")]
        let preference = DisplayApiPreference::Wgl(Some(raw_window));
        #[cfg(target_os = "macos")]
        let preference = DisplayApiPreference::Cgl;
        #[cfg(target_os = "linux")]
        let preference = DisplayApiPreference::Egl;
        let display = unsafe { Display::new(raw_display, preference)? };
        let config = unsafe {
            display
                .find_configs(ConfigTemplateBuilder::new().with_alpha_size(8).build())?
                .next()
                .ok_or("No OpenGL configuration is available")?
        };
        let attributes = ContextAttributesBuilder::new().build(Some(raw_window));
        let context = unsafe { display.create_context(&config, &attributes)? };
        let size = window.inner_size();
        let attributes = SurfaceAttributesBuilder::<WindowSurface>::new().build(
            raw_window,
            NonZeroU32::new(size.width.max(1)).unwrap(),
            NonZeroU32::new(size.height.max(1)).unwrap(),
        );
        let surface = unsafe { display.create_window_surface(&config, &attributes)? };
        #[cfg(target_os = "windows")]
        let overlay = {
            let one = NonZeroU32::MIN;
            let attrs = SurfaceAttributesBuilder::<WindowSurface>::new().build(
                overlay_window.window_handle()?.as_raw(),
                one,
                one,
            );
            Overlay {
                surface: unsafe { display.create_window_surface(&config, &attrs)? },
                window: overlay_window,
                rects: Vec::new(),
                dirty: true,
                origin: Default::default(),
            }
        };
        let context = context.make_current(&surface)?;
        let gl = unsafe {
            glow::Context::from_loader_function(|name| {
                let name = std::ffi::CString::new(name).unwrap();
                display.get_proc_address(&name)
            })
        };
        let painter = Painter::new(Arc::new(gl), "", None, false)?;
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
            #[cfg(target_os = "windows")]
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
        #[cfg(target_os = "windows")]
        {
            self.overlay.dirty = true;
        }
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

    #[cfg(target_os = "windows")]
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

    pub fn draw(
        &mut self,
        #[cfg(target_os = "windows")] owner: &Window,
        mut draw: impl FnMut(&egui::Context) -> Vec<egui::Rect>,
    ) -> Result<(String, Duration), Box<dyn Error>> {
        if self.size.width == 0 || self.size.height == 0 {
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
        #[cfg(target_os = "windows")]
        {
            use glutin::context::PossiblyCurrentGlContext;
            let layer = &mut self.overlay;
            if overlays.is_empty() {
                if !layer.rects.is_empty() {
                    use tao::platform::windows::WindowExtWindows;
                    use windows::Win32::{
                        Foundation::HWND,
                        UI::WindowsAndMessaging::{ShowWindow, SW_HIDE},
                    };
                    unsafe {
                        let _ = ShowWindow(HWND(layer.window.hwnd() as _), SW_HIDE);
                    }
                    layer.rects.clear();
                }
            } else {
                let origin = owner.inner_position()?;
                if layer.dirty || layer.rects != overlays || layer.origin != origin {
                    layer.origin = origin;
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
                self.context.make_current(&layer.surface)?;
                self.painter.clear(size, [0.10, 0.11, 0.14, 1.0]);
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

impl Drop for NativeGraphics {
    fn drop(&mut self) {
        self.painter.destroy();
    }
}
