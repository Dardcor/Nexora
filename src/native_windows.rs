use crate::BrowserAction;
use base64::{engine::general_purpose::STANDARD, Engine};
use nexora::security::{NexoraSecurityManager, PermissionKind, PermissionState};
use nexora::vault::NexoraDatabase;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tao::event_loop::EventLoopProxy;
use webview2_com::{
    AcceleratorKeyPressedEventHandler, CallDevToolsProtocolMethodCompletedHandler,
    ClearBrowsingDataCompletedHandler, CoTaskMemPWSTR,
    ContainsFullScreenElementChangedEventHandler, FaviconChangedEventHandler,
    GetFaviconCompletedHandler, HistoryChangedEventHandler,
    IsDocumentPlayingAudioChangedEventHandler, IsMutedChangedEventHandler,
    Microsoft::Web::WebView2::Win32::{
        ICoreWebView2, ICoreWebView2Deferral, ICoreWebView2PermissionRequestedEventArgs,
        ICoreWebView2PermissionRequestedEventArgs3, ICoreWebView2Profile2, ICoreWebView2Settings4,
        ICoreWebView2Settings8, ICoreWebView2_13, ICoreWebView2_15, ICoreWebView2_2,
        ICoreWebView2_3, ICoreWebView2_8, COREWEBVIEW2_BROWSING_DATA_KINDS,
        COREWEBVIEW2_BROWSING_DATA_KINDS_ALL_SITE, COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE,
        COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG, COREWEBVIEW2_KEY_EVENT_KIND,
        COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN, COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN,
        COREWEBVIEW2_PERMISSION_KIND, COREWEBVIEW2_PERMISSION_KIND_CAMERA,
        COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ, COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION,
        COREWEBVIEW2_PERMISSION_KIND_MICROPHONE, COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS,
        COREWEBVIEW2_PERMISSION_STATE_ALLOW, COREWEBVIEW2_PERMISSION_STATE_DENY,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
    },
    NewWindowRequestedEventHandler, PermissionRequestedEventHandler, SourceChangedEventHandler,
    TrySuspendCompletedHandler, WebResourceRequestedEventHandler,
};
use windows::{
    core::{w, Interface, BOOL, PCWSTR, PWSTR},
    Win32::{
        System::Com::IStream,
        UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT},
    },
};
use wry::{WebView, WebViewExtWindows};

pub type PopupRequests = Arc<parking_lot::Mutex<HashMap<String, VecDeque<bool>>>>;

pub fn take_popup_initiation(requests: &PopupRequests, url: &str) -> Option<bool> {
    let mut requests = requests.lock();
    let decision = requests.get_mut(url).and_then(VecDeque::pop_front);
    if requests.get(url).is_some_and(VecDeque::is_empty) {
        requests.remove(url);
    }
    decision
}

pub fn show_overlay(
    window: &tao::window::Window,
    origin: tao::dpi::PhysicalPosition<i32>,
    size: tao::dpi::PhysicalSize<u32>,
    scale: f32,
    overlays: &[egui::Rect],
) -> windows::core::Result<()> {
    use tao::platform::windows::WindowExtWindows;
    use windows::Win32::{
        Foundation::HWND,
        Graphics::Gdi::{CombineRgn, CreateRectRgn, DeleteObject, SetWindowRgn, RGN_ERROR, RGN_OR},
        UI::WindowsAndMessaging::{SetWindowPos, HWND_TOP, SWP_NOACTIVATE, SWP_SHOWWINDOW},
    };
    let hwnd = HWND(window.hwnd() as _);
    unsafe {
        let region = CreateRectRgn(0, 0, 0, 0);
        if region.is_invalid() {
            return Err(windows::core::Error::from_thread());
        }
        for rect in overlays {
            let piece = CreateRectRgn(
                (rect.left() * scale).floor() as i32,
                (rect.top() * scale).floor() as i32,
                (rect.right() * scale).ceil() as i32,
                (rect.bottom() * scale).ceil() as i32,
            );
            let valid = !piece.is_invalid()
                && CombineRgn(Some(region), Some(region), Some(piece), RGN_OR) != RGN_ERROR;
            if !piece.is_invalid() {
                let _ = DeleteObject(piece.into());
            }
            if !valid {
                let _ = DeleteObject(region.into());
                return Err(windows::core::Error::from_thread());
            }
        }
        if SetWindowRgn(hwnd, Some(region), false) == 0 {
            let _ = DeleteObject(region.into());
            return Err(windows::core::Error::from_thread());
        }
        SetWindowPos(
            hwnd,
            Some(HWND_TOP),
            origin.x,
            origin.y,
            size.width as i32,
            size.height as i32,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        )
    }
}

