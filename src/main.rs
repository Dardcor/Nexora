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
    event::{ElementState, Event, WindowEvent},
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
    let size = if smoke {
        std::env::var("NEXORA_SMOKE_SIZE")
            .ok()
            .and_then(|value| {
                let (width, height) = value.split_once('x')?;
                Some((width.parse::<u32>().ok()?, height.parse::<u32>().ok()?))
            })
            .filter(|(width, height)| (320..=4096).contains(width) && (240..=4096).contains(height))
            .unwrap_or((1280, 800))
    } else {
        (1280, 800)
    };
    let launch_url = std::env::args()
        .skip(1)
        .find(|arg| nexora::navigation::is_web_url(arg));
    let expects_webview = launch_url.is_some();
    let event_loop = EventLoopBuilder::<BrowserAction>::with_user_event().build();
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
        .with_inner_size(tao::dpi::LogicalSize::new(
            f64::from(size.0),
            f64::from(size.1),
        ))
        .with_min_inner_size(tao::dpi::LogicalSize::new(320.0, 240.0))
        .build(&event_loop)?;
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
            .with_visible(false)
            .with_focused(false)
            .with_focusable(true)
            .with_inner_size(tao::dpi::PhysicalSize::new(1, 1))
            .build(&event_loop)?
    };
    let mut browser = browser::Browser::new(
        browser::BrowserWindows {
            window,
            #[cfg(target_os = "windows")]
            overlay,
        },
        proxy,
        private,
        !smoke && !private && !additional,
        data_dir,
        profile,
        launch_url,
    )?;
    if smoke {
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
    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::WaitUntil(browser.next_wakeup());
        match event {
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
            #[cfg(target_os = "windows")]
            Event::WindowEvent {
                window_id, event, ..
            } if window_id != browser.window.id() => browser.overlay_event(&event),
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
