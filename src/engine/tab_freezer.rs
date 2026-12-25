use std::time::Duration;

pub struct TabFreezer {
    timeout: Duration,
}

impl TabFreezer {
    pub fn new(timeout: Duration) -> Self {
        Self { timeout }
    }

    pub fn eligible(
        &self,
        inactive_for: Duration,
        active: bool,
        audible: bool,
        downloading: bool,
    ) -> bool {
        !active && !audible && !downloading && inactive_for >= self.timeout
    }
}

pub fn must_resume(
    enabled: bool,
    active: bool,
    pinned: bool,
    audible: bool,
    downloading: bool,
) -> bool {
    !enabled || active || pinned || audible || downloading
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_idle_background_tabs_are_candidates() {
        let freezer = TabFreezer::new(Duration::from_secs(300));
        let idle = Duration::from_secs(300);
        assert!(!freezer.eligible(idle, true, false, false));
        assert!(!freezer.eligible(idle, false, true, false));
        assert!(!freezer.eligible(idle, false, false, true));
        assert!(!freezer.eligible(Duration::from_secs(299), false, false, false));
        assert!(freezer.eligible(idle, false, false, false));
    }

    #[test]
    fn resumes_when_a_protected_state_changes() {
        assert!(!must_resume(true, false, false, false, false));
        assert!(must_resume(false, false, false, false, false));
        assert!(must_resume(true, true, false, false, false));
        assert!(must_resume(true, false, true, false, false));
        assert!(must_resume(true, false, false, true, false));
        assert!(must_resume(true, false, false, false, true));
    }
}
