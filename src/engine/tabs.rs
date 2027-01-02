use crate::navigation::{internal_page, is_web_url};
use crate::vault::{OpenTabRecord, TabGroupRecord};
use chrono::Utc;
use std::collections::HashSet;
use uuid::Uuid;

pub struct TabManager {
    profile_id: String,
    tabs: Vec<OpenTabRecord>,
    groups: Vec<TabGroupRecord>,
}

impl TabManager {
    pub fn new(profile_id: &str) -> Self {
        let mut manager = Self {
            profile_id: profile_id.to_owned(),
            tabs: Vec::new(),
            groups: Vec::new(),
        };
        manager.create("nexora://home", "Nexora Home", None);
        manager
    }

    pub fn restore(profile_id: &str, tabs: Vec<OpenTabRecord>) -> Self {
        Self::restore_with_groups(profile_id, tabs, Vec::new())
    }

    pub fn restore_with_groups(
        profile_id: &str,
        mut tabs: Vec<OpenTabRecord>,
        groups: Vec<TabGroupRecord>,
    ) -> Self {
        let valid_groups: HashSet<String> = groups.iter().map(|g| g.id.clone()).collect();
        let mut ids = HashSet::new();
        tabs.retain(|tab| {
            tab.profile_id == profile_id
                && !tab.id.is_empty()
                && tab.id.len() <= 128
                && !tab.id.chars().any(char::is_control)
                && (internal_page(&tab.url) || is_web_url(&tab.url))
                && ids.insert(tab.id.clone())
        });
        if tabs.is_empty() {
            return Self::new(profile_id);
        }
        tabs.sort_by_key(|tab| tab.tab_order);
        let active = tabs.iter().position(|tab| tab.is_active).unwrap_or(0);
        let active_id = tabs[active].id.clone();
        tabs.sort_by_key(|tab| !tab.pinned);
        for (index, tab) in tabs.iter_mut().enumerate() {
            tab.is_active = tab.id == active_id;
            tab.tab_order = index as i32;
            if tab
                .group_id
                .as_ref()
                .is_some_and(|gid| !valid_groups.contains(gid))
            {
                tab.group_id = None;
            }
        }
        Self {
            profile_id: profile_id.to_owned(),
            tabs,
            groups,
        }
    }

    pub fn records(&self) -> &[OpenTabRecord] {
        &self.tabs
    }

    pub fn groups(&self) -> &[TabGroupRecord] {
        &self.groups
    }

    pub fn group(&self, group_id: &str) -> Option<&TabGroupRecord> {
        self.groups.iter().find(|g| g.id == group_id)
    }

    pub fn group_for_tab(&self, tab_id: &str) -> Option<&TabGroupRecord> {
        let gid = self
            .tabs
            .iter()
            .find(|t| t.id == tab_id)?
            .group_id
            .as_deref()?;
        self.group(gid)
    }

    pub fn active_id(&self) -> &str {
        &self.tabs.iter().find(|tab| tab.is_active).unwrap().id
    }

    pub fn create(&mut self, url: &str, title: &str, after: Option<&str>) -> String {
        let group_id = after
            .and_then(|id| self.tabs.iter().find(|tab| tab.id == id))
            .and_then(|tab| tab.group_id.clone());
        let id = Uuid::new_v4().to_string();
        let index = after
            .and_then(|id| self.tabs.iter().position(|tab| tab.id == id))
            .map_or(self.tabs.len(), |index| index + 1);
        let index = index.max(self.tabs.iter().take_while(|tab| tab.pinned).count());
        for tab in &mut self.tabs {
            tab.is_active = false;
        }
        self.tabs.insert(
            index,
            OpenTabRecord {
                id: id.clone(),
                profile_id: self.profile_id.clone(),
                url: url.to_owned(),
                title: title.to_owned(),
                favicon: String::new(),
                pinned: false,
                tab_order: 0,
                group_id,
                is_active: true,
                created_at: Utc::now().timestamp_millis(),
            },
        );
        self.renumber();
        id
    }

    pub fn select(&mut self, id: &str) -> bool {
        if !self.tabs.iter().any(|tab| tab.id == id) {
            return false;
        }
        for tab in &mut self.tabs {
            tab.is_active = tab.id == id;
        }
        true
    }

