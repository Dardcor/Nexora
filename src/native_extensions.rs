use crate::commands::{BrowserAction, ExtensionInfo};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use tao::event_loop::EventLoopProxy;
use webview2_com::{
    BrowserExtensionEnableCompletedHandler, BrowserExtensionRemoveCompletedHandler, CoTaskMemPWSTR,
    Microsoft::Web::WebView2::Win32::{
        ICoreWebView2BrowserExtension, ICoreWebView2BrowserExtensionList, ICoreWebView2Profile7,
        ICoreWebView2_13,
    },
    ProfileAddBrowserExtensionCompletedHandler, ProfileGetBrowserExtensionsCompletedHandler,
};
use windows::{
    core::{Interface, PCWSTR, PWSTR},
    Win32::Foundation::BOOL,
};
use wry::{WebView, WebViewExtWindows};

fn profile(view: &WebView) -> windows::core::Result<ICoreWebView2Profile7> {
    unsafe {
        view.controller()
            .CoreWebView2()?
            .cast::<ICoreWebView2_13>()?
            .Profile()?
            .cast::<ICoreWebView2Profile7>()
    }
}

fn describe(extension: &ICoreWebView2BrowserExtension) -> windows::core::Result<ExtensionInfo> {
    unsafe {
        let mut id = PWSTR::null();
        extension.Id(&mut id)?;
        let id = CoTaskMemPWSTR::from(id).to_string();
        let mut name = PWSTR::null();
        extension.Name(&mut name)?;
        let name = CoTaskMemPWSTR::from(name).to_string();
        let mut enabled = BOOL::default();
        extension.IsEnabled(&mut enabled)?;
        Ok(ExtensionInfo {
            id,
            name,
            enabled: enabled.as_bool(),
        })
    }
}

fn entries(list: &ICoreWebView2BrowserExtensionList) -> windows::core::Result<Vec<ExtensionInfo>> {
    unsafe {
        let mut count = 0;
        list.Count(&mut count)?;
        (0..count)
            .map(|index| describe(&list.GetValueAtIndex(index)?))
            .collect()
    }
}

pub fn list(view: &WebView, proxy: EventLoopProxy<BrowserAction>) -> windows::core::Result<()> {
    let profile = profile(view)?;
    unsafe {
        profile.GetBrowserExtensions(&ProfileGetBrowserExtensionsCompletedHandler::create(
            Box::new(move |result, list| {
                let items = result
                    .and_then(|_| list.ok_or_else(windows::core::Error::from_win32))
                    .and_then(|list| entries(&list))
                    .map_err(|_| "Could not read extensions from WebView2.".to_owned());
                let _ = proxy.send_event(BrowserAction::ExtensionsListed(items));
                Ok(())
            }),
        ))
    }
}

pub fn install(
    view: &WebView,
    path: &str,
    proxy: EventLoopProxy<BrowserAction>,
) -> Result<(), String> {
    let path = Path::new(path);
    if !path.is_absolute() || !path.join("manifest.json").is_file() {
        return Err("Choose an absolute folder containing manifest.json.".into());
    }
    let path: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let profile =
        profile(view).map_err(|_| "This WebView2 runtime does not support extensions.")?;
    unsafe {
        profile.AddBrowserExtension(
            PCWSTR::from_raw(path.as_ptr()),
            &ProfileAddBrowserExtensionCompletedHandler::create(Box::new(
                move |result, extension| {
                    let result = result
                        .and_then(|_| {
                            extension
                                .map(|_| ())
                                .ok_or_else(windows::core::Error::from_win32)
                        })
                        .map_err(|_| "WebView2 could not install this extension.".to_owned());
                    let _ = proxy.send_event(BrowserAction::ExtensionChanged(result));
                    Ok(())
                },
            )),
        )
    }
    .map_err(|_| "WebView2 could not start installation.".into())
}

pub fn change(
    view: &WebView,
    id: String,
    enabled: Option<bool>,
    proxy: EventLoopProxy<BrowserAction>,
) -> windows::core::Result<()> {
    let profile = profile(view)?;
    unsafe {
        profile.GetBrowserExtensions(&ProfileGetBrowserExtensionsCompletedHandler::create(
            Box::new(move |result, list| {
                let started = result.and_then(|_| {
                    let list = list.ok_or_else(windows::core::Error::from_win32)?;
                    let mut count = 0;
                    list.Count(&mut count)?;
                    for index in 0..count {
                        let extension = list.GetValueAtIndex(index)?;
                        if describe(&extension)?.id != id {
                            continue;
                        }
                        let done = proxy.clone();
                        return if let Some(enabled) = enabled {
                            extension.Enable(
                                BOOL::from(enabled),
                                &BrowserExtensionEnableCompletedHandler::create(Box::new(
                                    move |result| {
                                        let _ = done.send_event(BrowserAction::ExtensionChanged(
                                            result.map_err(|_| {
                                                "Could not change the extension.".into()
                                            }),
                                        ));
                                        Ok(())
                                    },
                                )),
                            )
                        } else {
                            extension.Remove(&BrowserExtensionRemoveCompletedHandler::create(
                                Box::new(move |result| {
                                    let _ = done.send_event(BrowserAction::ExtensionChanged(
                                        result
                                            .map_err(|_| "Could not remove the extension.".into()),
                                    ));
                                    Ok(())
                                }),
                            ))
                        };
                    }
                    Err(windows::core::Error::from_win32())
                });
                if started.is_err() {
                    let _ = proxy.send_event(BrowserAction::ExtensionChanged(Err(
                        "Could not find or change the extension.".into(),
                    )));
                }
                Ok(())
            }),
        ))
    }
}
