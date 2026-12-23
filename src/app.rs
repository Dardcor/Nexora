use crate::security::NexoraSecurityManager;
use crate::vault::NexoraDatabase;
use std::sync::Arc;

pub struct NexoraApp {
    pub security: Arc<NexoraSecurityManager>,
    pub db: Arc<NexoraDatabase>,
}

impl NexoraApp {
    pub fn new_with_mode(incognito: bool) -> Result<Self, Box<dyn std::error::Error>> {
        Self::new_with_data_dir(incognito, None)
    }

    pub fn new_with_data_dir(
        incognito: bool,
        data_dir: Option<std::path::PathBuf>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::new_for_profile(incognito, data_dir, None)
    }

    pub fn new_for_profile(
        incognito: bool,
        data_dir: Option<std::path::PathBuf>,
        profile: Option<&str>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let db = if incognito {
            NexoraDatabase::private_with_settings_for_profile(data_dir, profile)?
        } else {
            let db = NexoraDatabase::init(data_dir)?;
            if let Some(profile) = profile {
                db.select_session_profile(profile)?;
            }
            db
        };
        let security = NexoraSecurityManager::new();
        security
            .shield
            .set_enabled(db.get_setting("shield_enabled", "true") == "true");
        let exceptions = db.get_setting("shield_exceptions", "[]");
        if let Ok(origins) = serde_json::from_str::<Vec<String>>(&exceptions) {
            for origin in origins {
                security.shield.set_site_enabled(&origin, false);
            }
        }
        Ok(Self {
            security: Arc::new(security),
            db: Arc::new(db),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requesting_navigation_does_not_create_a_visit() {
        let app = NexoraApp::new_with_mode(true).unwrap();
        let url = "https://example.org/pending";
        assert_eq!(
            app.security.inspect_and_filter_url(url).as_deref(),
            Some(url)
        );
        assert!(app.db.query_history("", 10).unwrap().is_empty());
        assert_eq!(app.db.db_path, std::path::Path::new(":memory:"));
    }

    #[test]
    fn private_mode_copies_settings_without_persisting_changes() {
        let dir = std::env::temp_dir().join(format!("nexora-test-{}", uuid::Uuid::new_v4()));
        {
            let db = NexoraDatabase::init(Some(dir.clone())).unwrap();
            db.set_setting("search_engine", "brave").unwrap();
            db.set_setting("accent", "teal").unwrap();
            db.set_setting("shield_exceptions", r#"["https://example.org"]"#)
                .unwrap();
            db.set_setting("online_suggestions", "true").unwrap();
            db.add_bookmark("https://example.org/", "Example", "Local")
                .unwrap();
        }
        {
            let private = NexoraApp::new_with_data_dir(true, Some(dir.clone())).unwrap();
            assert_eq!(private.db.get_setting("search_engine", "google"), "brave");
            assert_eq!(private.db.get_setting("accent", "blue"), "teal");
            assert!(!private.security.shield.site_enabled("https://example.org/"));
            assert_eq!(
                private.db.get_setting("online_suggestions", "false"),
                "false"
            );
            assert!(private.db.get_bookmarks().unwrap().is_empty());
            private.db.set_setting("search_engine", "bing").unwrap();
        }
        {
            let db = NexoraDatabase::init(Some(dir.clone())).unwrap();
            assert_eq!(db.get_setting("search_engine", "google"), "brave");
        }
        std::fs::remove_file(dir.join("nexora.db")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn private_windows_copy_the_requested_profile_settings() {
        let dir = std::env::temp_dir().join(format!("nexora-test-{}", uuid::Uuid::new_v4()));
        {
            let db = NexoraDatabase::init(Some(dir.clone())).unwrap();
            db.set_setting("theme", "light").unwrap();
            let other = db.add_profile("Other", "", "", "blue").unwrap();
            db.select_session_profile(&other.id).unwrap();
            db.set_setting("theme", "dark").unwrap();
            let private =
                NexoraApp::new_for_profile(true, Some(dir.clone()), Some(&other.id)).unwrap();
            assert_eq!(private.db.get_setting("theme", "system"), "dark");
            assert!(NexoraApp::new_for_profile(true, Some(dir.clone()), Some("missing")).is_err());
        }
        std::fs::remove_file(dir.join("nexora.db")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
