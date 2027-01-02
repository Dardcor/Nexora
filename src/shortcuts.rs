use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Binding {
    pub key: u32,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub action: &'static str,
}

const fn bind(key: u32, ctrl: bool, shift: bool, alt: bool, action: &'static str) -> Binding {
    Binding {
        key,
        ctrl,
        shift,
        alt,
        action,
    }
}

pub const BINDINGS: &[Binding] = &[
    bind(b'T' as u32, true, false, false, "new_tab"),
    bind(b'T' as u32, true, true, false, "reopen_closed_tab"),
    bind(b'N' as u32, true, false, false, "new_window"),
    bind(b'N' as u32, true, true, false, "new_incognito"),
    bind(b'W' as u32, true, false, false, "close_tab"),
    bind(0x73, true, false, false, "close_tab"),
    bind(b'W' as u32, true, true, false, "close_window"),
    bind(0x09, true, false, false, "next_tab"),
    bind(0x09, true, true, false, "previous_tab"),
    bind(0x22, true, false, false, "next_tab"),
    bind(0x21, true, false, false, "previous_tab"),
    bind(b'1' as u32, true, false, false, "1"),
    bind(b'2' as u32, true, false, false, "2"),
    bind(b'3' as u32, true, false, false, "3"),
    bind(b'4' as u32, true, false, false, "4"),
    bind(b'5' as u32, true, false, false, "5"),
    bind(b'6' as u32, true, false, false, "6"),
    bind(b'7' as u32, true, false, false, "7"),
    bind(b'8' as u32, true, false, false, "8"),
    bind(b'9' as u32, true, false, false, "9"),
    bind(b'L' as u32, true, false, false, "focus_omnibox"),
    bind(b'D' as u32, false, false, true, "focus_omnibox"),
    bind(b'K' as u32, true, false, false, "focus_omnibox"),
    bind(b'E' as u32, true, false, false, "focus_omnibox"),
    bind(0x25, false, false, true, "go_back"),
    bind(0x27, false, false, true, "go_forward"),
    bind(0x24, false, false, true, "home"),
    bind(0x74, false, false, false, "reload"),
    bind(b'R' as u32, true, false, false, "reload"),
    bind(0x74, false, true, false, "hard_reload"),
    bind(b'R' as u32, true, true, false, "hard_reload"),
    bind(b'H' as u32, true, false, false, "history"),
    bind(b'J' as u32, true, false, false, "downloads"),
    bind(b'O' as u32, true, true, false, "bookmarks"),
    bind(b'B' as u32, true, true, false, "bookmarks_bar"),
    bind(b'D' as u32, true, false, false, "bookmark_current"),
    bind(b'F' as u32, true, false, false, "find"),
    bind(0x72, false, false, false, "find_next"),
    bind(0x72, false, true, false, "find_previous"),
    bind(b'G' as u32, true, false, false, "find_next"),
    bind(b'G' as u32, true, true, false, "find_previous"),
    bind(b'P' as u32, true, false, false, "print"),
    bind(b'S' as u32, true, false, false, "save_page"),
    bind(b'U' as u32, true, false, false, "view_source"),
    #[cfg(debug_assertions)]
    bind(b'J' as u32, true, true, false, "devtools"),
    bind(0x2E, true, true, false, "clear_browsing_data"),
    bind(0x7A, false, false, false, "fullscreen"),
    #[cfg(debug_assertions)]
    bind(0x7B, false, false, false, "devtools"),
    #[cfg(debug_assertions)]
    bind(b'I' as u32, true, true, false, "devtools"),
    bind(0xBB, true, false, false, "zoom_in"),
    bind(0xBB, true, true, false, "zoom_in"),
    bind(0xBD, true, false, false, "zoom_out"),
    bind(b'0' as u32, true, false, false, "zoom_reset"),
    bind(b'F' as u32, false, false, true, "more_menu"),
    bind(b'E' as u32, false, false, true, "more_menu"),
    bind(b'R' as u32, false, false, true, "reader_mode"),
    bind(b'A' as u32, true, true, false, "search_tabs"),
    bind(b'M' as u32, true, true, false, "profile"),
];

pub fn resolve(key: u32, ctrl: bool, shift: bool, alt: bool) -> Option<&'static str> {
    BINDINGS
        .iter()
        .find(|binding| {
            (binding.key, binding.ctrl, binding.shift, binding.alt) == (key, ctrl, shift, alt)
        })
        .map(|binding| binding.action)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn bindings_are_unique_and_resolve() {
        let mut seen = HashSet::new();
        for binding in BINDINGS {
            assert!(seen.insert((binding.key, binding.ctrl, binding.shift, binding.alt)));
            assert_eq!(
                resolve(binding.key, binding.ctrl, binding.shift, binding.alt),
                Some(binding.action)
            );
        }
        assert_eq!(resolve(b'T' as u32, true, false, false), Some("new_tab"));
        assert_eq!(
            resolve(b'T' as u32, true, true, false),
            Some("reopen_closed_tab")
        );
        assert_eq!(resolve(b'T' as u32, true, false, true), None);
    }
}
