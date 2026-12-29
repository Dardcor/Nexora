#[cfg(not(target_os = "macos"))]
use directories::ProjectDirs;
use directories::UserDirs;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(target_os = "windows")]
use parking_lot::Mutex;
#[cfg(target_os = "windows")]
use std::time::{Duration, Instant};
#[cfg(target_os = "windows")]
use std::{
    collections::HashMap,
    fs::{File, OpenOptions},
    sync::OnceLock,
};

pub const APP_QUALIFIER: &str = "com";
pub const APP_ORGANIZATION: &str = "Dardcor";
pub const APP_NAME: &str = "Nexora";
pub const MACOS_BUNDLE_ID: &str = "com.dardcor.nexora";

#[cfg(target_os = "windows")]
static PRIVATE_WEBVIEW_LOCKS: OnceLock<Mutex<HashMap<PathBuf, File>>> = OnceLock::new();

#[cfg(target_os = "windows")]
fn private_webview_locks() -> &'static Mutex<HashMap<PathBuf, File>> {
    PRIVATE_WEBVIEW_LOCKS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn portable_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    if dir.join("portable.flag").is_file() {
        Some(dir.join("NexoraData"))
    } else {
        None
    }
}

#[cfg(not(target_os = "macos"))]
fn project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from(APP_QUALIFIER, APP_ORGANIZATION, APP_NAME)
}

#[cfg(target_os = "macos")]
fn resolve_macos_data_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let base = directories::BaseDirs::new()
        .ok_or("Cannot determine user application directory")?
        .data_dir()
        .to_path_buf();
    let target = base.join(MACOS_BUNDLE_ID);
    let legacy = base.join("com.Dardcor.Nexora");
    if !target.join("nexora.db").is_file() && legacy.join("nexora.db").is_file() {
        let _ = ensure_private_dir(&target);
        for name in ["nexora.db", "nexora.db-wal", "nexora.db-shm"] {
            let from = legacy.join(name);
            let to = target.join(name);
            if from.is_file() && !to.exists() {
                let _ = fs::copy(&from, &to);
                harden_private_file(&to);
            }
        }
    }
    Ok(target)
}

pub fn data_dir(custom_dir: Option<PathBuf>) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if let Some(dir) = custom_dir {
        return Ok(dir);
    }
    if let Some(root) = portable_root() {
        return Ok(root.join("User Data"));
    }
    #[cfg(target_os = "macos")]
    {
        resolve_macos_data_dir()
    }
    #[cfg(not(target_os = "macos"))]
    {
        Ok(project_dirs()
            .ok_or("Cannot determine user application directory")?
            .data_local_dir()
            .to_path_buf())
    }
}

pub fn cache_dir(custom_data_dir: Option<&Path>) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if let Some(dir) = custom_data_dir {
        return Ok(dir.join("cache"));
    }
    if let Some(root) = portable_root() {
        return Ok(root.join("Cache"));
    }
    #[cfg(target_os = "macos")]
    {
        let base = directories::BaseDirs::new()
            .ok_or("Cannot determine user cache directory")?
            .cache_dir()
            .to_path_buf();
        Ok(base.join(MACOS_BUNDLE_ID))
    }
    #[cfg(not(target_os = "macos"))]
    {
        Ok(project_dirs()
            .ok_or("Cannot determine user cache directory")?
            .cache_dir()
            .to_path_buf())
    }
}

pub fn profile_sites_dir(db_path: &Path, profile_id: &str) -> Option<PathBuf> {
    let dir = db_path.parent()?;
    let digest = Sha256::digest(profile_id.as_bytes());
    let digest = digest
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    Some(dir.join("sites").join(digest))
}

pub fn default_downloads_dir() -> PathBuf {
    if let Some(user_dirs) = UserDirs::new() {
        if let Some(downloads) = user_dirs.download_dir() {
            if downloads.is_dir() {
                return downloads.to_path_buf();
            }
        }
        let home_downloads = user_dirs.home_dir().join("Downloads");
        if home_downloads.is_dir() {
            return home_downloads;
        }
        return user_dirs.home_dir().to_path_buf();
    }
    std::env::temp_dir()
}

pub fn ensure_private_dir(path: &Path) -> std::io::Result<()> {
    fs::create_dir_all(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

pub fn harden_private_file(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if path.is_file() {
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
        }
    }
    #[cfg(not(unix))]
    let _ = path;
}

#[cfg(target_os = "windows")]
pub fn private_webview_root() -> PathBuf {
    std::env::temp_dir().join("Nexora").join("WebView2")
}

#[cfg(target_os = "windows")]
pub fn private_webview_data_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let path = private_webview_root().join(format!("private-{}", uuid::Uuid::new_v4()));
    ensure_private_dir(&path)?;
    use std::os::windows::fs::OpenOptionsExt;
    let lock = OpenOptions::new()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .open(path.join(".active"))?;
    private_webview_locks().lock().insert(path.clone(), lock);
    Ok(path)
}

#[cfg(target_os = "windows")]
pub fn cleanup_private_webview_data_dir(path: &Path) -> bool {
    drop(private_webview_locks().lock().remove(path));
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match fs::remove_dir_all(path) {
            Ok(()) => return true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return true,
            Err(_) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(100)),
            Err(_) => return false,
        }
    }
}

#[cfg(target_os = "windows")]
pub fn cleanup_stale_private_dirs() {
    let root = private_webview_root();
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    let cutoff = std::time::SystemTime::now()
        .checked_sub(Duration::from_secs(6 * 3600))
        .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if !name.starts_with("private-") {
            continue;
        }
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let is_old = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .is_ok_and(|modified| modified < cutoff);
        if is_old {
            let lock_path = path.join(".active");
            use std::os::windows::fs::OpenOptionsExt;
            match OpenOptions::new()
                .read(true)
                .write(true)
                .share_mode(0)
                .open(lock_path)
            {
                Ok(lock) => {
                    drop(lock);
                    let _ = fs::remove_dir_all(path);
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    let _ = fs::remove_dir_all(path);
                }
                Err(_) => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_data_dir_overrides_platform_default() {
        let custom = PathBuf::from("nexora-custom-storage-test");
        assert_eq!(data_dir(Some(custom.clone())).unwrap(), custom);
        assert_eq!(cache_dir(Some(&custom)).unwrap(), custom.join("cache"));
    }

    #[test]
    fn profile_sites_dir_is_deterministic_and_isolated() {
        let db = Path::new("/tmp/nexora/nexora.db");
        let a = profile_sites_dir(db, "prof-a").unwrap();
        let b = profile_sites_dir(db, "prof-b").unwrap();
        assert_ne!(a, b);
        assert_eq!(a, profile_sites_dir(db, "prof-a").unwrap());
        assert!(a.starts_with("/tmp/nexora/sites"));
    }

    #[test]
    fn default_downloads_dir_returns_existing_or_home_path() {
        let path = default_downloads_dir();
        assert!(!path.as_os_str().is_empty());
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn private_webview_directory_keeps_an_exclusive_lock_until_cleanup() {
        use std::os::windows::fs::OpenOptionsExt;

        let path = private_webview_data_dir().unwrap();
        let blocked = OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(path.join(".active"))
            .is_err();
        let cleaned = cleanup_private_webview_data_dir(&path);
        assert!(blocked);
        assert!(cleaned);
        assert!(!path.exists());
    }
}
