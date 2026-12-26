pub mod credentials;
pub mod crypto;
pub mod db;
pub mod storage;
#[cfg(target_os = "windows")]
pub mod windows_key;

pub use credentials::{CapturedLogin, CredentialSummary, Secret};
pub use crypto::VaultCrypto;
pub use db::{
    BookmarkRecord, ClosedTabRecord, DownloadRecord, HistoryRecord, NexoraDatabase, OmniboxMatch,
    OpenTabRecord, ProfileRecord, TabGroupRecord, BOOKMARKS_BAR_FOLDER,
};
