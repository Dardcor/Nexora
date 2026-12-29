use crate::vault::NexoraDatabase;
use parking_lot::RwLock;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use url::Url;

pub struct NexoraShield {
    blocked_domains: HashSet<String>,
    custom_domains: RwLock<HashSet<String>>,
    blocked_patterns: Vec<String>,
    pub blocked_count: AtomicUsize,
    exceptions: RwLock<HashSet<String>>,
    pub is_enabled: AtomicBool,
}

impl Default for NexoraShield {
    fn default() -> Self {
        Self::new()
    }
}

impl NexoraShield {
    pub fn new() -> Self {
        let mut shield = Self {
            blocked_domains: HashSet::with_capacity(512),
            custom_domains: RwLock::new(HashSet::new()),
            blocked_patterns: Vec::with_capacity(64),
            blocked_count: AtomicUsize::new(0),
            exceptions: RwLock::new(HashSet::new()),
            is_enabled: AtomicBool::new(true),
        };

        shield.load_default_filter_rules();
        shield
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.is_enabled.store(enabled, Ordering::Relaxed);
    }

    pub fn is_enabled(&self) -> bool {
        self.is_enabled.load(Ordering::Relaxed)
    }

    fn load_default_filter_rules(&mut self) {
        let default_blocked = [
            "google-analytics.com",
            "googletagmanager.com",
            "googlesyndication.com",
            "doubleclick.net",
            "googleadservices.com",
            "pagead2.googlesyndication.com",
            "adservice.google.com",
            "telemetry.google.com",
            "connect.facebook.net",
            "pixel.facebook.com",
            "analytics.facebook.com",
            "graph.instagram.com",
            "ads.twitter.com",
            "analytics.twitter.com",
            "ads.tiktok.com",
            "analytics.tiktok.com",
            "ads.linkedin.com",
            "px.ads.linkedin.com",
            "adnxs.com",
            "criteo.com",
            "criteo.net",
            "outbrain.com",
            "taboola.com",
            "scorecardresearch.com",
            "hotjar.com",
            "clarity.ms",
            "mixpanel.com",
            "segment.io",
            "amplitude.com",
            "sentry.io",
            "newrelic.com",
            "quantserve.com",
            "chartbeat.com",
            "smartlook.com",
            "fullstory.com",
            "coinhive.com",
            "coin-hive.com",
            "crypto-loot.com",
            "fingerprintjs.com",
            "fpjs.sh",
        ];

        for domain in default_blocked {
            self.blocked_domains.insert(domain.to_string());
        }

        let patterns = [
            "/ads.js",
            "/pagead/",
            "/gtm.js",
            "/analytics.js",
            "/ga.js",
            "/fbevents.js",
            "/adserver/",
            "/tracking/",
            "/telemetry/",
            "beacon.min.js",
        ];

        for pattern in patterns {
            self.blocked_patterns.push(pattern.to_string());
        }
    }

    pub fn should_block(&self, url_str: &str) -> bool {
        let blocked = self.could_block(url_str);
        if blocked {
            self.blocked_count.fetch_add(1, Ordering::Relaxed);
        }
        blocked
    }

    fn host_is_blocked(&self, host: &str) -> bool {
        let custom = self.custom_domains.read();
        let mut domain = host;
        loop {
            if self.blocked_domains.contains(domain) || custom.contains(domain) {
                return true;
            }
            let Some((_, remaining)) = domain.split_once('.') else {
                return false;
            };
            domain = remaining;
        }
    }

    pub fn could_block(&self, url_str: &str) -> bool {
        if !self.is_enabled() {
            return false;
        }
        if let Ok(url) = Url::parse(url_str) {
            if let Some(host) = url.host_str() {
                if self.host_is_blocked(host) {
                    return true;
                }
            }

            return self
                .blocked_patterns
                .iter()
                .any(|pattern| url.path().contains(pattern));
        }

        false
    }

