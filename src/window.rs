#[cfg(target_os = "windows")]
pub fn set_app_user_model_id() {
    use windows::core::w;
    use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    let _ = unsafe { SetCurrentProcessExplicitAppUserModelID(w!("Dardcor.Nexora.Browser")) };
}

pub fn spawn_new_window(private: bool, profile: Option<&str>) -> bool {
    spawn_browser_process(
        Some(if private {
            "--incognito"
        } else {
            "--new-window"
        }),
        profile,
    )
}

pub fn spawn_new_window_with_url(private: bool, profile: Option<&str>, url: &str) -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let mut command = std::process::Command::new(exe);
    command.arg(if private {
        "--incognito"
    } else {
        "--new-window"
    });
    if let Some(profile) = profile {
        command.arg("--profile").arg(profile);
    }
    command.arg(url);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    command.spawn().is_ok()
}

pub fn spawn_browser_process(mode: Option<&str>, profile: Option<&str>) -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let mut command = std::process::Command::new(exe);
    if let Some(mode) = mode {
        command.arg(mode);
    }
    if let Some(profile) = profile {
        command.arg("--profile").arg(profile);
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    command.spawn().is_ok()
}