pub fn disable_engine_autofill(view: &WebView) -> windows::core::Result<()> {
    unsafe {
        let settings = view
            .controller()
            .CoreWebView2()?
            .Settings()?
            .cast::<ICoreWebView2Settings4>()?;
        settings.SetIsPasswordAutosaveEnabled(false)?;
        settings.SetIsGeneralAutofillEnabled(false)
    }
}

pub fn set_reputation_checking(view: &WebView, enabled: bool) -> windows::core::Result<()> {
    let settings = unsafe { view.controller().CoreWebView2()?.Settings()? }
        .cast::<ICoreWebView2Settings8>()?;
    unsafe { settings.SetIsReputationCheckingRequired(enabled) }
}

pub fn is_private(view: &WebView) -> bool {
    let result = unsafe {
        view.controller()
            .CoreWebView2()
            .and_then(|core| core.cast::<ICoreWebView2_13>())
            .and_then(|core| core.Profile())
            .and_then(|profile| {
                let mut enabled = BOOL::default();
                profile.IsInPrivateModeEnabled(&mut enabled)?;
                Ok(enabled.as_bool())
            })
    };
    result.unwrap_or(false)
}

pub fn clear_site_data(view: &WebView, proxy: EventLoopProxy<BrowserAction>) -> bool {
    let result = unsafe {
        view.controller()
            .CoreWebView2()
            .and_then(|core| core.cast::<ICoreWebView2_13>())
            .and_then(|core| core.Profile())
            .and_then(|profile| profile.cast::<ICoreWebView2Profile2>())
            .and_then(|profile| {
                let kinds = COREWEBVIEW2_BROWSING_DATA_KINDS(
                    COREWEBVIEW2_BROWSING_DATA_KINDS_ALL_SITE.0
                        | COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE.0,
                );
                profile.ClearBrowsingData(
                    kinds,
                    &ClearBrowsingDataCompletedHandler::create(Box::new(move |result| {
                        let _ = proxy.send_event(BrowserAction::SiteDataCleared(result.is_ok()));
                        Ok(())
                    })),
                )
            })
    };
    result.is_ok()
}

pub fn watch_shortcuts(
    view: &WebView,
    tab_id: &str,
    proxy: EventLoopProxy<BrowserAction>,
) -> windows::core::Result<()> {
    let controller = view.controller();
    let tab_id = tab_id.to_owned();
    unsafe {
        controller.add_AcceleratorKeyPressed(
            &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
                let mut key = 0;
                if args.KeyEventKind(&mut kind).is_err()
                    || args.VirtualKey(&mut key).is_err()
                    || (kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                        && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN)
                {
                    return Ok(());
                }
                let ctrl = GetKeyState(i32::from(VK_CONTROL.0)) < 0;
                let shift = GetKeyState(i32::from(VK_SHIFT.0)) < 0;
                let alt = GetKeyState(i32::from(VK_MENU.0)) < 0;
                if let Some(action) = nexora::shortcuts::resolve(key, ctrl, shift, alt) {
                    if matches!(action, "find" | "find_next" | "find_previous") {
                        return Ok(());
                    }
                    args.SetHandled(true)?;
                    let _ = proxy.send_event(BrowserAction::Shortcut {
                        tab_id: tab_id.clone(),
                        action: action.to_owned(),
                    });
                }
                Ok(())
            })),
            &mut Default::default(),
        )?;
    }
    Ok(())
}

