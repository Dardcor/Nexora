#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod browser;
mod commands;
mod desktop;
mod downloads;
mod favicon;
mod file_dialog;
mod landscape;
#[cfg(target_os = "windows")]
mod native_extensions;
mod native_graphics;
mod native_ui;
#[cfg(target_os = "windows")]
mod native_windows;
mod tab_webview;
mod window;

use commands::BrowserAction;
use std::error::Error;
use tao::{
    event::{ElementState, Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};

fn main() -> Result<(), Box<dyn Error>> {
    #[cfg(target_os = "windows")]
    nexora::vault::storage::cleanup_stale_private_dirs();
    #[cfg(target_os = "windows")]
    window::set_app_user_model_id();
    let private = std::env::args().any(|arg| arg == "--incognito");
    let additional = std::env::args().any(|arg| arg == "--new-window");
    let smoke = std::env::args().any(|arg| arg == "--smoke-test");
    let args: Vec<_> = std::env::args().skip(1).collect();
    let profile = args
        .iter()
        .position(|arg| arg == "--profile")
        .map(|index| {
            args.get(index + 1)
                .filter(|value| !value.is_empty())
                .cloned()
                .ok_or("Missing profile ID")
        })
        .transpose()?;
    #[cfg(target_os = "windows")]
    let private_webview_data = if private {
        let path = desktop::private_webview_data_dir()?;
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &path);
        Some(path)
    } else {
        None
    };
    let requested_size = std::env::var(if smoke {
        "NEXORA_SMOKE_SIZE"
    } else {
        "NEXORA_UI_SIZE"
    })
    .ok()
    .and_then(|value| {
        let (width, height) = value.split_once('x')?;
        Some((width.parse::<u32>().ok()?, height.parse::<u32>().ok()?))
    })
    .filter(|(width, height)| (320..=4096).contains(width) && (240..=4096).contains(height))
    .map(|(width, height)| (f64::from(width), f64::from(height)));
    let launch_url = std::env::args()
        .skip(1)
        .find(|arg| nexora::navigation::is_web_url(arg));
    let expects_webview = launch_url.is_some();
    let event_loop = EventLoopBuilder::<BrowserAction>::with_user_event().build();
    let size = requested_size.unwrap_or_else(|| {
        if smoke {
            (1280.0, 800.0)
        } else {
            event_loop
                .primary_monitor()
                .map(|monitor| initial_window_size(monitor.size(), monitor.scale_factor()))
                .unwrap_or((1280.0, 800.0))
        }
    });
    let proxy = event_loop.create_proxy();
    let icon =
        tao::window::Icon::from_rgba(include_bytes!("../assets/icon-32.rgba").to_vec(), 32, 32)
            .ok();
    let window = WindowBuilder::new()
        .with_title(if private {
            "Nexora · Private"
        } else {
            "Nexora"
        })
        .with_window_icon(icon)
        .with_decorations(!cfg!(target_os = "windows"))
        .with_resizable(true)
        .with_visible(!smoke)
        .with_inner_size(tao::dpi::LogicalSize::new(size.0, size.1))
        .with_min_inner_size(tao::dpi::LogicalSize::new(320.0, 240.0))
        .build(&event_loop)?;
    #[cfg(target_os = "linux")]
    {
        use gtk::prelude::*;
        use tao::platform::unix::WindowExtUnix;

        let gtk_window = window.gtk_window();
        gtk_window.connect_motion_notify_event(|_, _| {
            if std::env::var_os("NEXORA_UI_TRACE").is_some() {
                eprintln!("ui gtk motion event");
            }
            gtk::glib::Propagation::Proceed
        });
        gtk_window.connect_button_press_event(|_, _| {
            if std::env::var_os("NEXORA_UI_TRACE").is_some() {
                eprintln!("ui gtk button event");
            }
            gtk::glib::Propagation::Proceed
        });
        gtk_window.connect_key_press_event(|_, _| {
            if std::env::var_os("NEXORA_UI_TRACE").is_some() {
                eprintln!("ui gtk key event");
            }
            gtk::glib::Propagation::Proceed
        });
    }
    if std::env::var_os("NEXORA_UI_TRACE").is_some() {
        eprintln!("ui startup window-ready");
    }
    let data_dir = std::env::var_os("NEXORA_DATA_DIR")
        .filter(|p| !p.is_empty())
        .map(std::path::PathBuf::from);
    let temporary_dir = if smoke && data_dir.is_none() {
        let dir = std::env::temp_dir().join(format!("nexora-smoke-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir)?;
        Some(dir)
    } else {
        None
    };
    let data_dir = data_dir.or_else(|| temporary_dir.clone());
    #[cfg(target_os = "windows")]
    let overlay = {
        use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
        WindowBuilder::new()
            .with_owner_window(window.hwnd())
            .with_skip_taskbar(true)
            .with_title("Nexora panel")
            .with_decorations(false)
            .with_resizable(false)
            .with_visible(false)
            .with_focused(false)
            .with_focusable(true)
            .with_inner_size(tao::dpi::PhysicalSize::new(1, 1))
            .build(&event_loop)?
    };
    #[cfg(target_os = "linux")]
    let overlay = {
        use tao::platform::unix::{WindowBuilderExtUnix, WindowExtUnix};
        WindowBuilder::new()
            .with_transient_for(window.gtk_window())
            .with_skip_taskbar(true)
            .with_title("Nexora panel")
            .with_decorations(false)
            .with_resizable(false)
            .with_transparent(true)
            .with_transparent_draw(false)
            .with_visible(false)
            .with_focused(false)
            .with_focusable(true)
            .with_inner_size(tao::dpi::PhysicalSize::new(1, 1))
            .build(&event_loop)?
    };
    #[cfg(target_os = "macos")]
    let overlay = {
        use tao::platform::macos::{WindowBuilderExtMacOS, WindowExtMacOS};
        WindowBuilder::new()
            .with_parent_window(window.ns_window())
            .with_title("Nexora panel")
            .with_decorations(false)
            .with_resizable(false)
            .with_transparent(true)
            .with_visible(false)
            .with_focused(false)
            .with_focusable(true)
            .with_inner_size(tao::dpi::PhysicalSize::new(1, 1))
            .build(&event_loop)?
    };
    let windows = browser::BrowserWindows { window, overlay };
    if smoke {
        let mut browser = browser::Browser::new(
            windows, proxy, private, false, data_dir, profile, launch_url,
        )?;
        if let Some(path) = std::env::var_os("NEXORA_SMOKE_IMAGE") {
            if !expects_webview && std::env::var_os("NEXORA_DATA_DIR").is_none() {
                let tabs = std::env::var("NEXORA_SMOKE_TABS")
                    .ok()
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(1)
                    .min(100);
                for _ in 1..tabs {
                    browser.shortcut("new_tab");
                }
                if tabs > 1 {
                    browser.shortcut("history");
                }
            }
            browser.draw()?;
            if let Ok(panel) = std::env::var("NEXORA_SMOKE_PANEL") {
                if matches!(panel.as_str(), "more_menu" | "profile") {
                    browser.shortcut(&panel);
                    browser.draw()?;
                    browser.draw()?;
                }
            }
            browser.capture_next_frame(path.into());
        }
        let result = browser
            .draw()
            .and_then(|()| browser.verify_smoke(expects_webview));
        browser.close_webviews();
        drop(browser);
        #[cfg(target_os = "windows")]
        if let Some(dir) = private_webview_data.as_deref() {
            if !desktop::cleanup_private_webview_data_dir(dir) {
                return Err("Could not clear temporary private browsing data".into());
            }
        }
        if let Some(dir) = temporary_dir {
            let _ = std::fs::remove_dir_all(dir);
        }
        return result;
    }
    let mut browser = None;
    let mut windows = Some(windows);
    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        if matches!(&event, Event::MainEventsCleared) && browser.is_none() {
            let Some(windows) = windows.take() else {
                *flow = ControlFlow::Exit;
                return;
            };
            browser = match browser::Browser::new(
                windows,
                proxy.clone(),
                private,
                !private && !additional,
                data_dir.clone(),
                profile.clone(),
                launch_url.clone(),
            ) {
                Ok(browser) => Some(browser),
                Err(error) => {
                    eprintln!("Browser startup failed: {error}");
                    #[cfg(target_os = "windows")]
                    if let Some(dir) = private_webview_data.as_deref() {
                        desktop::cleanup_private_webview_data_dir(dir);
                    }
                    *flow = ControlFlow::Exit;
                    return;
                }
            };
            if let Some(browser) = browser.as_ref() {
                if std::env::var_os("NEXORA_UI_TRACE").is_some() {
                    eprintln!("ui browser initialized");
                }
                browser.window.request_redraw();
            }
        }
        let Some(browser) = browser.as_mut() else {
            return;
        };
        let overlay_id = browser.overlay_window_id();
        *flow = ControlFlow::WaitUntil(browser.next_wakeup());
        if std::env::var_os("NEXORA_UI_TRACE").is_some() {
            if let Event::WindowEvent {
                window_id, event, ..
            } = &event
            {
                let event_kind = match event {
                    WindowEvent::CursorMoved { .. } => Some("cursor_moved"),
                    WindowEvent::MouseInput { .. } => Some("mouse_input"),
                    WindowEvent::KeyboardInput { .. } => Some("keyboard_input"),
                    WindowEvent::Focused(_) => Some("focus_changed"),
                    _ => None,
                };
                if let Some(event_kind) = event_kind {
                    eprintln!("ui native event window={window_id:?} kind={event_kind}");
                }
            }
        }
        match event {
            Event::NewEvents(StartCause::Init) => {
                if std::env::var_os("NEXORA_UI_TRACE").is_some() {
                    eprintln!("ui event loop initialized");
                }
                browser.window.request_redraw();
            }
            Event::UserEvent(action) => {
                #[cfg(target_os = "windows")]
                let redraw = !matches!(action, BrowserAction::ResourceBlocked(_));
                #[cfg(not(target_os = "windows"))]
                let redraw = true;
                if browser.handle(action) {
                    browser.close_webviews();
                    #[cfg(target_os = "windows")]
                    if let Some(dir) = private_webview_data.as_deref() {
                        desktop::cleanup_private_webview_data_dir(dir);
                    }
                    *flow = ControlFlow::Exit;
                }
                if redraw {
                    browser.window.request_redraw();
                }
            }
            Event::WindowEvent {
                window_id, event, ..
            } if window_id == overlay_id => browser.overlay_event(&event),
            Event::WindowEvent { event, .. } => {
                match &event {
                    WindowEvent::CloseRequested => {
                        browser.save();
                        browser.close_webviews();
                        #[cfg(target_os = "windows")]
                        if let Some(dir) = private_webview_data.as_deref() {
                            desktop::cleanup_private_webview_data_dir(dir);
                        }
                        *flow = ControlFlow::Exit;
                        return;
                    }
                    WindowEvent::Resized(size) => browser.resize(*size),
                    WindowEvent::ScaleFactorChanged { new_inner_size, .. } => {
                        browser.resize(**new_inner_size)
                    }
                    WindowEvent::ThemeChanged(theme) => browser.theme_changed(*theme),
                    WindowEvent::KeyboardInput { event: key, .. }
                        if key.state == ElementState::Pressed =>
                    {
                        browser.key(key);
                    }
                    _ => {}
                }
                browser.input(&event);
                browser.window.request_redraw();
            }
            Event::RedrawRequested(id) if id == browser.window.id() => {
                if let Err(error) = browser.draw() {
                    eprintln!("Rendering failed: {error}");
                    browser.close_webviews();
                    #[cfg(target_os = "windows")]
                    if let Some(dir) = private_webview_data.as_deref() {
                        desktop::cleanup_private_webview_data_dir(dir);
                    }
                    *flow = ControlFlow::Exit;
                } else {
                    *flow = ControlFlow::WaitUntil(browser.next_wakeup());
                    if std::env::var_os("NEXORA_UI_TRACE").is_some() {
                        eprintln!("ui redraw handler complete");
                    }
                }
            }
            Event::MainEventsCleared => {
                browser.sweep();
                browser.repaint_if_due();
            }
            _ => {}
        }
    });
}

fn initial_window_size(monitor_size: tao::dpi::PhysicalSize<u32>, scale_factor: f64) -> (f64, f64) {
    let scale = if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor
    } else {
        1.0
    };
    let available_width = f64::from(monitor_size.width) / scale * 0.9;
    let available_height = f64::from(monitor_size.height) / scale * 0.9;
    (
        1280.0_f64.min(available_width.max(320.0)),
        800.0_f64.min(available_height.max(240.0)),
    )
}

#[cfg(test)]
mod tests {
    use super::initial_window_size;
    use tao::dpi::PhysicalSize;

    #[test]
    fn initial_window_fits_scaled_monitor_bounds() {
        assert_eq!(
            initial_window_size(PhysicalSize::new(1280, 720), 1.5),
            (768.0, 432.0)
        );
        assert_eq!(
            initial_window_size(PhysicalSize::new(3840, 2160), 2.0),
            (1280.0, 800.0)
        );
        assert_eq!(
            initial_window_size(PhysicalSize::new(1280, 720), 0.0),
            (1152.0, 648.0)
        );
    }
}
