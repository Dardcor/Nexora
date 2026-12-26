use std::path::PathBuf;

#[cfg(target_os = "windows")]
fn win_dialog(folder: bool, title: &str) -> Option<PathBuf> {
    use windows::{
        core::PCWSTR,
        Win32::{
            Foundation::HWND,
            System::Com::{
                CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
            },
            UI::Shell::{
                FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR,
                FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
            },
        },
    };
    unsafe {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let needs_uninit = init.is_ok();
        let result = (|| -> windows::core::Result<Option<PathBuf>> {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            let mut options = dialog.GetOptions()?;
            options |= FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR;
            if folder {
                options |= FOS_PICKFOLDERS;
            }
            dialog.SetOptions(options)?;
            let title_w: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
            dialog.SetTitle(PCWSTR::from_raw(title_w.as_ptr()))?;
            if dialog.Show(HWND::default()).is_err() {
                return Ok(None);
            }
            let item = dialog.GetResult()?;
            let raw = item.GetDisplayName(SIGDN_FILESYSPATH)?;
            let out = if raw.is_null() {
                None
            } else {
                let mut len = 0usize;
                while *raw.0.add(len) != 0 {
                    len += 1;
                }
                let text = String::from_utf16_lossy(std::slice::from_raw_parts(raw.0, len));
                CoTaskMemFree(Some(raw.0.cast()));
                Some(PathBuf::from(text))
            };
            Ok(out)
        })();
        if needs_uninit {
            CoUninitialize();
        }
        result.ok().flatten()
    }
}

#[cfg(target_os = "macos")]
fn mac_dialog(folder: bool, title: &str) -> Option<PathBuf> {
    let script = if folder {
        format!(
            "POSIX path of (choose folder with prompt \"{}\")",
            title.replace('"', "")
        )
    } else {
        format!(
            "POSIX path of (choose file with prompt \"{}\")",
            title.replace('"', "")
        )
    };
    let output = std::process::Command::new("osascript")
        .args(["-e", &script])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| PathBuf::from(String::from_utf8_lossy(&output.stdout).trim()))
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn linux_dialog(folder: bool, title: &str) -> Option<PathBuf> {
    let mut args = vec!["--file-selection", "--title", title];
    if folder {
        args.push("--directory");
    }
    let output = std::process::Command::new("zenity")
        .args(args)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| PathBuf::from(String::from_utf8_lossy(&output.stdout).trim()))
}

pub fn pick_file(title: &str) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        win_dialog(false, title)
    }
    #[cfg(target_os = "macos")]
    {
        mac_dialog(false, title)
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        linux_dialog(false, title)
    }
}

pub fn pick_folder(title: &str) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        win_dialog(true, title)
    }
    #[cfg(target_os = "macos")]
    {
        mac_dialog(true, title)
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        linux_dialog(true, title)
    }
}