pub fn hard_reload(view: &WebView) {
    if let Ok(core) = unsafe { view.controller().CoreWebView2() } {
        let _ = unsafe {
            core.CallDevToolsProtocolMethod(
                w!("Page.reload"),
                w!(r#"{"ignoreCache":true}"#),
                &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(()))),
            )
        };
    }
}

pub fn watch_fullscreen(view: &WebView, proxy: EventLoopProxy<BrowserAction>) {
    let Ok(core) = (unsafe { view.controller().CoreWebView2() }) else {
        return;
    };
    unsafe {
        let _ = core.add_ContainsFullScreenElementChanged(
            &ContainsFullScreenElementChangedEventHandler::create(Box::new(move |sender, _| {
                if let Some(core) = sender {
                    let mut full = BOOL::default();
                    if core.ContainsFullScreenElement(&mut full).is_ok() {
                        let _ =
                            proxy.send_event(BrowserAction::HtmlFullscreenChanged(full.as_bool()));
                    }
                }
                Ok(())
            })),
            &mut Default::default(),
        );
    }
}

pub fn read_document(
    view: &WebView,
    tab_id: &str,
    url: &str,
    proxy: EventLoopProxy<BrowserAction>,
) -> bool {
    let Ok(core) = (unsafe { view.controller().CoreWebView2() }) else {
        return false;
    };
    let next = core.clone();
    let id = tab_id.to_owned();
    let url = url.to_owned();
    let callback =
        CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |result, data| {
            let node = result
                .ok()
                .and_then(|_| serde_json::from_str::<serde_json::Value>(&data).ok())
                .and_then(|v| v["root"]["nodeId"].as_u64());
            let Some(node) = node else {
                let _ = proxy.send_event(BrowserAction::ReaderReady {
                    tab_id: id,
                    url,
                    article: None,
                });
                return Ok(());
            };
            let params: Vec<u16> = serde_json::json!({ "nodeId": node })
                .to_string()
                .encode_utf16()
                .chain(Some(0))
                .collect();
            let done_proxy = proxy.clone();
            let done_id = id.clone();
            let done_url = url.clone();
            let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(
                move |result, data| {
                    let article = result
                        .ok()
                        .and_then(|_| serde_json::from_str::<serde_json::Value>(&data).ok())
                        .and_then(|v| {
                            v["outerHTML"].as_str().and_then(|html| {
                                nexora::engine::NanoReader::extract(html, &done_url)
                            })
                        });
                    let _ = done_proxy.send_event(BrowserAction::ReaderReady {
                        tab_id: done_id,
                        url: done_url,
                        article,
                    });
                    Ok(())
                },
            ));
            if unsafe {
                next.CallDevToolsProtocolMethod(
                    w!("DOM.getOuterHTML"),
                    PCWSTR::from_raw(params.as_ptr()),
                    &handler,
                )
            }
            .is_err()
            {
                let _ = proxy.send_event(BrowserAction::ReaderReady {
                    tab_id: id,
                    url,
                    article: None,
                });
            }
            Ok(())
        }));
    unsafe {
        core.CallDevToolsProtocolMethod(w!("DOM.getDocument"), w!(r#"{"depth":0}"#), &callback)
            .is_ok()
    }
}

fn navigation_state(core: &ICoreWebView2) -> windows::core::Result<(String, bool, bool)> {
    unsafe {
        let mut source = PWSTR::null();
        let mut back = BOOL::default();
        let mut forward = BOOL::default();
        core.Source(&mut source)?;
        let source = CoTaskMemPWSTR::from(source).to_string();
        core.CanGoBack(&mut back)?;
        core.CanGoForward(&mut forward)?;
        Ok((source, back.as_bool(), forward.as_bool()))
    }
}

pub fn state(view: &WebView) -> Option<(String, bool, bool)> {
    let core = unsafe { view.controller().CoreWebView2() }.ok()?;
    navigation_state(&core).ok()
}

pub fn stop(view: &WebView) -> windows::core::Result<()> {
    unsafe { view.controller().CoreWebView2()?.Stop() }
}

pub fn watch_navigation(
    view: &WebView,
    tab_id: &str,
    proxy: EventLoopProxy<BrowserAction>,
    panel_open: Arc<AtomicBool>,
) -> windows::core::Result<()> {
    let core = unsafe { view.controller().CoreWebView2()? };
    let history_id = tab_id.to_owned();
    let history_proxy = proxy.clone();
    let source_id = tab_id.to_owned();
    let start_id = tab_id.to_owned();
    let end_id = start_id.clone();
    let start_proxy = proxy.clone();
    let end_proxy = proxy.clone();
    let focus_id = tab_id.to_owned();
    let focus_proxy = proxy.clone();
    let escape_id = tab_id.to_owned();
    let escape_proxy = proxy.clone();
    let controller = view.controller();
    unsafe {
        controller.add_GotFocus(
            &webview2_com::FocusChangedEventHandler::create(Box::new(move |_, _| {
                let _ = focus_proxy.send_event(BrowserAction::DismissPanel(focus_id.clone()));
                Ok(())
            })),
            &mut 0,
        )?;
        controller.add_AcceleratorKeyPressed(
            &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
                    let mut key = 0;
                    args.KeyEventKind(&mut kind)?;
                    args.VirtualKey(&mut key)?;
                    if kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                        && key == 0x1b
                        && panel_open.swap(false, Ordering::AcqRel)
                    {
                        args.SetHandled(true)?;
                        let _ =
                            escape_proxy.send_event(BrowserAction::DismissPanel(escape_id.clone()));
                    }
                }
                Ok(())
            })),
            &mut 0,
        )?;
        core.add_NavigationStarting(
            &webview2_com::NavigationStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut navigation = 0;
                    args.NavigationId(&mut navigation)?;
                    let _ = start_proxy.send_event(BrowserAction::LoadStarted {
                        tab_id: start_id.clone(),
                        navigation,
                    });
                }
                Ok(())
            })),
            &mut Default::default(),
        )?;
        core.add_NavigationCompleted(
            &webview2_com::NavigationCompletedEventHandler::create(Box::new(
                move |sender, args| {
                    if let Some(args) = args {
                        let mut navigation = 0;
                        args.NavigationId(&mut navigation)?;
                        let mut success = BOOL::default();
                        let url = if args.IsSuccess(&mut success).is_ok() && success.as_bool() {
                            sender
                                .and_then(|core| navigation_state(&core).ok())
                                .map(|state| state.0)
                        } else {
                            None
                        };
                        let _ = end_proxy.send_event(BrowserAction::LoadEnded {
                            tab_id: end_id.clone(),
                            navigation,
                            url,
                        });
                    }
                    Ok(())
                },
            )),
            &mut Default::default(),
        )?;
        core.add_HistoryChanged(
            &HistoryChangedEventHandler::create(Box::new(move |sender, _| {
                if let Some(core) = sender {
                    if let Ok((url, back, forward)) = navigation_state(&core) {
                        let _ = history_proxy.send_event(BrowserAction::NavigationState {
                            tab_id: history_id.clone(),
                            url,
                            back,
                            forward,
                        });
                    }
                }
                Ok(())
            })),
            &mut Default::default(),
        )?;
        core.add_SourceChanged(
            &SourceChangedEventHandler::create(Box::new(move |sender, _| {
                if let Some(core) = sender {
                    if let Ok((url, back, forward)) = navigation_state(&core) {
                        let _ = proxy.send_event(BrowserAction::NavigationState {
                            tab_id: source_id.clone(),
                            url,
                            back,
                            forward,
                        });
                    }
                }
                Ok(())
            })),
            &mut Default::default(),
        )?;
    }
    Ok(())
}

