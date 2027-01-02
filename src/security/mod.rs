pub mod headers;
pub mod permissions;
pub mod shield;

pub use headers::PrivacyHeaders;
pub use permissions::{PermissionFirewall, PermissionKind, PermissionState};
pub use shield::NexoraShield;

use std::sync::Arc;

pub struct NexoraSecurityManager {
    pub shield: Arc<NexoraShield>,
    pub permissions: Arc<PermissionFirewall>,
}

impl Default for NexoraSecurityManager {
    fn default() -> Self {
        Self::new()
    }
}

impl NexoraSecurityManager {
    pub fn new() -> Self {
        Self {
            shield: Arc::new(NexoraShield::new()),
            permissions: Arc::new(PermissionFirewall::new()),
        }
    }

    pub fn inspect_and_filter_url(&self, raw_url: &str) -> Option<String> {
        let cleaned = PrivacyHeaders::strip_tracking_params(raw_url);
        if self.shield.should_block_top_level_navigation(&cleaned) {
            None
        } else {
            Some(cleaned)
        }
    }
}
