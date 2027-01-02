use crate::vault::NexoraDatabase;
use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionState {
    Prompt,
    Allow,
    Deny,
}

impl PermissionState {
    fn as_setting(self) -> &'static str {
        match self {
            Self::Prompt => "prompt",
            Self::Allow => "allow",
            Self::Deny => "deny",
        }
    }

    fn from_setting(value: &str) -> Self {
        match value {
            "allow" => Self::Allow,
            "deny" => Self::Deny,
            _ => Self::Prompt,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionKind {
    Camera,
    Microphone,
    Geolocation,
    Notifications,
    ClipboardRead,
}

#[derive(Debug, Serialize)]
pub struct PermissionException {
    pub origin: String,
    pub kind: PermissionKind,
    pub state: PermissionState,
}

impl PermissionKind {
    pub const ALL: [Self; 5] = [
        Self::Camera,
        Self::Microphone,
        Self::Geolocation,
        Self::Notifications,
        Self::ClipboardRead,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Camera => "camera",
            Self::Microphone => "microphone",
            Self::Geolocation => "geolocation",
            Self::Notifications => "notifications",
            Self::ClipboardRead => "clipboard_read",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Camera => "camera",
            Self::Microphone => "microphone",
            Self::Geolocation => "location",
            Self::Notifications => "notifications",
            Self::ClipboardRead => "clipboard",
        }
    }
}

#[derive(Default)]
pub struct PermissionFirewall;

impl PermissionFirewall {
    pub fn new() -> Self {
        Self
    }

    pub fn origin(uri: &str) -> Option<String> {
        let url = Url::parse(uri).ok()?;
        if !matches!(url.scheme(), "http" | "https") || !url.has_host() {
            return None;
        }
        Some(url.origin().ascii_serialization())
    }

    fn key(origin: &str, kind: PermissionKind) -> String {
        format!("permission:{}:{origin}", kind.name())
    }

    fn default_key(kind: PermissionKind) -> String {
        format!("permission_default:{}", kind.name())
    }

    pub fn default_state(&self, db: &NexoraDatabase, kind: PermissionKind) -> PermissionState {
        PermissionState::from_setting(&db.get_setting(&Self::default_key(kind), "prompt"))
    }

    pub fn set_default(
        &self,
        db: &NexoraDatabase,
        kind: PermissionKind,
        state: PermissionState,
    ) -> rusqlite::Result<bool> {
        if state == PermissionState::Allow {
            return Ok(false);
        }
        db.set_setting(&Self::default_key(kind), state.as_setting())?;
        Ok(true)
    }

    pub fn reset(
        &self,
        db: &NexoraDatabase,
        uri: &str,
        kind: PermissionKind,
    ) -> rusqlite::Result<bool> {
        let Some(origin) = Self::origin(uri) else {
            return Ok(false);
        };
        db.remove_setting(&Self::key(&origin, kind))?;
        Ok(true)
    }

    pub fn exceptions(&self, db: &NexoraDatabase) -> rusqlite::Result<Vec<PermissionException>> {
        Ok(db
            .settings_with_prefix("permission:")?
            .into_iter()
            .filter_map(|(key, value)| {
                let (name, origin) = key.strip_prefix("permission:")?.split_once(':')?;
                let kind = PermissionKind::ALL
                    .into_iter()
                    .find(|kind| kind.name() == name)?;
                if Self::origin(origin).as_deref() != Some(origin) {
                    return None;
                }
                Some(PermissionException {
                    origin: origin.to_owned(),
                    kind,
                    state: PermissionState::from_setting(&value),
                })
            })
            .collect())
    }

    pub fn state(
        &self,
        db: &NexoraDatabase,
        uri: &str,
        kind: PermissionKind,
    ) -> Option<PermissionState> {
        let origin = Self::origin(uri)?;
        let value = db.get_setting(&Self::key(&origin, kind), "");
        Some(if value.is_empty() {
            self.default_state(db, kind)
        } else {
            PermissionState::from_setting(&value)
        })
    }

    pub fn set(
        &self,
        db: &NexoraDatabase,
        uri: &str,
        kind: PermissionKind,
        state: PermissionState,
    ) -> rusqlite::Result<bool> {
        let Some(origin) = Self::origin(uri) else {
            return Ok(false);
        };
        db.set_setting(&Self::key(&origin, kind), state.as_setting())?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permissions_are_scoped_to_origin_kind_and_profile() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        let firewall = PermissionFirewall::new();
        let original = db.get_active_profile().unwrap().unwrap().id;
        let other = db.add_profile("Other", "", "", "blue").unwrap();
        assert_eq!(
            firewall.state(&db, "https://example.org/a", PermissionKind::Camera),
            Some(PermissionState::Prompt)
        );
        assert!(firewall
            .set(
                &db,
                "https://example.org/a",
                PermissionKind::Camera,
                PermissionState::Allow
            )
            .unwrap());
        assert_eq!(
            firewall.state(&db, "https://example.org/b", PermissionKind::Camera),
            Some(PermissionState::Allow)
        );
        assert_eq!(
            firewall.state(&db, "https://example.org:8000/", PermissionKind::Camera),
            Some(PermissionState::Prompt)
        );
        assert_eq!(
            firewall.state(&db, "http://example.org/", PermissionKind::Camera),
            Some(PermissionState::Prompt)
        );
        assert_eq!(
            firewall.state(&db, "https://example.org/", PermissionKind::Microphone),
            Some(PermissionState::Prompt)
        );
        assert_eq!(
            firewall.state(&db, "nexora://settings", PermissionKind::Camera),
            None
        );
        db.switch_profile(&other.id).unwrap();
        assert_eq!(
            firewall.state(&db, "https://example.org/", PermissionKind::Camera),
            Some(PermissionState::Prompt)
        );
        db.switch_profile(&original).unwrap();
        assert_eq!(
            firewall.state(&db, "https://example.org/", PermissionKind::Camera),
            Some(PermissionState::Allow)
        );
    }

    #[test]
    fn default_permissions_and_site_exceptions_are_profile_scoped() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        let firewall = PermissionFirewall::new();
        let other = db.add_profile("Other", "", "", "blue").unwrap();
        assert_eq!(
            firewall.default_state(&db, PermissionKind::Camera),
            PermissionState::Prompt
        );
        assert!(firewall
            .set_default(&db, PermissionKind::Camera, PermissionState::Deny)
            .unwrap());
        assert_eq!(
            firewall.state(&db, "https://example.org", PermissionKind::Camera),
            Some(PermissionState::Deny)
        );
        firewall
            .set(
                &db,
                "https://example.org",
                PermissionKind::Camera,
                PermissionState::Allow,
            )
            .unwrap();
        let entries = firewall.exceptions(&db).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].origin, "https://example.org");
        assert_eq!(entries[0].state, PermissionState::Allow);
        firewall
            .reset(&db, "https://example.org", PermissionKind::Camera)
            .unwrap();
        assert!(firewall.exceptions(&db).unwrap().is_empty());
        assert_eq!(
            firewall.state(&db, "https://example.org", PermissionKind::Camera),
            Some(PermissionState::Deny)
        );
        db.switch_profile(&other.id).unwrap();
        assert_eq!(
            firewall.default_state(&db, PermissionKind::Camera),
            PermissionState::Prompt
        );
    }
}