pub fn go(view: &WebView, forward: bool) {
    if let Ok(core) = unsafe { view.controller().CoreWebView2() } {
        let _ = unsafe {
            if forward {
                core.GoForward()
            } else {
                core.GoBack()
            }
        };
    }
}

pub fn reload(view: &WebView) {
    if let Ok(core) = unsafe { view.controller().CoreWebView2() } {
        let _ = unsafe { core.Reload() };
    }
}

fn send_audio(core: &ICoreWebView2_8, tab_id: &str, proxy: &EventLoopProxy<BrowserAction>) {
    let mut audible = BOOL::default();
    let mut muted = BOOL::default();
    unsafe {
        if core.IsDocumentPlayingAudio(&mut audible).is_ok() && core.IsMuted(&mut muted).is_ok() {
            let _ = proxy.send_event(BrowserAction::TabAudioChanged {
                tab_id: tab_id.to_owned(),
                audible: audible.as_bool(),
                muted: muted.as_bool(),
            });
        }
    }
}

pub fn watch_media(view: &WebView, tab_id: &str, proxy: EventLoopProxy<BrowserAction>) {
    let Ok(core) = (unsafe { view.controller().CoreWebView2() }) else {
        return;
    };
    if let Ok(audio) = core.cast::<ICoreWebView2_8>() {
        let audio_id = tab_id.to_owned();
        let audio_proxy = proxy.clone();
        let mute_id = tab_id.to_owned();
        let mute_proxy = proxy.clone();
        unsafe {
            let _ = audio.add_IsDocumentPlayingAudioChanged(
                &IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |sender, _| {
                    if let Some(core) = sender.and_then(|core| core.cast::<ICoreWebView2_8>().ok())
                    {
                        send_audio(&core, &audio_id, &audio_proxy);
                    }
                    Ok(())
                })),
                &mut Default::default(),
            );
            let _ = audio.add_IsMutedChanged(
                &IsMutedChangedEventHandler::create(Box::new(move |sender, _| {
                    if let Some(core) = sender.and_then(|core| core.cast::<ICoreWebView2_8>().ok())
                    {
                        send_audio(&core, &mute_id, &mute_proxy);
                    }
                    Ok(())
                })),
                &mut Default::default(),
            );
        }
        send_audio(&audio, tab_id, &proxy);
    }
    if let Ok(icons) = core.cast::<ICoreWebView2_15>() {
        let id = tab_id.to_owned();
        unsafe {
            let _ = icons.add_FaviconChanged(
                &FaviconChangedEventHandler::create(Box::new(move |sender, _| {
                    let Some(core) = sender else { return Ok(()) };
                    let Ok(icons) = core.cast::<ICoreWebView2_15>() else {
                        return Ok(());
                    };
                    let Ok((url, _, _)) = navigation_state(&core) else {
                        return Ok(());
                    };
                    let id = id.clone();
                    let proxy = proxy.clone();
                    let _ = icons.GetFavicon(
                        COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG,
                        &GetFaviconCompletedHandler::create(Box::new(move |result, stream| {
                            if result.is_ok() {
                                if let Some(stream) = stream {
                                    let mut data = vec![0u8; 262_144];
                                    let mut count = 0;
                                    let status = stream.Read(
                                        data.as_mut_ptr().cast(),
                                        data.len() as u32,
                                        Some(&mut count),
                                    );
                                    if status.is_ok()
                                        && count > 8
                                        && count < data.len() as u32
                                        && data.starts_with(b"\x89PNG\r\n\x1a\n")
                                    {
                                        data.truncate(count as usize);
                                        let _ =
                                            proxy.send_event(BrowserAction::TabFaviconChanged {
                                                tab_id: id.clone(),
                                                url: url.clone(),
                                                data: format!(
                                                    "data:image/png;base64,{}",
                                                    STANDARD.encode(data)
                                                ),
                                            });
                                    }
                                }
                            }
                            Ok(())
                        })),
                    );
                    Ok(())
                })),
                &mut Default::default(),
            );
        }
    }
}

