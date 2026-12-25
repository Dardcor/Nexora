#[cfg(target_os = "windows")]
#[derive(Debug, Clone)]
pub struct ExtensionInfo {
    pub id: String,
    pub name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub enum BrowserAction {
    Navigate(String),
    NavigateTab {
        id: String,
        url: String,
    },
    NewTab(String),
    NewTabAfter {
        id: String,
        url: String,
    },
    CloseTab(String),
    SwitchTab(String),
    MoveTab {
        id: String,
        index: usize,
    },
    PinTab {
        id: String,
        pinned: bool,
    },
    #[cfg(target_os = "windows")]
    MuteTab {
        id: String,
        muted: bool,
    },
    GoBack,
    GoForward,
    Reload,
    HardReload,
    #[cfg(target_os = "windows")]
    StopLoading,
    #[cfg(target_os = "windows")]
    LoadStarted {
        tab_id: String,
        navigation: u64,
    },
    #[cfg(target_os = "windows")]
    LoadEnded {
        tab_id: String,
        navigation: u64,
        url: Option<String>,
    },
    ReopenClosedTab,
    NewWindow,
    NewPrivateWindow,
    CloseWindow,
    #[cfg(target_os = "windows")]
    MinimizeWindow,
    #[cfg(target_os = "windows")]
    MaximizeWindow,
    #[cfg(target_os = "windows")]
    DragWindow,
    ToggleFullscreen,
    Print,
    DevTools,
    #[cfg(target_os = "windows")]
    ToggleReader,
    #[cfg(target_os = "windows")]
    ReaderReady {
        tab_id: String,
        url: String,
        article: Option<nexora::engine::nano_reader::ReaderArticle>,
    },
    SetZoom(u32),
    SetSetting(String, String),
    Suggestions(String, Vec<String>),
    #[cfg(target_os = "windows")]
    SetSiteShield {
        origin: String,
        enabled: bool,
    },
    SaveBookmark {
        url: String,
        title: String,
        folder: String,
    },
    RemoveBookmark(String),
    DeleteHistory(i64),
    ClearData {
        hours: i64,
        history: bool,
        downloads: bool,
        sites: bool,
    },
    OpenDownload(String),
    #[cfg(target_os = "windows")]
    SaveCredential {
        id: Option<String>,
        origin: String,
        username: String,
        password: nexora::vault::Secret,
    },
    #[cfg(target_os = "windows")]
    DeleteCredential(String),
    #[cfg(target_os = "windows")]
    SetPermission {
        origin: Option<String>,
        kind: nexora::security::PermissionKind,
        state: nexora::security::PermissionState,
    },
    #[cfg(target_os = "windows")]
    ResetPermission {
        origin: String,
        kind: nexora::security::PermissionKind,
    },
    AddProfile(String),
    SwitchProfile(String),
    UpdateProfile(String),
    ImportBookmarks(String),
    ExportBookmarks,
    #[cfg(target_os = "windows")]
    Shortcut {
        tab_id: String,
        action: String,
    },
    TabNavigated {
        tab_id: String,
        url: String,
    },
    TabLoadFinished {
        tab_id: String,
        url: String,
    },
    TabTitleChanged {
        tab_id: String,
        title: String,
    },
    #[cfg(target_os = "windows")]
    NavigationState {
        tab_id: String,
        url: String,
        back: bool,
        forward: bool,
    },
    #[cfg(target_os = "windows")]
    TabAudioChanged {
        tab_id: String,
        audible: bool,
        muted: bool,
    },
    #[cfg(target_os = "windows")]
    TabFaviconChanged {
        tab_id: String,
        url: String,
        data: String,
    },
    #[cfg(target_os = "windows")]
    ResourceBlocked(String),
    #[cfg(target_os = "windows")]
    LoadExtensions,
    #[cfg(target_os = "windows")]
    InstallExtension(String),
    #[cfg(target_os = "windows")]
    ChangeExtension(String, Option<bool>),
    #[cfg(target_os = "windows")]
    ExtensionsListed(Result<Vec<ExtensionInfo>, String>),
    #[cfg(target_os = "windows")]
    ExtensionChanged(Result<(), String>),
    #[cfg(target_os = "windows")]
    SiteDataCleared(bool),
    DownloadActivity {
        tab_id: String,
        active: bool,
    },
    #[cfg(target_os = "windows")]
    PermissionRequest(String),
    #[cfg(target_os = "windows")]
    TabSuspended {
        tab_id: String,
        suspended: bool,
    },
    OpenLink(String),
}
