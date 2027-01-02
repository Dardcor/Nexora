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
    ReloadTab(String),
    CreateTabGroup {
        tab_id: String,
        title: String,
        color: String,
    },
    UpdateTabGroup {
        id: String,
        title: String,
        color: String,
    },
    ToggleGroupCollapsed(String),
    SetTabGroup {
        tab_id: String,
        group_id: Option<String>,
    },
    DeleteTabGroup(String),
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
    #[cfg(target_os = "windows")]
    HtmlFullscreenChanged(bool),
    Print,
    SavePage,
    PageSaved {
        path: String,
        success: bool,
    },
    CopyUrl,
    ViewSource,
    ViewSourceReady {
        tab_id: String,
        origin: String,
        source: String,
    },
    DevTools,
    FindInPage(String),
    FindStep(bool),
    FindClose,
    #[cfg(target_os = "windows")]
    DismissPanel(String),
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
    SetSiteShield {
        origin: String,
        enabled: bool,
    },
    AddBlockRule(String),
    RemoveBlockRule(String),
    ImportFilterList(String),
    SaveBookmark {
        url: String,
        title: String,
        folder: String,
    },
    RemoveBookmark(String),
    RenameBookmarkFolder {
        old_name: String,
        new_name: String,
    },
    DeleteBookmarkFolder(String),
    DeleteHistory(i64),
    DeleteHistoryBatch(Vec<i64>),
    ClearData {
        hours: i64,
        history: bool,
        downloads: bool,
        sites: bool,
    },
    OpenDownload(String),
    ConfirmOpenDownload(String),
    ShowDownloadInFolder(String),
    DeleteDownload(String),
    ClearCompletedDownloads,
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
    CopyCredentialPassword(String),
    SetPermission {
        origin: Option<String>,
        kind: nexora::security::PermissionKind,
        state: nexora::security::PermissionState,
    },
    ResetPermission {
        origin: String,
        kind: nexora::security::PermissionKind,
    },
    #[cfg(target_os = "windows")]
    AnswerPermission {
        id: String,
        allow: bool,
        remember: bool,
    },
    AddProfile {
        name: String,
        color: String,
    },
    SwitchProfile(String),
    UpdateProfile {
        name: String,
        color: String,
    },
    DeleteProfile(String),
    #[cfg(target_os = "macos")]
    ProfileStoreRemoved {
        id: String,
        success: bool,
    },
    ImportBookmarks(String),
    ExportBookmarks,
    ExportBookmarksHtml,
    PickBookmarkImport,
    PickDownloadFolder,
    #[cfg(target_os = "windows")]
    PickExtensionFolder,
    PickFilterList,
    PickNtpImage,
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
    PermissionRequest {
        id: String,
        origin: String,
        kind: nexora::security::PermissionKind,
    },
    #[cfg(target_os = "windows")]
    TabSuspended {
        tab_id: String,
        suspended: bool,
    },
    OpenLink(String),
    OpenLinkPrivate(String),
}