pub fn set_muted(view: &WebView, muted: bool) {
    if let Ok(core) = unsafe { view.controller().CoreWebView2() } {
        if let Ok(audio) = core.cast::<ICoreWebView2_8>() {
            let _ = unsafe { audio.SetIsMuted(muted) };
        }
    }
}

pub fn watch_resources(
    view: &WebView,
    tab_id: &str,
    security: Arc<NexoraSecurityManager>,
    proxy: EventLoopProxy<BrowserAction>,
) -> windows::core::Result<()> {
    let core = unsafe { view.controller().CoreWebView2()? };
    let core2 = core.cast::<ICoreWebView2_2>()?;
    let environment = unsafe { core2.Environment()? };
    let id = tab_id.to_owned();
    unsafe {
        core.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |sender, args| {
                let (Some(sender), Some(args)) = (sender, args) else {
                    return Ok(());
                };
                let Ok(request) = args.Request() else {
                    return Ok(());
                };
                let mut uri = PWSTR::null();
                if request.Uri(&mut uri).is_err() {
                    return Ok(());
                }
                let uri = CoTaskMemPWSTR::from(uri).to_string();
                if nexora::navigation::is_web_url(&uri) {
                    if let Ok(headers) = request.Headers() {
                        let _ = headers.SetHeader(w!("DNT"), w!("1"));
                        let _ = headers.SetHeader(w!("Sec-GPC"), w!("1"));
                    }
                }
                if !security.shield.could_block(&uri) {
                    return Ok(());
                }
                let mut source = PWSTR::null();
                if sender.Source(&mut source).is_err() {
                    return Ok(());
                }
                let site = CoTaskMemPWSTR::from(source).to_string();
                if uri == site || !security.shield.should_block_for_site(&uri, &site) {
                    return Ok(());
                }
                let response = environment.CreateWebResourceResponse(
                    None::<&IStream>,
                    403,
                    w!("Blocked"),
                    w!("Content-Type: text/plain"),
                )?;
                args.SetResponse(&response)?;
                let _ = proxy.send_event(BrowserAction::ResourceBlocked(id.clone()));
                Ok(())
            })),
            &mut Default::default(),
        )?;
        core.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
    }
    Ok(())
}