    pub fn normalize_rule(raw: &str) -> Option<String> {
        let trimmed = raw.trim();
        if trimmed.is_empty()
            || trimmed.starts_with('!')
            || trimmed.starts_with('#')
            || trimmed.starts_with('[')
            || trimmed.contains("##")
            || trimmed.contains("#@#")
        {
            return None;
        }
        let candidate = trimmed
            .strip_prefix("||")
            .unwrap_or(trimmed)
            .split('^')
            .next()
            .unwrap_or("")
            .split('$')
            .next()
            .unwrap_or("")
            .trim_end_matches('/')
            .trim_start_matches("www.")
            .to_ascii_lowercase();
        if candidate.is_empty()
            || candidate.len() > 253
            || !candidate.contains('.')
            || candidate.contains('/')
            || candidate.contains('*')
            || !candidate
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        {
            return None;
        }
        Some(candidate)
    }

    pub fn add_blocked_domain(&self, domain: &str) -> Option<String> {
        let normalized = Self::normalize_rule(domain)?;
        self.custom_domains.write().insert(normalized.clone());
        Some(normalized)
    }

    pub fn remove_blocked_domain(&self, domain: &str) {
        if let Some(normalized) = Self::normalize_rule(domain) {
            self.custom_domains.write().remove(&normalized);
        }
    }

    pub fn custom_domains(&self) -> Vec<String> {
        let mut items: Vec<_> = self.custom_domains.read().iter().cloned().collect();
        items.sort();
        items
    }

    pub fn import_filter_list(&self, raw: &str) -> Vec<String> {
        let mut added = Vec::new();
        let mut custom = self.custom_domains.write();
        for line in raw.lines().take(50_000) {
            if let Some(domain) = Self::normalize_rule(line) {
                if custom.insert(domain.clone()) {
                    added.push(domain);
                }
            }
        }
        added
    }

    pub fn site_origin(url: &str) -> Option<String> {
        let parsed = Url::parse(url).ok()?;
        matches!(parsed.scheme(), "http" | "https").then(|| parsed.origin().ascii_serialization())
    }

    pub fn set_site_enabled(&self, url: &str, enabled: bool) -> bool {
        let Some(origin) = Self::site_origin(url) else {
            return false;
        };
        let mut exceptions = self.exceptions.write();
        if enabled {
            exceptions.remove(&origin);
        } else {
            exceptions.insert(origin);
        }
        true
    }

    pub fn site_enabled(&self, url: &str) -> bool {
        Self::site_origin(url).is_some_and(|origin| !self.exceptions.read().contains(&origin))
    }

    pub fn set_site_enabled_persisted(
        &self,
        db: &NexoraDatabase,
        url: &str,
        enabled: bool,
    ) -> rusqlite::Result<bool> {
        let Some(origin) = Self::site_origin(url) else {
            return Ok(false);
        };
        let mut exceptions = self.exceptions.write();
        let mut updated = exceptions.clone();
        if enabled {
            updated.remove(&origin);
        } else {
            updated.insert(origin);
        }
        let mut origins: Vec<_> = updated.iter().collect();
        origins.sort();
        let value = serde_json::to_string(&origins)
            .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
        db.set_setting("shield_exceptions", &value)?;
        *exceptions = updated;
        Ok(true)
    }

    pub fn exceptions(&self) -> Vec<String> {
        let mut origins: Vec<_> = self.exceptions.read().iter().cloned().collect();
        origins.sort();
        origins
    }

    pub fn should_block_for_site(&self, url: &str, site: &str) -> bool {
        if !self.site_enabled(site) {
            return false;
        }
        let same_host = Url::parse(url)
            .ok()
            .and_then(|request| request.host_str().map(str::to_owned))
            .zip(
                Url::parse(site)
                    .ok()
                    .and_then(|page| page.host_str().map(str::to_owned)),
            )
            .is_some_and(|(request, page)| request == page);
        !same_host && self.should_block(url)
    }

