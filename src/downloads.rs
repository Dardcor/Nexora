use nexora::vault::NexoraDatabase;
use std::path::{Path, PathBuf};

pub fn download_dir(db: &NexoraDatabase) -> PathBuf {
    let configured = PathBuf::from(db.get_setting("download_directory", ""));
    if configured.is_absolute() && configured.is_dir() {
        return configured;
    }
    directories::UserDirs::new()
        .and_then(|u| u.download_dir().map(Path::to_path_buf))
        .unwrap_or_else(std::env::temp_dir)
}

pub fn unique_download(directory: &Path, name: &str) -> PathBuf {
    let name = Path::new(name)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("download");
    let file = directory.join(name);
    if !file.exists() {
        return file;
    }
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    let suffix = file
        .extension()
        .map(|ext| format!(".{}", ext.to_string_lossy()))
        .unwrap_or_default();
    for n in 1..=1000 {
        let candidate = directory.join(format!("{stem} ({n}){suffix}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    directory.join(format!("{}-{name}", uuid::Uuid::new_v4()))
}

pub fn open_download(path: &Path, db: &NexoraDatabase) {
    let known = db
        .get_downloads()
        .unwrap_or_default()
        .iter()
        .any(|item| Path::new(&item.target_path) == path && item.status == "completed");
    if !known || !path.is_file() {
        return;
    }
    open_in_os(path);
}

pub fn open_in_os(path: &Path) {
    #[cfg(target_os = "windows")]
    let command = "explorer.exe";
    #[cfg(target_os = "macos")]
    let command = "open";
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let command = "xdg-open";
    let _ = std::process::Command::new(command).arg(path).spawn();
}