struct PendingPermission {
    id: String,
    origin: String,
    kind: PermissionKind,
    args: ICoreWebView2PermissionRequestedEventArgs,
    deferral: ICoreWebView2Deferral,
}

thread_local! {
    static PENDING_PERMISSIONS: RefCell<Vec<PendingPermission>> = const { RefCell::new(Vec::new()) };
}

fn permission_kind(kind: COREWEBVIEW2_PERMISSION_KIND) -> Option<PermissionKind> {
    match kind {
        COREWEBVIEW2_PERMISSION_KIND_CAMERA => Some(PermissionKind::Camera),
        COREWEBVIEW2_PERMISSION_KIND_MICROPHONE => Some(PermissionKind::Microphone),
        COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION => Some(PermissionKind::Geolocation),
        COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS => Some(PermissionKind::Notifications),
        COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ => Some(PermissionKind::ClipboardRead),
        _ => None,
    }
}

fn take_permission(id: &str) -> Option<PendingPermission> {
    PENDING_PERMISSIONS.with(|pending| {
        let mut pending = pending.borrow_mut();
        let index = pending.iter().position(|request| request.id == id)?;
        Some(pending.remove(index))
    })
}

pub fn deny_all_permissions() {
    let remaining = PENDING_PERMISSIONS.with(|pending| std::mem::take(&mut *pending.borrow_mut()));
    for request in remaining {
        unsafe {
            let _ = request.args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
            let _ = request.deferral.Complete();
        }
    }
}

pub fn watch_popups(view: &WebView, requests: PopupRequests) -> windows::core::Result<()> {
    let core = unsafe { view.controller().CoreWebView2()? };
    let mut token = 0i64;
    unsafe {
        core.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut uri = PWSTR::null();
                if args.Uri(&mut uri).is_err() {
                    return Ok(());
                }
                let url = CoTaskMemPWSTR::from(uri).to_string();
                let mut initiated = BOOL::default();
                let allowed = args.IsUserInitiated(&mut initiated).is_ok() && initiated.as_bool();
                let mut requests = requests.lock();
                let queued = requests.values().map(VecDeque::len).sum::<usize>();
                if queued >= 128 {
                    requests.clear();
                    requests.insert(url, VecDeque::from([false]));
                    return Ok(());
                }
                requests.entry(url).or_default().push_back(allowed);
                Ok(())
            })),
            &mut token,
        )?;
    }
    Ok(())
}