    pub fn should_block_top_level_navigation(&self, url: &str) -> bool {
        if !self.is_enabled() || !self.site_enabled(url) {
            return false;
        }
        let Some(host) = Url::parse(url)
            .ok()
            .filter(|parsed| matches!(parsed.scheme(), "http" | "https"))
            .and_then(|parsed| parsed.host_str().map(str::to_owned))
        else {
            return false;
        };
        if self.host_is_blocked(&host) {
            self.blocked_count.fetch_add(1, Ordering::Relaxed);
            return true;
        }
        false
    }

    pub fn get_statistics(&self) -> usize {
        self.blocked_count.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shield_blocking_ads_and_trackers() {
        let shield = NexoraShield::new();

        assert!(shield.should_block("https://www.google-analytics.com/analytics.js"));
        assert!(shield.should_block("https://sub.doubleclick.net/ad/display"));
        assert!(shield.should_block("https://connect.facebook.net/en_US/fbevents.js"));
        assert!(shield.should_block("https://example.com/assets/ads.js"));

        assert!(!shield.should_block("https://github.com/Dardcor/Nexora"));
        assert!(!shield.should_block("https://rust-lang.org/learn"));
        assert!(!shield.should_block("https://duckduckgo.com/?q=rust"));
    }

    #[test]
    fn exceptions_apply_only_to_the_exact_site_origin() {
        let shield = NexoraShield::new();
        assert!(shield.set_site_enabled("https://example.org/a", false));
        assert!(!shield.should_block_for_site("https://doubleclick.net/a", "https://example.org/b"));
        assert!(
            shield.should_block_for_site("https://doubleclick.net/a", "https://example.org:8000/")
        );
        assert!(shield.should_block_for_site("https://doubleclick.net/a", "http://example.org/"));
        assert!(!shield.set_site_enabled("nexora://home", false));
        assert_eq!(shield.exceptions(), vec!["https://example.org"]);
        assert!(shield.set_site_enabled("https://example.org/", true));
        assert!(shield.exceptions().is_empty());
    }

    #[test]
    fn first_party_resources_are_not_blocked_by_tracker_patterns() {
        let shield = NexoraShield::new();
        assert!(!shield.should_block_for_site(
            "https://example.org/assets/analytics.js",
            "https://example.org/login"
        ));
        assert!(shield.should_block_for_site(
            "https://tracker.example.net/analytics.js",
            "https://example.org/login"
        ));
        assert!(shield.should_block_for_site(
            "https://notexample.org/analytics.js",
            "https://example.org/login"
        ));
    }

    #[test]
    fn top_level_navigation_blocks_known_tracker_hosts_but_not_path_patterns() {
        let shield = NexoraShield::new();
        assert!(shield.should_block_top_level_navigation("https://doubleclick.net/"));
        assert!(!shield.should_block_top_level_navigation("https://example.org/analytics.js"));
        assert!(shield.set_site_enabled("https://doubleclick.net/", false));
        assert!(!shield.should_block_top_level_navigation("https://doubleclick.net/"));
    }

    #[test]
    fn checking_candidates_does_not_count_a_block() {
        let shield = NexoraShield::new();
        assert!(shield.could_block("https://sub.doubleclick.net/ad"));
        assert_eq!(shield.get_statistics(), 0);
        assert!(
            shield.should_block_for_site("https://sub.doubleclick.net/ad", "https://example.org/")
        );
        assert_eq!(shield.get_statistics(), 1);
    }

    #[test]
    fn exceptions_persist_in_the_current_profile() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        let shield = NexoraShield::new();
        assert!(shield
            .set_site_enabled_persisted(&db, "https://example.org/path", false)
            .unwrap());
        assert_eq!(
            db.get_setting("shield_exceptions", ""),
            r#"["https://example.org"]"#
        );
        assert!(!shield
            .set_site_enabled_persisted(&db, "nexora://home", false)
            .unwrap());
        assert!(shield
            .set_site_enabled_persisted(&db, "https://example.org", true)
            .unwrap());
        assert_eq!(db.get_setting("shield_exceptions", ""), "[]");
        assert!(shield.exceptions().is_empty());
    }
}