    pub fn close(&mut self, id: &str) -> bool {
        if self.tabs.len() <= 1 {
            return false;
        }
        let Some(index) = self.tabs.iter().position(|tab| tab.id == id) else {
            return false;
        };
        let was_active = self.tabs.remove(index).is_active;
        if was_active {
            let next = index.saturating_sub(1).min(self.tabs.len() - 1);
            self.tabs[next].is_active = true;
        }
        self.renumber();
        true
    }

    pub fn move_to(&mut self, id: &str, index: usize) -> bool {
        let Some(old) = self.tabs.iter().position(|tab| tab.id == id) else {
            return false;
        };
        let tab = self.tabs.remove(old);
        let pinned_count = self.tabs.iter().take_while(|tab| tab.pinned).count();
        let index = if tab.pinned {
            index.min(pinned_count)
        } else {
            index.clamp(pinned_count, self.tabs.len())
        };
        self.tabs.insert(index, tab);
        self.renumber();
        true
    }

    pub fn set_pinned(&mut self, id: &str, pinned: bool) -> bool {
        let Some(index) = self.tabs.iter().position(|tab| tab.id == id) else {
            return false;
        };
        if self.tabs[index].pinned == pinned {
            return false;
        }
        let mut tab = self.tabs.remove(index);
        tab.pinned = pinned;
        if pinned {
            tab.group_id = None;
        }
        let boundary = self.tabs.iter().take_while(|tab| tab.pinned).count();
        self.tabs.insert(boundary, tab);
        self.renumber();
        true
    }

    pub fn create_group(
        &mut self,
        tab_id: &str,
        title: &str,
        color: &str,
    ) -> Option<TabGroupRecord> {
        let tab = self.tabs.iter_mut().find(|t| t.id == tab_id && !t.pinned)?;
        let group = TabGroupRecord {
            id: format!("grp-{}", Uuid::new_v4()),
            title: title.trim().chars().take(64).collect(),
            color: color.to_owned(),
            collapsed: false,
            created_at: Utc::now().timestamp_millis(),
        };
        tab.group_id = Some(group.id.clone());
        self.groups.push(group.clone());
        Some(group)
    }

    pub fn update_group(&mut self, id: &str, title: &str, color: &str) -> Option<TabGroupRecord> {
        let group = self.groups.iter_mut().find(|g| g.id == id)?;
        group.title = title.trim().chars().take(64).collect();
        group.color = color.to_owned();
        Some(group.clone())
    }

    pub fn toggle_group_collapsed(&mut self, id: &str) -> Option<TabGroupRecord> {
        let group = self.groups.iter_mut().find(|g| g.id == id)?;
        group.collapsed = !group.collapsed;
        Some(group.clone())
    }