pub fn watch_permissions(
    view: &WebView,
    security: Arc<NexoraSecurityManager>,
    db: Arc<NexoraDatabase>,
    proxy: EventLoopProxy<BrowserAction>,
) -> windows::core::Result<()> {
    let controller = view.controller();
    let core = unsafe { controller.CoreWebView2()? };
    unsafe {
        core.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let deny = || args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
                let Ok(options) = args.cast::<ICoreWebView2PermissionRequestedEventArgs3>() else {
                    return deny();
                };
                if options.SetSavesInProfile(false).is_err() {
                    return deny();
                }
                let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
                let mut uri = PWSTR::null();
                if args.PermissionKind(&mut kind).is_err() || args.Uri(&mut uri).is_err() {
                    return deny();
                }
                let uri = CoTaskMemPWSTR::from(uri).to_string();
                let (Some(kind), Some(origin)) = (
                    permission_kind(kind),
                    nexora::security::PermissionFirewall::origin(&uri),
                ) else {
                    return deny();
                };
                match security.permissions.state(&db, &origin, kind) {
                    Some(PermissionState::Allow) => {
                        return args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW);
                    }
                    Some(PermissionState::Deny) | None => return deny(),
                    Some(PermissionState::Prompt) => {}
                }
                let mut initiated = BOOL::default();
                if args.IsUserInitiated(&mut initiated).is_err() || !initiated.as_bool() {
                    return deny();
                }
                let Ok(deferral) = args.GetDeferral() else {
                    return deny();
                };
                let id = uuid::Uuid::new_v4().to_string();
                PENDING_PERMISSIONS.with(|pending| {
                    pending.borrow_mut().push(PendingPermission {
                        id: id.clone(),
                        origin: origin.clone(),
                        kind,
                        args: args.clone(),
                        deferral: deferral.clone(),
                    });
                });
                if proxy
                    .send_event(BrowserAction::PermissionRequest {
                        id: id.clone(),
                        origin,
                        kind,
                    })
                    .is_err()
                {
                    take_permission(&id);
                    let _ = deny();
                    return deferral.Complete();
                }
                Ok(())
            })),
            &mut Default::default(),
        )?;
    }
    Ok(())
}

pub fn answer_permission_choice(
    id: &str,
    allow: bool,
    remember: bool,
    security: &NexoraSecurityManager,
    db: &NexoraDatabase,
) {
    let Some(request) = take_permission(id) else {
        return;
    };
    let state = if allow {
        PermissionState::Allow
    } else {
        PermissionState::Deny
    };
    let saved = if remember {
        security
            .permissions
            .set(db, &request.origin, request.kind, state)
            .unwrap_or(false)
    } else {
        true
    };
    unsafe {
        let _ = request.args.SetState(if allow && saved {
            COREWEBVIEW2_PERMISSION_STATE_ALLOW
        } else {
            COREWEBVIEW2_PERMISSION_STATE_DENY
        });
        let _ = request.deferral.Complete();
    }
}

pub fn suspend(view: &WebView, tab_id: &str, proxy: EventLoopProxy<BrowserAction>) -> bool {
    let core =
        unsafe { view.controller().CoreWebView2() }.and_then(|core| core.cast::<ICoreWebView2_3>());
    let id = tab_id.to_owned();
    core.and_then(|core| unsafe {
        core.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(
            move |result, success| {
                let _ = proxy.send_event(BrowserAction::TabSuspended {
                    tab_id: id.clone(),
                    suspended: result.is_ok() && success,
                });
                Ok(())
            },
        )))
    })
    .is_ok()
}

pub fn resume(view: &WebView) {
    if let Ok(core) =
        unsafe { view.controller().CoreWebView2() }.and_then(|core| core.cast::<ICoreWebView2_3>())
    {
        let _ = unsafe { core.Resume() };
    }
}
