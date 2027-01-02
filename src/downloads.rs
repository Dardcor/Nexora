use nexora::vault::NexoraDatabase;
use std::path::{Path, PathBuf};
#[cfg(any(target_os = "windows", test))]
use url::Url;

const EXECUTABLE_EXTENSIONS: &[&str] = &[
    "app", "appx", "bat", "cmd", "command", "com", "cpl", "deb", "desktop", "dll", "dmg", "exe",
    "hta", "jar", "js", "jse", "lnk", "msi", "msp", "msix", "pkg", "pif", "ps1", "psm1", "reg",
    "rpm", "run", "scr", "sh", "sys", "vbe", "vbs", "wsf", "wsh",
];

pub fn is_potentially_executable(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            EXECUTABLE_EXTENSIONS
                .iter()
                .any(|candidate| extension.eq_ignore_ascii_case(candidate))
        })
}

#[cfg(any(target_os = "windows", test))]
pub fn zone_identifier_contents(download_url: &str, source_page: &str) -> String {
    let mut contents = String::from("[ZoneTransfer]\r\nZoneId=3\r\n");
    if let Some(origin) = web_origin(download_url, true) {
        contents.push_str(&format!("HostUrl={origin}\r\n"));
    }
    if let Some(origin) = web_origin(source_page, false) {
        contents.push_str(&format!("ReferrerUrl={origin}\r\n"));
    }
    contents
}

#[cfg(any(target_os = "windows", test))]
fn web_origin(value: &str, allow_blob: bool) -> Option<String> {
    let url = Url::parse(value).ok()?;
    if !matches!(url.scheme(), "http" | "https") && !(allow_blob && url.scheme() == "blob") {
        return None;
    }
    let origin = url.origin().ascii_serialization();
    (origin != "null").then_some(origin)
}

#[cfg(target_os = "windows")]
pub fn mark_of_the_web(path: &Path, download_url: &str, source_page: &str) -> std::io::Result<()> {
    use std::io::Write;

    let mut stream_path = path.as_os_str().to_owned();
    stream_path.push(":Zone.Identifier");
    let mut stream = std::fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(stream_path)?;
    stream.write_all(zone_identifier_contents(download_url, source_page).as_bytes())
}

pub fn download_dir(db: &NexoraDatabase) -> PathBuf {
    let configured = PathBuf::from(db.get_setting("download_directory", ""));
    if configured.is_absolute() && configured.is_dir() {
        return configured;
    }
    nexora::vault::storage::default_downloads_dir()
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

pub fn reveal_in_folder(path: &Path) {
    #[cfg(target_os = "windows")]
    {
        if path.exists() {
            let _ = std::process::Command::new("explorer.exe")
                .arg(format!("/select,{}", path.display()))
                .spawn();
        } else if let Some(parent) = path.parent() {
            open_in_os(parent);
        }
    }
    #[cfg(target_os = "macos")]
    {
        if path.exists() {
            let _ = std::process::Command::new("open")
                .args(["-R"])
                .arg(path)
                .spawn();
        } else if let Some(parent) = path.parent() {
            open_in_os(parent);
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Some(parent) = path.parent() {
            open_in_os(parent);
        }
    }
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

#[cfg(test)]
mod tests {
    use super::is_potentially_executable;
    use std::path::Path;

    #[test]
    fn executable_download_extensions_are_detected_case_insensitively() {
        for path in [
            "setup.exe",
            "Installer.MSI",
            "run.sh",
            "tool.PS1",
            "script.Js",
        ] {
            assert!(is_potentially_executable(Path::new(path)));
        }
        for path in ["photo.png", "document.pdf", "archive.zip"] {
            assert!(!is_potentially_executable(Path::new(path)));
        }
    }

    #[test]
    fn zone_identifier_records_internet_origin_without_line_injection() {
        let contents = super::zone_identifier_contents(
            "https://files.example/download.exe",
            "https://example.org/downloads",
        );
        assert_eq!(
            contents,
            "[ZoneTransfer]\r\nZoneId=3\r\nHostUrl=https://files.example\r\nReferrerUrl=https://example.org\r\n"
        );
        let injected = super::zone_identifier_contents(
            "https://files.example/download.exe?token=secret%0D%0AZoneId%3D0",
            "https://example.org/",
        );
        assert!(injected.contains("ZoneId=3\r\n"));
        assert!(!injected.lines().any(|line| line == "ZoneId=0"));
        assert!(!injected.contains("secret"));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn mark_of_the_web_writes_a_windows_zone_stream() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("download.exe");
        std::fs::write(&path, b"payload").unwrap();
        super::mark_of_the_web(
            &path,
            "https://files.example/download.exe",
            "https://example.org/downloads",
        )
        .unwrap();
        let mut stream_path = path.as_os_str().to_owned();
        stream_path.push(":Zone.Identifier");
        let contents = std::fs::read_to_string(stream_path).unwrap();
        assert!(contents.contains("ZoneId=3\r\n"));
        assert!(contents.contains("HostUrl=https://files.example\r\n"));
        assert!(contents.contains("ReferrerUrl=https://example.org\r\n"));
        std::fs::remove_dir_all(directory).unwrap();
    }
}