    pub fn set_tab_group(&mut self, tab_id: &str, group_id: Option<&str>) -> bool {
        if let Some(gid) = group_id {
            if !self.groups.iter().any(|g| g.id == gid) {
                return false;
            }
        }
        let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id && !t.pinned) else {
            return false;
        };
        tab.group_id = group_id.map(str::to_owned);
        true
    }

    pub fn delete_group(&mut self, id: &str) -> bool {
        let before = self.groups.len();
        self.groups.retain(|g| g.id != id);
        if self.groups.len() == before {
            return false;
        }
        for tab in &mut self.tabs {
            if tab.group_id.as_deref() == Some(id) {
                tab.group_id = None;
            }
        }
        true
    }

    pub fn update(&mut self, id: &str, update: impl FnOnce(&mut OpenTabRecord)) -> bool {
        let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == id) else {
            return false;
        };
        update(tab);
        true
    }

    fn renumber(&mut self) {
        for (index, tab) in self.tabs.iter_mut().enumerate() {
            tab.tab_order = index as i32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_unique_ids_and_selects_the_new_tab() {
        let mut tabs = TabManager::new("profile");
        let first = tabs.active_id().to_owned();
        let second = tabs.create("https://example.org/", "Example", None);
        assert_ne!(first, second);
        assert_eq!(tabs.active_id(), second);
        assert_eq!(tabs.records().len(), 2);
    }

    #[test]
    fn creates_tab_after_requested_tab_and_pinned_boundary() {
        let mut tabs = TabManager::new("profile");
        let first = tabs.active_id().to_owned();
        let second = tabs.create("https://example.org/", "Example", None);
        let third = tabs.create("https://example.net/", "Other", Some(&first));
        assert_eq!(
            tabs.records().iter().map(|t| &t.id).collect::<Vec<_>>(),
            vec![&first, &third, &second]
        );
        assert!(tabs.set_pinned(&second, true));
        assert!(tabs.set_pinned(&first, true));
        let fourth = tabs.create("nexora://home", "Home", Some(&second));
        assert_eq!(tabs.records()[2].id, fourth);
        assert_eq!(tabs.active_id(), fourth);
    }

    #[test]
    fn closing_active_selects_its_left_neighbor() {
        let mut tabs = TabManager::new("profile");
        let first = tabs.active_id().to_owned();
        let second = tabs.create("https://example.org/", "Example", None);
        let third = tabs.create("https://example.net/", "Other", None);
        assert!(tabs.close(&third));
        assert_eq!(tabs.active_id(), second);
        assert!(tabs.close(&second));
        assert_eq!(tabs.active_id(), first);
        assert!(!tabs.close(&first));
    }

    #[test]
    fn restore_preserves_order_and_rejects_duplicate_or_foreign_ids() {
        let mut original = TabManager::new("profile");
        original.create("https://example.org/", "Example", None);
        let mut records = original.records().to_vec();
        records.push(records[0].clone());
        let mut foreign = records[0].clone();
        foreign.id = "foreign".into();
        foreign.profile_id = "other".into();
        records.push(foreign);
        let restored = TabManager::restore("profile", records);
        assert_eq!(restored.records().len(), 2);
        assert_eq!(restored.active_id(), original.active_id());
    }

    #[test]
    fn moves_tabs_without_changing_the_active_tab() {
        let mut tabs = TabManager::new("profile");
        let first = tabs.active_id().to_owned();
        let second = tabs.create("https://example.org/", "Example", None);
        assert!(tabs.move_to(&second, 0));
        assert_eq!(tabs.records()[0].id, second);
        assert_eq!(tabs.records()[1].id, first);
        assert_eq!(tabs.active_id(), second);
    }

    #[test]
    fn pinned_tabs_stay_before_unpinned_tabs_when_moved() {
        let mut tabs = TabManager::new("profile");
        let first = tabs.active_id().to_owned();
        let second = tabs.create("https://example.org/", "Example", None);
        let third = tabs.create("https://example.net/", "Other", None);
        assert!(tabs.set_pinned(&third, true));
        assert_eq!(tabs.records()[0].id, third);
        assert!(tabs.move_to(&first, 0));
        assert_eq!(tabs.records()[1].id, first);
        assert!(tabs.set_pinned(&second, true));
        assert!(tabs.move_to(&third, usize::MAX));
        assert_eq!(tabs.records()[0].id, second);
        assert_eq!(tabs.records()[1].id, third);
        assert!(tabs.set_pinned(&second, false));
        assert_eq!(tabs.records()[0].id, third);
        assert_eq!(tabs.records()[1].id, second);
        assert_eq!(tabs.active_id(), third);
    }

    #[test]
    fn tab_groups_create_collapse_update_and_delete_cleanly() {
        let mut tabs = TabManager::new("profile");
        let first = tabs.active_id().to_owned();
        let second = tabs.create("https://example.org/", "Example", None);
        let group = tabs.create_group(&second, "Work", "#4285f4").unwrap();
        assert_eq!(tabs.group_for_tab(&second).unwrap().title, "Work");
        let third = tabs.create("https://example.net/", "Next", Some(&second));
        assert_eq!(tabs.group_for_tab(&third).unwrap().id, group.id);
        let toggled = tabs.toggle_group_collapsed(&group.id).unwrap();
        assert!(toggled.collapsed);
        let renamed = tabs.update_group(&group.id, "Research", "#34a853").unwrap();
        assert_eq!(renamed.title, "Research");
        assert!(tabs.set_tab_group(&first, Some(&group.id)));
        assert!(tabs.set_pinned(&first, true));
        assert!(tabs.group_for_tab(&first).is_none());
        assert!(tabs.delete_group(&group.id));
        assert!(tabs.groups().is_empty());
        assert!(tabs.group_for_tab(&second).is_none());
    }
}
