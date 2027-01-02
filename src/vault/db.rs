use chrono::Utc;
use parking_lot::{Mutex, RwLock};
use rusqlite::{
    params, Connection, OptionalExtension, Result as SqlResult, Row, Transaction,
    TransactionBehavior,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use uuid::Uuid;

use super::crypto::VaultCrypto;
use super::storage;

pub const BOOKMARKS_BAR_FOLDER: &str = "Bookmarks Bar";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryRecord {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub visit_time: i64,
    pub visit_count: u32,
    pub space_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkRecord {
    pub id: String,
    pub url: String,
    pub title: String,
    pub folder: String,
    pub created_at: i64,
    pub favicon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadRecord {
    pub id: String,
    pub filename: String,
    pub url: String,
    pub target_path: String,
    pub file_size: i64,
    pub status: String,
    pub created_at: i64,
    #[serde(default)]
    pub bytes_received: i64,
    #[serde(default)]
    pub bytes_total: i64,
    #[serde(default)]
    pub mime_type: String,
    #[serde(default)]
    pub source_page: String,
    #[serde(default)]
    pub error_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClosedTabRecord {
    pub id: i64,
    pub profile_id: String,
    pub url: String,
    pub title: String,
    pub favicon: String,
    pub group_id: Option<String>,
    pub tab_order: i32,
    pub closed_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmniboxMatch {
    pub url: String,
    pub title: String,
    pub match_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileRecord {
    pub id: String,
    pub name: String,
    pub email: String,
    pub avatar_url: String,
    pub badge: String,
    pub color: String,
    pub is_active: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenTabRecord {
    pub id: String,
    pub profile_id: String,
    pub url: String,
    pub title: String,
    pub favicon: String,
    pub pinned: bool,
    pub tab_order: i32,
    pub group_id: Option<String>,
    pub is_active: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabGroupRecord {
    pub id: String,
    pub title: String,
    pub color: String,
    pub collapsed: bool,
    pub created_at: i64,
}

struct Session {
    conn: Connection,
    profile_id: String,
}

pub struct NexoraDatabase {
    session: Mutex<Session>,
    settings_cache: RwLock<SettingsCache>,
    pub db_path: PathBuf,
}

type SettingsCache = HashMap<(String, String), (Option<String>, Instant)>;

const SCHEMA_VERSION: i64 = 2;

fn escape_like(query: &str) -> String {
    let mut escaped = String::with_capacity(query.len());
    for character in query.chars() {
        if matches!(character, '%' | '_' | '\\') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

impl NexoraDatabase {
    fn is_permission_setting(key: &str) -> bool {
        key.starts_with("permission:") || key.starts_with("permission_default:")
    }

    fn cache_setting(&self, profile_id: &str, key: &str, value: Option<String>) {
        self.settings_cache.write().insert(
            (profile_id.to_owned(), key.to_owned()),
            (value, Instant::now()),
        );
    }

    fn data_directory(custom_dir: Option<PathBuf>) -> Result<PathBuf, Box<dyn std::error::Error>> {
        storage::data_dir(custom_dir)
    }

    pub fn init(custom_dir: Option<PathBuf>) -> Result<Self, Box<dyn std::error::Error>> {
        let dir = Self::data_directory(custom_dir)?;
        storage::ensure_private_dir(&dir)?;
        let path = dir.join("nexora.db");
        let db = Self::setup_connection(Connection::open(&path)?, path.clone())?;
        storage::harden_private_file(&path)?;
        Ok(db)
    }

    pub fn private_with_settings_for_profile(
        custom_dir: Option<PathBuf>,
        profile: Option<&str>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let private = Self::init_in_memory()?;
        let path = Self::data_directory(custom_dir)?.join("nexora.db");
        if !path.is_file() {
            if profile.is_some() {
                return Err("The requested profile does not exist".into());
            }
            return Ok(private);
        }
        let source = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        if let Some(profile) = profile {
            source.query_row("SELECT id FROM profiles WHERE id = ?1", [profile], |row| {
                row.get::<_, String>(0)
            })?;
        }
        let mut query = source.prepare(
            "SELECT s.key, s.value FROM settings s JOIN profiles p ON p.id = s.profile_id
             WHERE p.id = COALESCE(?1, (SELECT id FROM profiles WHERE is_active = 1)) AND (s.key IN
             ('search_engine', 'shield_enabled', 'shield_exceptions', 'https_only',
              'show_bookmarks_bar', 'theme', 'accent', 'memory_saver', 'show_home_button',
              'home_page', 'download_directory', 'show_landscape')
             OR substr(s.key, 1, 11) = 'permission:'
             OR substr(s.key, 1, 19) = 'permission_default:')",
        )?;
        let values = query.query_map([profile], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        for value in values {
            let (key, value) = value?;
            private.set_setting(&key, &value)?;
        }
        Ok(private)
    }

    pub fn init_in_memory() -> Result<Self, Box<dyn std::error::Error>> {
        Self::setup_connection(Connection::open_in_memory()?, PathBuf::from(":memory:"))
    }

    fn setup_connection(
        mut conn: Connection,
        db_path: PathBuf,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        conn.execute_batch(
            "PRAGMA busy_timeout = 5000;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = FULL;
             PRAGMA foreign_keys = ON;
             PRAGMA temp_store = MEMORY;
             PRAGMA secure_delete = ON;",
        )?;

        let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version > SCHEMA_VERSION {
            return Err(format!("Unsupported Nexora database version {version}").into());
        }
        if version == 1 && db_path.is_file() {
            let backup = db_path.with_extension("db.v1.bak");
            if !backup.exists() {
                fs::copy(&db_path, &backup)?;
                storage::harden_private_file(&backup)?;
            }
        }
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version > SCHEMA_VERSION {
            return Err(format!("Unsupported Nexora database version {version}").into());
        }
        if version == 0 {
            Self::migrate_profiles(&tx)?;
            Self::migrate_v2(&tx)?;
            tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        } else if version == 1 {
            Self::migrate_v2(&tx)?;
            tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        }
        let profile_id: String =
            tx.query_row("SELECT id FROM profiles WHERE is_active = 1", [], |r| {
                r.get(0)
            })?;
        tx.commit()?;
        Ok(Self {
            session: Mutex::new(Session { conn, profile_id }),
            settings_cache: RwLock::new(HashMap::new()),
            db_path,
        })
    }

    fn ensure_column(
        tx: &Transaction<'_>,
        table: &str,
        column: &str,
        definition: &str,
    ) -> SqlResult<()> {
        let mut stmt = tx.prepare(&format!("PRAGMA table_info({table})"))?;
        let exists = stmt
            .query_map([], |row| row.get::<_, String>(1))?
            .filter_map(Result::ok)
            .any(|name| name == column);
        drop(stmt);
        if !exists {
            tx.execute_batch(&format!(
                "ALTER TABLE {table} ADD COLUMN {column} {definition}"
            ))?;
        }
        Ok(())
    }

    fn migrate_v2(tx: &Transaction<'_>) -> SqlResult<()> {
        tx.execute(
            "UPDATE bookmarks SET folder = ?1 WHERE lower(folder) = lower(?1)",
            [BOOKMARKS_BAR_FOLDER],
        )?;
        Self::ensure_column(
            tx,
            "downloads",
            "bytes_received",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        Self::ensure_column(tx, "downloads", "bytes_total", "INTEGER NOT NULL DEFAULT 0")?;
        Self::ensure_column(tx, "downloads", "mime_type", "TEXT NOT NULL DEFAULT ''")?;
        Self::ensure_column(tx, "downloads", "source_page", "TEXT NOT NULL DEFAULT ''")?;
        Self::ensure_column(tx, "downloads", "error_message", "TEXT NOT NULL DEFAULT ''")?;
        Self::ensure_column(tx, "open_tabs", "window_id", "TEXT NOT NULL DEFAULT 'main'")?;
        tx.execute_batch(
            "CREATE INDEX IF NOT EXISTS tabs_by_window ON open_tabs(profile_id, window_id, tab_order);
             CREATE TABLE IF NOT EXISTS closed_tabs (
                 profile_id TEXT NOT NULL REFERENCES profiles(id),
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 url TEXT NOT NULL,
                 title TEXT NOT NULL,
                 favicon TEXT NOT NULL DEFAULT '',
                 group_id TEXT,
                 tab_order INTEGER NOT NULL DEFAULT 0,
                 closed_at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS closed_tabs_by_time ON closed_tabs(profile_id, closed_at);
             CREATE TABLE IF NOT EXISTS custom_block_rules (
                 profile_id TEXT NOT NULL REFERENCES profiles(id),
                 rule TEXT NOT NULL,
                 created_at INTEGER NOT NULL,
                 PRIMARY KEY (profile_id, rule)
             );",
        )?;
        Ok(())
    }

    fn migrate_profiles(tx: &Transaction<'_>) -> SqlResult<()> {
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS profiles (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                email TEXT NOT NULL,
                avatar_url TEXT NOT NULL DEFAULT '',
                badge TEXT NOT NULL DEFAULT '',
                color TEXT NOT NULL DEFAULT '#4285f4',
                is_active INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL
            );",
        )?;
        tx.execute(
            "INSERT INTO profiles (id, name, email, badge, color, is_active, created_at)
             SELECT 'prof-default', 'Person 1', '', '', '#5865f2', 1, ?1
             WHERE NOT EXISTS (SELECT 1 FROM profiles)",
            [Utc::now().timestamp_millis()],
        )?;
        let owner: String = tx.query_row(
            "SELECT id FROM profiles ORDER BY is_active DESC, created_at, id LIMIT 1",
            [],
            |r| r.get(0),
        )?;
        tx.execute("UPDATE profiles SET is_active = (id = ?1)", [&owner])?;

        const LEGACY: &[(&str, &str)] = &[
            ("history", "id, url, title, visit_time, visit_count, space_id"),
            ("bookmarks", "id, url, title, folder, created_at, favicon"),
            ("downloads", "id, filename, url, target_path, file_size, status, created_at"),
            ("settings", "key, value"),
            ("shield_stats", "id, blocked_domain, timestamp, action"),
            ("secure_vault", "id, category, identifier, ciphertext, created_at, updated_at"),
            ("open_tabs", "id, profile_id, url, title, favicon, pinned, tab_order, group_id, is_active, created_at"),
            ("tab_groups", "id, title, color, collapsed, created_at"),
        ];
        let mut legacy = Vec::new();
        for &(name, columns) in LEGACY {
            let exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = ?1)",
                [name],
                |r| r.get(0),
            )?;
            if exists {
                tx.execute_batch(&format!("ALTER TABLE {name} RENAME TO legacy_{name}"))?;
                legacy.push((name, columns));
            }
        }
        tx.execute_batch(
            "CREATE TABLE history (
                profile_id TEXT NOT NULL REFERENCES profiles(id),
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                url TEXT NOT NULL,
                title TEXT NOT NULL,
                visit_time INTEGER NOT NULL,
                visit_count INTEGER NOT NULL DEFAULT 1,
                space_id TEXT NOT NULL DEFAULT 'default'
            );
            CREATE INDEX history_by_url ON history(profile_id, url, id);
            CREATE INDEX history_by_time ON history(profile_id, visit_time);

            CREATE VIEW recent_history AS
                SELECT h.profile_id, h.id, h.url, h.title, h.visit_time, totals.visits AS visit_count, h.space_id
                FROM history h JOIN (
                    SELECT profile_id, url, MAX(id) AS latest, SUM(visit_count) AS visits
                    FROM history GROUP BY profile_id, url
                ) totals ON h.id = totals.latest;

            CREATE TABLE bookmarks (
                profile_id TEXT NOT NULL REFERENCES profiles(id),
                id TEXT NOT NULL,
                url TEXT NOT NULL,
                title TEXT NOT NULL,
                folder TEXT NOT NULL DEFAULT 'Bookmarks Bar',
                created_at INTEGER NOT NULL,
                favicon TEXT,
                PRIMARY KEY (profile_id, id),
                UNIQUE (profile_id, url)
            );
            CREATE INDEX bookmarks_by_folder ON bookmarks(profile_id, folder);

            CREATE TABLE downloads (
                profile_id TEXT NOT NULL REFERENCES profiles(id),
                id TEXT NOT NULL,
                filename TEXT NOT NULL,
                url TEXT NOT NULL,
                target_path TEXT NOT NULL,
                file_size INTEGER NOT NULL DEFAULT 0,
                status TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                PRIMARY KEY (profile_id, id)
            );
            CREATE INDEX downloads_by_time ON downloads(profile_id, created_at);

            CREATE TABLE settings (
                profile_id TEXT NOT NULL REFERENCES profiles(id),
                key TEXT NOT NULL,
                value TEXT NOT NULL,
                PRIMARY KEY (profile_id, key)
            );

            CREATE TABLE shield_stats (
                profile_id TEXT NOT NULL REFERENCES profiles(id),
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                blocked_domain TEXT NOT NULL,
                timestamp INTEGER NOT NULL,
                action TEXT NOT NULL DEFAULT 'blocked'
            );
            CREATE INDEX stats_by_profile ON shield_stats(profile_id);

            CREATE TABLE secure_vault (
                profile_id TEXT NOT NULL REFERENCES profiles(id),
                id TEXT NOT NULL,
                category TEXT NOT NULL,
                identifier TEXT NOT NULL,
                ciphertext BLOB NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                PRIMARY KEY (profile_id, category, identifier)
            );

            CREATE TABLE tab_groups (
                profile_id TEXT NOT NULL REFERENCES profiles(id),
                id TEXT NOT NULL,
                title TEXT NOT NULL,
                color TEXT NOT NULL DEFAULT '#4285f4',
                collapsed INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                PRIMARY KEY (profile_id, id)
            );

            CREATE TABLE open_tabs (
                profile_id TEXT NOT NULL REFERENCES profiles(id),
                id TEXT NOT NULL,
                url TEXT NOT NULL,
                title TEXT NOT NULL,
                favicon TEXT NOT NULL DEFAULT '',
                pinned INTEGER NOT NULL DEFAULT 0,
                tab_order INTEGER NOT NULL DEFAULT 0,
                group_id TEXT,
                is_active INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                PRIMARY KEY (profile_id, id)
            );
            CREATE INDEX tabs_by_order ON open_tabs(profile_id, tab_order);",
        )?;

        for (name, columns) in legacy {
            match name {
                "open_tabs" => {
                    tx.execute(
                        "INSERT OR IGNORE INTO profiles (id, name, email, badge, created_at)
                         SELECT DISTINCT profile_id, 'Recovered profile', '', '', ?1 FROM legacy_open_tabs",
                        [Utc::now().timestamp_millis()],
                    )?;
                    tx.execute_batch(&format!(
                        "INSERT INTO open_tabs ({columns}) SELECT {columns} FROM legacy_open_tabs"
                    ))?;
                }
                "tab_groups" => {
                    tx.execute(
                        "INSERT INTO tab_groups
                         SELECT DISTINCT COALESCE(t.profile_id, ?1), g.id, g.title, g.color, g.collapsed, g.created_at
                         FROM legacy_tab_groups g LEFT JOIN open_tabs t ON t.group_id = g.id",
                        [&owner],
                    )?;
                }
                _ => {
                    tx.execute(&format!(
                        "INSERT INTO {name} (profile_id, {columns}) SELECT ?1, {columns} FROM legacy_{name}"
                    ), [&owner])?;
                }
            }
            tx.execute_batch(&format!("DROP TABLE legacy_{name}"))?;
        }
        Self::seed_settings(tx, None)
    }

    fn seed_settings(tx: &Transaction<'_>, profile: Option<&str>) -> SqlResult<()> {
        for (key, value) in [
            ("search_engine", "google"),
            ("shield_enabled", "true"),
            ("show_bookmarks_bar", "false"),
            ("https_only", "true"),
            ("default_zoom", "100"),
        ] {
            tx.execute(
                "INSERT OR IGNORE INTO settings (profile_id, key, value)
                 SELECT id, ?1, ?2 FROM profiles WHERE ?3 IS NULL OR id = ?3",
                params![key, value, profile],
            )?;
        }
        Ok(())
    }

    pub fn record_visit(&self, url: &str, title: &str, space_id: &str) -> SqlResult<()> {
        if !url::Url::parse(url).is_ok_and(|u| matches!(u.scheme(), "http" | "https")) {
            return Ok(());
        }
        let db = self.session.lock();
        db.conn.execute(
            "INSERT INTO history (profile_id, url, title, visit_time, space_id)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                db.profile_id,
                url,
                title,
                Utc::now().timestamp_millis(),
                space_id
            ],
        )?;
        Ok(())
    }

    pub fn query_history(&self, search_term: &str, limit: usize) -> SqlResult<Vec<HistoryRecord>> {
        self.history_rows(search_term, limit, true)
    }

    pub fn visits(&self, search_term: &str, limit: usize) -> SqlResult<Vec<HistoryRecord>> {
        self.history_rows(search_term, limit, false)
    }

    fn history_rows(
        &self,
        search_term: &str,
        limit: usize,
        grouped: bool,
    ) -> SqlResult<Vec<HistoryRecord>> {
        let db = self.session.lock();
        let source = if grouped { "recent_history" } else { "history" };
        let mut stmt = db.conn.prepare_cached(&format!(
            "SELECT id, url, title, visit_time, visit_count, space_id
             FROM {source} WHERE profile_id = ?1 AND (url LIKE ?2 ESCAPE '\\' OR title LIKE ?2 ESCAPE '\\')
             ORDER BY visit_time DESC, id DESC LIMIT ?3",
        ))?;
        let rows = stmt.query_map(
            params![
                db.profile_id,
                format!("%{}%", escape_like(search_term.trim())),
                i64::try_from(limit).unwrap_or(i64::MAX)
            ],
            |row| {
                Ok(HistoryRecord {
                    id: row.get(0)?,
                    url: row.get(1)?,
                    title: row.get(2)?,
                    visit_time: row.get(3)?,
                    visit_count: row.get(4)?,
                    space_id: row.get(5)?,
                })
            },
        )?;
        rows.collect()
    }

    pub fn delete_history_item(&self, id: i64) -> SqlResult<()> {
        self.delete_visits(&[id])
    }

    pub fn clear_history(&self) -> SqlResult<()> {
        self.clear_browsing_data(0, true, false)
    }

    pub fn update_history_title_for_url(&self, url: &str, title: &str) -> SqlResult<()> {
        if title.trim().is_empty() {
            return Ok(());
        }
        let db = self.session.lock();
        db.conn.execute(
            "UPDATE history SET title = ?1 WHERE id = (
                SELECT id FROM history WHERE profile_id = ?2 AND url = ?3
                ORDER BY id DESC LIMIT 1
             )",
            params![title, db.profile_id, url],
        )?;
        Ok(())
    }

    pub fn delete_visits(&self, ids: &[i64]) -> SqlResult<()> {
        if ids.is_empty() {
            return Ok(());
        }
        let mut db = self.session.lock();
        let profile = db.profile_id.clone();
        let tx = db.conn.transaction()?;
        for &id in ids {
            tx.execute(
                "DELETE FROM history WHERE profile_id = ?1 AND id = ?2",
                params![profile, id],
            )?;
        }
        tx.commit()
    }

    pub fn clear_browsing_data(&self, hours: i64, history: bool, downloads: bool) -> SqlResult<()> {
        let cutoff = if hours == 0 {
            None
        } else {
            let now = Utc::now().timestamp_millis();
            Some(
                hours
                    .checked_mul(3_600_000)
                    .filter(|duration| *duration > 0)
                    .and_then(|duration| now.checked_sub(duration))
                    .ok_or(rusqlite::Error::IntegralValueOutOfRange(0, hours))?,
            )
        };
        let mut db = self.session.lock();
        let Session { conn, profile_id } = &mut *db;
        let tx = conn.transaction()?;
        if history {
            tx.execute(
                "DELETE FROM history WHERE profile_id = ?1 AND (?2 IS NULL OR visit_time >= ?2)",
                params![profile_id.as_str(), cutoff],
            )?;
        }
        if downloads {
            tx.execute(
                "DELETE FROM downloads WHERE profile_id = ?1 AND (?2 IS NULL OR created_at >= ?2)",
                params![profile_id.as_str(), cutoff],
            )?;
        }
        tx.commit()
    }

    pub fn add_bookmark(&self, url: &str, title: &str, folder: &str) -> SqlResult<String> {
        let db = self.session.lock();
        db.conn.query_row(
            "INSERT INTO bookmarks (profile_id, id, url, title, folder, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(profile_id, url) DO UPDATE SET title = excluded.title, folder = excluded.folder
             RETURNING id",
            params![db.profile_id, Uuid::new_v4().to_string(), url, title, folder, Utc::now().timestamp_millis()],
            |r| r.get(0),
        )
    }

    pub fn import_bookmarks(&self, bookmarks: &[(String, String, String)]) -> SqlResult<usize> {
        let mut db = self.session.lock();
        let profile = db.profile_id.clone();
        let tx = db.conn.transaction()?;
        let mut added = 0;
        for (url, title, folder) in bookmarks {
            added += tx.execute(
                "INSERT INTO bookmarks (profile_id, id, url, title, folder, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(profile_id, url) DO NOTHING",
                params![
                    profile,
                    Uuid::new_v4().to_string(),
                    url,
                    title,
                    folder,
                    Utc::now().timestamp_millis()
                ],
            )?;
        }
        tx.commit()?;
        Ok(added)
    }

    pub fn remove_bookmark(&self, url: &str) -> SqlResult<bool> {
        let db = self.session.lock();
        let rows = db.conn.execute(
            "DELETE FROM bookmarks WHERE profile_id = ?1 AND url = ?2",
            params![db.profile_id, url],
        )?;
        Ok(rows > 0)
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        let db = self.session.lock();
        db.conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM bookmarks WHERE profile_id = ?1 AND url = ?2)",
                params![db.profile_id, url],
                |r| r.get(0),
            )
            .unwrap_or(false)
    }

    pub fn get_bookmarks(&self) -> SqlResult<Vec<BookmarkRecord>> {
        self.bookmarks_in_folder(None)
    }

    pub fn get_bookmark(&self, url: &str) -> SqlResult<Option<BookmarkRecord>> {
        let db = self.session.lock();
        db.conn
            .query_row(
                "SELECT id, url, title, folder, created_at, favicon FROM bookmarks
                 WHERE profile_id = ?1 AND url = ?2",
                params![db.profile_id, url],
                Self::bookmark_from_row,
            )
            .optional()
    }

    fn bookmark_from_row(row: &Row<'_>) -> SqlResult<BookmarkRecord> {
        Ok(BookmarkRecord {
            id: row.get(0)?,
            url: row.get(1)?,
            title: row.get(2)?,
            folder: row.get(3)?,
            created_at: row.get(4)?,
            favicon: row.get(5)?,
        })
    }

    pub fn get_bookmarks_bar(&self) -> SqlResult<Vec<BookmarkRecord>> {
        let db = self.session.lock();
        let mut stmt = db.conn.prepare(
            "SELECT id, url, title, folder, created_at, favicon FROM bookmarks
             WHERE profile_id = ?1 AND folder = ?2 COLLATE NOCASE ORDER BY created_at",
        )?;
        let rows = stmt.query_map(
            params![db.profile_id, BOOKMARKS_BAR_FOLDER],
            Self::bookmark_from_row,
        )?;
        rows.collect()
    }

    pub fn bookmark_folders(&self) -> SqlResult<Vec<String>> {
        let db = self.session.lock();
        let mut stmt = db.conn.prepare(
            "SELECT DISTINCT folder FROM bookmarks WHERE profile_id = ?1 ORDER BY folder COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([&db.profile_id], |row| row.get(0))?;
        rows.collect()
    }

    pub fn rename_bookmark_folder(&self, old_name: &str, new_name: &str) -> SqlResult<usize> {
        let clean = new_name.trim();
        if clean.is_empty() || clean.len() > 1024 {
            return Ok(0);
        }
        let db = self.session.lock();
        db.conn.execute(
            "UPDATE bookmarks SET folder = ?1 WHERE profile_id = ?2 AND folder = ?3",
            params![clean, db.profile_id, old_name],
        )
    }

    pub fn delete_bookmark_folder(&self, folder: &str) -> SqlResult<usize> {
        let db = self.session.lock();
        db.conn.execute(
            "UPDATE bookmarks SET folder = ?1 WHERE profile_id = ?2 AND folder = ?3",
            params!["Other Bookmarks", db.profile_id, folder],
        )
    }

    fn bookmarks_in_folder(&self, folder: Option<&str>) -> SqlResult<Vec<BookmarkRecord>> {
        let db = self.session.lock();
        let mut stmt = db.conn.prepare(
            "SELECT id, url, title, folder, created_at, favicon FROM bookmarks
             WHERE profile_id = ?1 AND (?2 IS NULL OR folder = ?2) ORDER BY created_at",
        )?;
        let rows = stmt.query_map(params![db.profile_id, folder], Self::bookmark_from_row)?;
        rows.collect()
    }

    pub fn update_bookmark_favicon(&self, url: &str, favicon: &str) -> SqlResult<()> {
        let db = self.session.lock();
        db.conn.execute(
            "UPDATE bookmarks SET favicon = ?1 WHERE profile_id = ?2 AND url = ?3",
            params![favicon, db.profile_id, url],
        )?;
        Ok(())
    }

    pub fn record_download(
        &self,
        id: &str,
        filename: &str,
        url: &str,
        target_path: &str,
        status: &str,
    ) -> SqlResult<()> {
        self.record_download_full(id, filename, url, target_path, status, 0, "", "")
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_download_full(
        &self,
        id: &str,
        filename: &str,
        url: &str,
        target_path: &str,
        status: &str,
        bytes_total: i64,
        mime_type: &str,
        source_page: &str,
    ) -> SqlResult<()> {
        let db = self.session.lock();
        db.conn.execute(
            "INSERT OR REPLACE INTO downloads
             (profile_id, id, filename, url, target_path, file_size, status, created_at, bytes_received, bytes_total, mime_type, source_page, error_message)
             VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?7, 0, ?8, ?9, ?10, '')",
            params![
                db.profile_id,
                id,
                filename,
                url,
                target_path,
                status,
                Utc::now().timestamp_millis(),
                bytes_total,
                mime_type,
                source_page
            ],
        )?;
        Ok(())
    }

    pub fn update_download_progress(
        &self,
        id: &str,
        bytes_received: i64,
        bytes_total: i64,
    ) -> SqlResult<()> {
        let db = self.session.lock();
        db.conn.execute(
            "UPDATE downloads SET bytes_received = ?1, bytes_total = ?2 WHERE profile_id = ?3 AND id = ?4",
            params![bytes_received, bytes_total, db.profile_id, id],
        )?;
        Ok(())
    }

    pub fn update_download_by_id(
        &self,
        id: &str,
        status: &str,
        file_size: i64,
        error_message: &str,
    ) -> SqlResult<()> {
        let db = self.session.lock();
        db.conn.execute(
            "UPDATE downloads SET status = ?1, file_size = ?2, bytes_received = CASE WHEN ?2 > bytes_received THEN ?2 ELSE bytes_received END, error_message = ?3
             WHERE profile_id = ?4 AND id = ?5",
            params![status, file_size, error_message, db.profile_id, id],
        )?;
        Ok(())
    }

    pub fn update_download_status(
        &self,
        url_or_path: &str,
        status: &str,
        file_size: i64,
    ) -> SqlResult<()> {
        let db = self.session.lock();
        db.conn.execute(
            "UPDATE downloads SET status = ?1, file_size = ?2 WHERE rowid = (
                SELECT rowid FROM downloads WHERE profile_id = ?3 AND (url = ?4 OR target_path = ?4)
                ORDER BY created_at DESC, rowid DESC LIMIT 1
             )",
            params![status, file_size, db.profile_id, url_or_path],
        )?;
        Ok(())
    }

    pub fn delete_download(&self, id: &str) -> SqlResult<bool> {
        let db = self.session.lock();
        Ok(db.conn.execute(
            "DELETE FROM downloads WHERE profile_id = ?1 AND id = ?2",
            params![db.profile_id, id],
        )? > 0)
    }

    pub fn clear_completed_downloads(&self) -> SqlResult<usize> {
        let db = self.session.lock();
        db.conn.execute(
            "DELETE FROM downloads WHERE profile_id = ?1 AND status != 'downloading'",
            [&db.profile_id],
        )
    }

    pub fn get_downloads(&self) -> SqlResult<Vec<DownloadRecord>> {
        let db = self.session.lock();
        let mut stmt = db.conn.prepare(
            "SELECT id, filename, url, target_path, file_size, status, created_at, bytes_received, bytes_total, mime_type, source_page, error_message
             FROM downloads WHERE profile_id = ?1 ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([&db.profile_id], |row| {
            Ok(DownloadRecord {
                id: row.get(0)?,
                filename: row.get(1)?,
                url: row.get(2)?,
                target_path: row.get(3)?,
                file_size: row.get(4)?,
                status: row.get(5)?,
                created_at: row.get(6)?,
                bytes_received: row.get(7)?,
                bytes_total: row.get(8)?,
                mime_type: row.get(9)?,
                source_page: row.get(10)?,
                error_message: row.get(11)?,
            })
        })?;
        rows.collect()
    }

    pub fn get_omnibox_suggestions(&self, query: &str) -> SqlResult<Vec<OmniboxMatch>> {
        let clean = query.trim();
        if clean.is_empty() {
            return Ok(Vec::new());
        }
        let db = self.session.lock();
        let mut stmt = db.conn.prepare(
            "WITH saved AS (
                SELECT url, title FROM bookmarks WHERE profile_id = ?1 AND (url LIKE ?2 ESCAPE '\\' OR title LIKE ?2 ESCAPE '\\')
                ORDER BY created_at DESC LIMIT 3
            ), visited AS (
                SELECT url, title FROM recent_history
                WHERE profile_id = ?1 AND (url LIKE ?2 ESCAPE '\\' OR title LIKE ?2 ESCAPE '\\')
                AND url NOT IN (SELECT url FROM saved)
                ORDER BY visit_count DESC, visit_time DESC LIMIT 4
            )
            SELECT url, title, 'bookmark' FROM saved UNION ALL SELECT url, title, 'history' FROM visited",
        )?;
        let rows = stmt.query_map(
            params![db.profile_id, format!("%{}%", escape_like(clean))],
            |row| {
                Ok(OmniboxMatch {
                    url: row.get(0)?,
                    title: row.get(1)?,
                    match_type: row.get(2)?,
                })
            },
        )?;
        rows.collect()
    }

    pub fn get_setting(&self, key: &str, default_val: &str) -> String {
        let permission_setting = Self::is_permission_setting(key);
        if !permission_setting {
            let profile_id = self.session.lock().profile_id.clone();
            if let Some((value, cached_at)) = self
                .settings_cache
                .read()
                .get(&(profile_id, key.to_owned()))
            {
                if cached_at.elapsed() < Duration::from_millis(200) {
                    return value.clone().unwrap_or_else(|| default_val.to_owned());
                }
            }
        }
        let (profile_id, value) = {
            let db = self.session.lock();
            let profile_id = db.profile_id.clone();
            let value = db
                .conn
                .query_row(
                    "SELECT value FROM settings WHERE profile_id = ?1 AND key = ?2",
                    params![db.profile_id, key],
                    |row| row.get(0),
                )
                .optional()
                .unwrap_or_default();
            (profile_id, value)
        };
        if !permission_setting {
            self.cache_setting(&profile_id, key, value.clone());
        }
        value.unwrap_or_else(|| default_val.to_owned())
    }

    pub fn get_optional_setting(&self, key: &str) -> SqlResult<Option<String>> {
        let db = self.session.lock();
        let profile_id = db.profile_id.clone();
        let value = db
            .conn
            .query_row(
                "SELECT value FROM settings WHERE profile_id = ?1 AND key = ?2",
                params![db.profile_id, key],
                |row| row.get(0),
            )
            .optional()?;
        drop(db);
        self.cache_setting(&profile_id, key, value.clone());
        Ok(value)
    }

    pub fn get_or_insert_setting(&self, key: &str, value: &str) -> SqlResult<String> {
        let mut db = self.session.lock();
        let profile = db.profile_id.clone();
        let tx = db
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO settings (profile_id, key, value) VALUES (?1, ?2, ?3)
             ON CONFLICT(profile_id, key) DO NOTHING",
            params![profile, key, value],
        )?;
        let stored: String = tx.query_row(
            "SELECT value FROM settings WHERE profile_id = ?1 AND key = ?2",
            params![profile, key],
            |row| row.get(0),
        )?;
        tx.commit()?;
        drop(db);
        self.cache_setting(&profile, key, Some(stored.clone()));
        Ok(stored)
    }

    pub fn secure_secret_ids(&self, category: &str) -> SqlResult<Vec<String>> {
        let db = self.session.lock();
        let mut statement = db.conn.prepare(
            "SELECT identifier FROM secure_vault WHERE profile_id = ?1 AND category = ?2 ORDER BY created_at",
        )?;
        let rows = statement.query_map(params![db.profile_id, category], |row| row.get(0))?;
        rows.collect()
    }

    pub fn has_secure_secrets(&self) -> SqlResult<bool> {
        let db = self.session.lock();
        db.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM secure_vault WHERE profile_id = ?1)",
            [&db.profile_id],
            |row| row.get(0),
        )
    }

    pub fn set_setting(&self, key: &str, value: &str) -> SqlResult<()> {
        let db = self.session.lock();
        let profile_id = db.profile_id.clone();
        db.conn.execute(
            "INSERT INTO settings (profile_id, key, value) VALUES (?1, ?2, ?3)
             ON CONFLICT(profile_id, key) DO UPDATE SET value = excluded.value",
            params![db.profile_id, key, value],
        )?;
        drop(db);
        self.cache_setting(&profile_id, key, Some(value.to_owned()));
        Ok(())
    }

    pub fn settings_with_prefix(&self, prefix: &str) -> SqlResult<Vec<(String, String)>> {
        let db = self.session.lock();
        let mut statement = db.conn.prepare(
            "SELECT key, value FROM settings WHERE profile_id = ?1 AND substr(key, 1, length(?2)) = ?2 ORDER BY key",
        )?;
        let rows = statement.query_map(params![db.profile_id, prefix], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;
        rows.collect()
    }

    pub fn remove_setting(&self, key: &str) -> SqlResult<()> {
        let db = self.session.lock();
        let profile_id = db.profile_id.clone();
        db.conn.execute(
            "DELETE FROM settings WHERE profile_id = ?1 AND key = ?2",
            params![db.profile_id, key],
        )?;
        drop(db);
        self.cache_setting(&profile_id, key, None);
        Ok(())
    }

    pub fn record_shield_blocks(&self, counts: &[(String, usize)]) -> SqlResult<()> {
        let mut db = self.session.lock();
        let profile = db.profile_id.clone();
        let transaction = db.conn.transaction()?;
        {
            let mut insert = transaction.prepare_cached(
                "INSERT INTO shield_stats (profile_id, blocked_domain, timestamp, action) VALUES (?1, ?2, ?3, 'blocked')",
            )?;
            let timestamp = Utc::now().timestamp_millis();
            for (domain, count) in counts {
                for _ in 0..*count {
                    insert.execute(params![profile, domain, timestamp])?;
                }
            }
        }
        transaction.commit()
    }

    pub fn get_shield_total_blocked(&self) -> i64 {
        let db = self.session.lock();
        db.conn
            .query_row(
                "SELECT COUNT(*) FROM shield_stats WHERE profile_id = ?1",
                [&db.profile_id],
                |r| r.get(0),
            )
            .unwrap_or(0)
    }

    pub fn get_shield_top_domains(&self, limit: usize) -> SqlResult<Vec<(String, i64)>> {
        let db = self.session.lock();
        let mut stmt = db.conn.prepare(
            "SELECT blocked_domain, COUNT(*) AS cnt FROM shield_stats
             WHERE profile_id = ?1 GROUP BY blocked_domain ORDER BY cnt DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(
            params![db.profile_id, i64::try_from(limit).unwrap_or(20)],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        rows.collect()
    }

    pub fn get_custom_block_rules(&self) -> SqlResult<Vec<String>> {
        let db = self.session.lock();
        let mut stmt = db
            .conn
            .prepare("SELECT rule FROM custom_block_rules WHERE profile_id = ?1 ORDER BY rule")?;
        let rows = stmt.query_map([&db.profile_id], |row| row.get(0))?;
        rows.collect()
    }

    pub fn add_custom_block_rule(&self, rule: &str) -> SqlResult<()> {
        let db = self.session.lock();
        db.conn.execute(
            "INSERT OR IGNORE INTO custom_block_rules (profile_id, rule, created_at)
             VALUES (?1, ?2, ?3)",
            params![db.profile_id, rule, Utc::now().timestamp_millis()],
        )?;
        Ok(())
    }

    pub fn remove_custom_block_rule(&self, rule: &str) -> SqlResult<bool> {
        let db = self.session.lock();
        Ok(db.conn.execute(
            "DELETE FROM custom_block_rules WHERE profile_id = ?1 AND rule = ?2",
            params![db.profile_id, rule],
        )? > 0)
    }

    pub fn get_profiles(&self) -> SqlResult<Vec<ProfileRecord>> {
        let db = self.session.lock();
        let mut stmt = db.conn.prepare(
            "SELECT id, name, email, avatar_url, badge, color, id = ?1 AS selected, created_at
             FROM profiles ORDER BY selected DESC, created_at, id",
        )?;
        let rows = stmt.query_map([&db.profile_id], Self::read_profile)?;
        rows.collect()
    }

    fn read_profile(row: &rusqlite::Row<'_>) -> SqlResult<ProfileRecord> {
        Ok(ProfileRecord {
            id: row.get(0)?,
            name: row.get(1)?,
            email: row.get(2)?,
            avatar_url: row.get(3)?,
            badge: row.get(4)?,
            color: row.get(5)?,
            is_active: row.get(6)?,
            created_at: row.get(7)?,
        })
    }

    pub fn get_active_profile(&self) -> SqlResult<Option<ProfileRecord>> {
        let db = self.session.lock();
        db.conn.query_row(
            "SELECT id, name, email, avatar_url, badge, color, 1, created_at FROM profiles WHERE id = ?1",
            [&db.profile_id],
            Self::read_profile,
        ).optional()
    }

    pub fn select_session_profile(&self, id: &str) -> SqlResult<()> {
        let mut db = self.session.lock();
        let profile: String =
            db.conn
                .query_row("SELECT id FROM profiles WHERE id = ?1", [id], |row| {
                    row.get(0)
                })?;
        db.profile_id = profile;
        drop(db);
        self.settings_cache.write().clear();
        Ok(())
    }

    pub fn switch_profile(&self, id: &str) -> SqlResult<()> {
        self.set_default_profile(id)?;
        self.select_session_profile(id)
    }

    pub fn set_default_profile(&self, id: &str) -> SqlResult<()> {
        let mut db = self.session.lock();
        let tx = db
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute("UPDATE profiles SET is_active = 0 WHERE is_active = 1", [])?;
        if tx.execute("UPDATE profiles SET is_active = 1 WHERE id = ?1", [id])? != 1 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        tx.commit()
    }

    pub fn add_profile(
        &self,
        name: &str,
        email: &str,
        badge: &str,
        color: &str,
    ) -> SqlResult<ProfileRecord> {
        let mut db = self.session.lock();
        let tx = db.conn.transaction()?;
        let id = format!("prof-{}", Uuid::new_v4());
        let now = Utc::now().timestamp_millis();
        tx.execute(
            "INSERT INTO profiles (id, name, email, avatar_url, badge, color, is_active, created_at)
             VALUES (?1, ?2, ?3, '', ?4, ?5, 0, ?6)",
            params![id, name, email, badge, color, now],
        )?;
        Self::seed_settings(&tx, Some(&id))?;
        tx.commit()?;
        Ok(ProfileRecord {
            id,
            name: name.to_string(),
            email: email.to_string(),
            avatar_url: String::new(),
            badge: badge.to_string(),
            color: color.to_string(),
            is_active: false,
            created_at: now,
        })
    }

    pub fn update_profile(
        &self,
        id: &str,
        name: &str,
        email: &str,
        badge: &str,
        color: &str,
    ) -> SqlResult<()> {
        let db = self.session.lock();
        db.conn.execute(
            "UPDATE profiles SET name = ?1, email = ?2, badge = ?3, color = ?4 WHERE id = ?5",
            params![name, email, badge, color, id],
        )?;
        Ok(())
    }

    pub fn delete_profile(&self, id: &str) -> SqlResult<bool> {
        let mut db = self.session.lock();
        if db.profile_id == id {
            return Ok(false);
        }
        let profile = db.profile_id.clone();
        let tx = db.conn.transaction()?;
        let count: i64 = tx.query_row("SELECT COUNT(*) FROM profiles", [], |r| r.get(0))?;
        if count <= 1 {
            return Ok(false);
        }
        for table in [
            "history",
            "bookmarks",
            "downloads",
            "settings",
            "shield_stats",
            "secure_vault",
            "tab_groups",
            "open_tabs",
            "closed_tabs",
            "custom_block_rules",
        ] {
            tx.execute(&format!("DELETE FROM {table} WHERE profile_id = ?1"), [id])?;
        }
        let removed = tx.execute("DELETE FROM profiles WHERE id = ?1", [id])? > 0;
        tx.execute(
            "UPDATE profiles SET is_active = 1 WHERE id = ?1 AND NOT EXISTS
             (SELECT 1 FROM profiles WHERE is_active = 1)",
            [&profile],
        )?;
        tx.commit()?;
        Ok(removed)
    }

    pub fn save_secure_secret(
        &self,
        category: &str,
        identifier: &str,
        plaintext: &[u8],
        crypto: &VaultCrypto,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let ciphertext = crypto.encrypt(plaintext)?;
        let db = self.session.lock();
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().timestamp_millis();
        db.conn.execute(
            "INSERT INTO secure_vault (profile_id, id, category, identifier, ciphertext, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
             ON CONFLICT(profile_id, category, identifier) DO UPDATE SET ciphertext = excluded.ciphertext, updated_at = excluded.updated_at",
            params![db.profile_id, id, category, identifier, ciphertext, now],
        )?;
        Ok(())
    }

    pub fn get_secure_secret(
        &self,
        category: &str,
        identifier: &str,
        crypto: &VaultCrypto,
    ) -> Result<Option<Vec<u8>>, Box<dyn std::error::Error>> {
        let db = self.session.lock();
        let data: Option<Vec<u8>> = db.conn.query_row(
            "SELECT ciphertext FROM secure_vault WHERE profile_id = ?1 AND category = ?2 AND identifier = ?3",
            params![db.profile_id, category, identifier],
            |row| row.get(0),
        ).optional()?;
        Ok(data.map(|cipher| crypto.decrypt(&cipher)).transpose()?)
    }

    pub fn delete_secure_secret(&self, category: &str, identifier: &str) -> SqlResult<bool> {
        let db = self.session.lock();
        let count = db.conn.execute(
            "DELETE FROM secure_vault WHERE profile_id = ?1 AND category = ?2 AND identifier = ?3",
            params![db.profile_id, category, identifier],
        )?;
        Ok(count > 0)
    }

    pub fn save_open_tabs(&self, tabs: &[OpenTabRecord], profile_id: &str) -> SqlResult<()> {
        self.save_open_tabs_for_window(tabs, profile_id, "main")
    }

    pub fn save_open_tabs_for_window(
        &self,
        tabs: &[OpenTabRecord],
        profile_id: &str,
        window_id: &str,
    ) -> SqlResult<()> {
        let mut db = self.session.lock();
        if profile_id != db.profile_id || tabs.iter().any(|tab| tab.profile_id != profile_id) {
            return Err(rusqlite::Error::InvalidParameterName("profile_id".into()));
        }
        let tx = db.conn.transaction()?;
        tx.execute(
            "DELETE FROM open_tabs WHERE profile_id = ?1 AND window_id = ?2",
            params![profile_id, window_id],
        )?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO open_tabs (id, profile_id, window_id, url, title, favicon, pinned, tab_order, group_id, is_active, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            )?;
            for (idx, tab) in tabs.iter().enumerate() {
                let order = i32::try_from(idx)
                    .map_err(|_| rusqlite::Error::InvalidParameterName("tab_order".into()))?;
                stmt.execute(params![
                    tab.id,
                    profile_id,
                    window_id,
                    tab.url,
                    tab.title,
                    tab.favicon,
                    tab.pinned,
                    order,
                    tab.group_id,
                    tab.is_active,
                    tab.created_at,
                ])?;
            }
        }
        tx.commit()
    }

    pub fn get_open_tabs(&self, profile_id: Option<&str>) -> SqlResult<Vec<OpenTabRecord>> {
        self.get_open_tabs_for_window(profile_id, "main")
    }

    pub fn get_open_tabs_for_window(
        &self,
        profile_id: Option<&str>,
        window_id: &str,
    ) -> SqlResult<Vec<OpenTabRecord>> {
        let db = self.session.lock();
        if profile_id.is_some_and(|id| id != db.profile_id) {
            return Err(rusqlite::Error::InvalidParameterName("profile_id".into()));
        }
        let mut stmt = db.conn.prepare(
            "SELECT id, profile_id, url, title, favicon, pinned, tab_order, group_id, is_active, created_at
             FROM open_tabs WHERE profile_id = ?1 AND window_id = ?2 ORDER BY tab_order",
        )?;
        let rows = stmt.query_map(params![&db.profile_id, window_id], |row| {
            Ok(OpenTabRecord {
                id: row.get(0)?,
                profile_id: row.get(1)?,
                url: row.get(2)?,
                title: row.get(3)?,
                favicon: row.get(4)?,
                pinned: row.get(5)?,
                tab_order: row.get(6)?,
                group_id: row.get(7)?,
                is_active: row.get(8)?,
                created_at: row.get(9)?,
            })
        })?;
        rows.collect()
    }

    pub fn push_closed_tab(&self, tab: &OpenTabRecord) -> SqlResult<()> {
        let mut db = self.session.lock();
        let profile = db.profile_id.clone();
        let tx = db.conn.transaction()?;
        tx.execute(
            "INSERT INTO closed_tabs (profile_id, url, title, favicon, group_id, tab_order, closed_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                profile,
                tab.url,
                tab.title,
                tab.favicon,
                tab.group_id,
                tab.tab_order,
                Utc::now().timestamp_millis()
            ],
        )?;
        tx.execute(
            "DELETE FROM closed_tabs WHERE profile_id = ?1 AND id NOT IN (
                SELECT id FROM closed_tabs WHERE profile_id = ?1 ORDER BY id DESC LIMIT 50
             )",
            [&profile],
        )?;
        tx.commit()
    }

    pub fn pop_closed_tab(&self) -> SqlResult<Option<ClosedTabRecord>> {
        let mut db = self.session.lock();
        let profile = db.profile_id.clone();
        let tx = db.conn.transaction()?;
        let row = tx
            .query_row(
                "SELECT id, profile_id, url, title, favicon, group_id, tab_order, closed_at
                 FROM closed_tabs WHERE profile_id = ?1 ORDER BY id DESC LIMIT 1",
                [&profile],
                |row| {
                    Ok(ClosedTabRecord {
                        id: row.get(0)?,
                        profile_id: row.get(1)?,
                        url: row.get(2)?,
                        title: row.get(3)?,
                        favicon: row.get(4)?,
                        group_id: row.get(5)?,
                        tab_order: row.get(6)?,
                        closed_at: row.get(7)?,
                    })
                },
            )
            .optional()?;
        if let Some(ref item) = row {
            tx.execute("DELETE FROM closed_tabs WHERE id = ?1", [item.id])?;
        }
        tx.commit()?;
        Ok(row)
    }

    pub fn get_closed_tabs(&self, limit: usize) -> SqlResult<Vec<ClosedTabRecord>> {
        let db = self.session.lock();
        let mut stmt = db.conn.prepare(
            "SELECT id, profile_id, url, title, favicon, group_id, tab_order, closed_at
             FROM closed_tabs WHERE profile_id = ?1 ORDER BY id DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(
            params![db.profile_id, i64::try_from(limit).unwrap_or(20)],
            |row| {
                Ok(ClosedTabRecord {
                    id: row.get(0)?,
                    profile_id: row.get(1)?,
                    url: row.get(2)?,
                    title: row.get(3)?,
                    favicon: row.get(4)?,
                    group_id: row.get(5)?,
                    tab_order: row.get(6)?,
                    closed_at: row.get(7)?,
                })
            },
        )?;
        rows.collect()
    }

    pub fn get_tab_groups(&self) -> SqlResult<Vec<TabGroupRecord>> {
        let db = self.session.lock();
        let mut stmt = db.conn.prepare(
            "SELECT id, title, color, collapsed, created_at FROM tab_groups WHERE profile_id = ?1 ORDER BY created_at",
        )?;
        let rows = stmt.query_map([&db.profile_id], |row| {
            Ok(TabGroupRecord {
                id: row.get(0)?,
                title: row.get(1)?,
                color: row.get(2)?,
                collapsed: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;
        rows.collect()
    }

    pub fn save_tab_group(&self, group: &TabGroupRecord) -> SqlResult<()> {
        let db = self.session.lock();
        db.conn.execute(
            "INSERT INTO tab_groups (profile_id, id, title, color, collapsed, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(profile_id, id) DO UPDATE SET title = excluded.title, color = excluded.color, collapsed = excluded.collapsed",
            params![db.profile_id, group.id, group.title, group.color, group.collapsed, group.created_at],
        )?;
        Ok(())
    }

    pub fn delete_tab_group(&self, group_id: &str) -> SqlResult<()> {
        let mut db = self.session.lock();
        let Session { conn, profile_id } = &mut *db;
        let tx = conn.transaction()?;
        tx.execute(
            "DELETE FROM tab_groups WHERE profile_id = ?1 AND id = ?2",
            params![profile_id.as_str(), group_id],
        )?;
        tx.execute(
            "UPDATE open_tabs SET group_id = NULL WHERE profile_id = ?1 AND group_id = ?2",
            params![profile_id.as_str(), group_id],
        )?;
        tx.commit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selecting_a_session_profile_does_not_change_the_default() {
        let dir = std::env::temp_dir().join(format!("nexora-profile-test-{}", Uuid::new_v4()));
        {
            let first = NexoraDatabase::init(Some(dir.clone())).unwrap();
            let original = first.get_active_profile().unwrap().unwrap().id;
            let other = first.add_profile("Other", "", "", "blue").unwrap().id;
            first.select_session_profile(&other).unwrap();
            first.set_setting("theme", "dark").unwrap();
            let second = NexoraDatabase::init(Some(dir.clone())).unwrap();
            assert_eq!(second.get_active_profile().unwrap().unwrap().id, original);
            assert_eq!(second.get_setting("theme", "system"), "system");
            assert!(first.select_session_profile("missing").is_err());
            assert_eq!(first.get_active_profile().unwrap().unwrap().id, other);
        }
        std::fs::remove_file(dir.join("nexora.db")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn cached_settings_follow_profile_changes_and_mutations() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        let original = db.get_active_profile().unwrap().unwrap().id;
        let other = db.add_profile("Other", "", "", "blue").unwrap().id;
        db.set_setting("theme", "dark").unwrap();
        assert_eq!(db.get_setting("theme", "system"), "dark");
        db.select_session_profile(&other).unwrap();
        assert_eq!(db.get_setting("theme", "system"), "system");
        db.set_setting("theme", "light").unwrap();
        assert_eq!(db.get_setting("theme", "system"), "light");
        db.select_session_profile(&original).unwrap();
        assert_eq!(db.get_setting("theme", "system"), "dark");
        db.remove_setting("theme").unwrap();
        assert_eq!(db.get_setting("theme", "system"), "system");
    }

    #[test]
    fn permission_decisions_are_fresh_across_database_instances() {
        let dir =
            std::env::temp_dir().join(format!("nexora-permission-cache-test-{}", Uuid::new_v4()));
        {
            let first = NexoraDatabase::init(Some(dir.clone())).unwrap();
            let second = NexoraDatabase::init(Some(dir.clone())).unwrap();
            let firewall = crate::security::PermissionFirewall::new();
            let origin = "https://example.org";

            firewall
                .set(
                    &first,
                    origin,
                    crate::security::PermissionKind::Camera,
                    crate::security::PermissionState::Allow,
                )
                .unwrap();
            assert_eq!(
                firewall.state(&second, origin, crate::security::PermissionKind::Camera),
                Some(crate::security::PermissionState::Allow)
            );

            firewall
                .set(
                    &first,
                    origin,
                    crate::security::PermissionKind::Camera,
                    crate::security::PermissionState::Deny,
                )
                .unwrap();
            assert_eq!(
                firewall.state(&second, origin, crate::security::PermissionKind::Camera),
                Some(crate::security::PermissionState::Deny)
            );

            firewall
                .set_default(
                    &first,
                    crate::security::PermissionKind::Microphone,
                    crate::security::PermissionState::Deny,
                )
                .unwrap();
            assert_eq!(
                firewall.state(
                    &second,
                    "https://other.example",
                    crate::security::PermissionKind::Microphone
                ),
                Some(crate::security::PermissionState::Deny)
            );

            firewall
                .set_default(
                    &first,
                    crate::security::PermissionKind::Microphone,
                    crate::security::PermissionState::Prompt,
                )
                .unwrap();
            assert_eq!(
                firewall.state(
                    &second,
                    "https://other.example",
                    crate::security::PermissionKind::Microphone
                ),
                Some(crate::security::PermissionState::Prompt)
            );
        }
        std::fs::remove_file(dir.join("nexora.db")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn deleting_visits_preserves_other_visits_and_profiles() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        let original = db.get_active_profile().unwrap().unwrap().id;
        for title in ["First", "Second", "Third"] {
            db.record_visit("https://example.org/", title, "default")
                .unwrap();
        }
        let visits = db.visits("", 10).unwrap();
        assert_eq!(visits.len(), 3);
        db.delete_history_item(visits[1].id).unwrap();
        assert_eq!(db.visits("", 10).unwrap().len(), 2);
        let other = db.add_profile("Work", "", "", "blue").unwrap();
        db.set_default_profile(&other.id).unwrap();
        assert_eq!(db.get_active_profile().unwrap().unwrap().id, original);
        db.select_session_profile(&other.id).unwrap();
        db.delete_visits(&[visits[0].id, visits[2].id]).unwrap();
        db.select_session_profile(&original).unwrap();
        assert_eq!(db.visits("", 10).unwrap().len(), 2);
        db.delete_visits(&[visits[0].id, visits[2].id]).unwrap();
        assert!(db.visits("", 10).unwrap().is_empty());
    }

    #[test]
    fn history_and_omnibox_search_treat_like_metacharacters_literally() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        db.record_visit("https://example.org/100%_ready", "100%_ready", "default")
            .unwrap();
        db.record_visit("https://example.org/100xready", "100xready", "default")
            .unwrap();
        assert_eq!(db.query_history("%", 10).unwrap().len(), 1);
        assert_eq!(db.query_history("_", 10).unwrap().len(), 1);
        assert_eq!(db.get_omnibox_suggestions("%").unwrap().len(), 1);
        assert_eq!(db.get_omnibox_suggestions("_").unwrap().len(), 1);
    }

    #[test]
    fn batched_shield_statistics_are_scoped_to_the_profile() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        db.record_shield_blocks(&[("one.example".into(), 3), ("two.example".into(), 2)])
            .unwrap();
        assert_eq!(db.get_shield_total_blocked(), 5);
        let other = db.add_profile("Other", "", "", "blue").unwrap();
        db.switch_profile(&other.id).unwrap();
        assert_eq!(db.get_shield_total_blocked(), 0);
    }

    #[test]
    fn profiles_isolate_browsing_data_and_reused_tab_ids() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        assert_eq!(db.get_profiles().unwrap().len(), 1);
        let first = db.get_active_profile().unwrap().unwrap();
        assert!(first.email.is_empty());
        let second = db.add_profile("Work", "", "", "red").unwrap();
        let url = "https://example.org/private";
        db.record_visit(url, "Home", "personal").unwrap();
        db.add_bookmark(url, "Home", "Bookmarks Bar").unwrap();
        db.record_download("1", "a", url, "a", "downloading")
            .unwrap();
        db.record_shield_blocks(&[("blocked.example".into(), 1)])
            .unwrap();
        db.set_setting("online", "true").unwrap();
        let mut group = TabGroupRecord {
            id: "g".into(),
            title: "Home".into(),
            color: "blue".into(),
            collapsed: false,
            created_at: 1,
        };
        db.save_tab_group(&group).unwrap();
        let mut tab = OpenTabRecord {
            id: "tab-1".into(),
            profile_id: first.id.clone(),
            url: url.into(),
            title: "Home".into(),
            favicon: String::new(),
            pinned: false,
            tab_order: 0,
            group_id: Some(group.id.clone()),
            is_active: true,
            created_at: 1,
        };
        db.save_open_tabs(std::slice::from_ref(&tab), &first.id)
            .unwrap();
        db.switch_profile(&second.id).unwrap();
        assert!(db.switch_profile("missing").is_err());
        assert_eq!(db.get_active_profile().unwrap().unwrap().id, second.id);
        assert!(db.get_bookmarks().unwrap().is_empty());
        assert!(db.get_bookmarks_bar().unwrap().is_empty());
        assert!(db.query_history("", 10).unwrap().is_empty());
        assert!(db.get_omnibox_suggestions("example").unwrap().is_empty());
        assert!(db.get_downloads().unwrap().is_empty());
        assert_eq!(db.get_shield_total_blocked(), 0);
        assert_eq!(db.get_setting("online", "false"), "false");
        assert!(db.get_tab_groups().unwrap().is_empty());
        assert!(db.get_open_tabs(None).unwrap().is_empty());
        assert!(db.get_open_tabs(Some(&first.id)).is_err());
        assert!(db
            .save_open_tabs(std::slice::from_ref(&tab), &second.id)
            .is_err());

        tab.profile_id = second.id.clone();
        tab.title = "Work".into();
        group.title = "Work".into();
        db.save_tab_group(&group).unwrap();
        db.save_open_tabs(&[tab], &second.id).unwrap();
        db.add_bookmark(url, "Work", "Other").unwrap();
        db.record_download("1", "b", url, "b", "downloading")
            .unwrap();
        db.record_visit(url, "Work", "work").unwrap();
        db.clear_browsing_data(0, true, true).unwrap();
        db.remove_bookmark(url).unwrap();
        db.delete_tab_group("g").unwrap();
        assert_eq!(db.get_open_tabs(None).unwrap()[0].group_id, None);
        db.switch_profile(&first.id).unwrap();
        assert_eq!(db.get_bookmarks_bar().unwrap()[0].title, "Home");
        assert_eq!(db.get_downloads().unwrap()[0].filename, "a");
        assert_eq!(db.query_history("", 10).unwrap()[0].title, "Home");
        assert_eq!(db.get_tab_groups().unwrap()[0].title, "Home");
        assert_eq!(
            db.get_open_tabs(None).unwrap()[0].group_id.as_deref(),
            Some("g")
        );
    }

    #[test]
    fn clearing_a_time_range_keeps_earlier_visits_to_the_same_url() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        let url = "https://example.org/";
        db.record_visit(url, "Earlier", "local").unwrap();
        db.record_download("old", "a", url, "a", "completed")
            .unwrap();
        let earlier = Utc::now().timestamp_millis() - 7_200_000;
        {
            let db = db.session.lock();
            db.conn
                .execute("UPDATE history SET visit_time = ?1", [earlier])
                .unwrap();
            db.conn
                .execute("UPDATE downloads SET created_at = ?1", [earlier])
                .unwrap();
        }
        db.record_visit(url, "Latest", "local").unwrap();
        db.record_download("new", "b", url, "b", "downloading")
            .unwrap();
        db.update_download_status("b", "completed", 123).unwrap();
        assert!(db.clear_browsing_data(-1, true, true).is_err());
        assert!(db.clear_browsing_data(i64::MAX, true, true).is_err());
        assert_eq!(db.query_history("", 10).unwrap()[0].visit_count, 2);
        db.clear_browsing_data(1, true, false).unwrap();
        let remaining = db.query_history("", 10).unwrap();
        assert_eq!(remaining[0].title, "Earlier");
        assert_eq!(remaining[0].visit_count, 1);
        let downloads = db.get_downloads().unwrap();
        assert_eq!(downloads.len(), 2);
        assert_eq!(downloads[0].file_size, 123);
        db.clear_browsing_data(1, false, true).unwrap();
        let downloads = db.get_downloads().unwrap();
        assert_eq!(downloads.len(), 1);
        assert_eq!(downloads[0].id, "old");
        db.clear_browsing_data(0, true, true).unwrap();
        assert!(db.query_history("", 10).unwrap().is_empty());
        assert!(db.get_downloads().unwrap().is_empty());
    }

    #[test]
    fn migration_preserves_existing_owners_and_settings_across_windows() {
        let dir = std::env::temp_dir().join(format!("nexora_test_{}", Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("nexora.db");
        let legacy = Connection::open(&path).unwrap();
        legacy.execute_batch(
            "CREATE TABLE profiles (id TEXT PRIMARY KEY, name TEXT, email TEXT, avatar_url TEXT DEFAULT '',
             badge TEXT, color TEXT DEFAULT 'red', is_active INTEGER DEFAULT 0, created_at INTEGER);
             INSERT INTO profiles VALUES ('a', 'Home', '', '', '', 'red', 0, 1), ('b', 'Work', '', '', '', 'blue', 1, 2);
             CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT);
             INSERT INTO settings VALUES ('show_bookmarks_bar', 'true');
             CREATE TABLE bookmarks (id TEXT PRIMARY KEY, url TEXT UNIQUE, title TEXT, folder TEXT, created_at INTEGER, favicon TEXT);
             INSERT INTO bookmarks VALUES ('old', 'https://www.rust-lang.org', 'Saved', 'Bookmarks Bar', 1, NULL);
             CREATE TABLE history (id INTEGER PRIMARY KEY, url TEXT, title TEXT, visit_time INTEGER, visit_count INTEGER, space_id TEXT);
             INSERT INTO history VALUES (12, 'https://example.org', 'Legacy', 100, 7, 'default');
             CREATE TABLE open_tabs (id TEXT PRIMARY KEY, profile_id TEXT, url TEXT, title TEXT, favicon TEXT, pinned INTEGER,
             tab_order INTEGER, group_id TEXT, is_active INTEGER, created_at INTEGER);
             INSERT INTO open_tabs VALUES ('tab-1', 'a', 'https://example.org', 'Home', '', 0, 0, 'g', 1, 100);
             CREATE TABLE tab_groups (id TEXT PRIMARY KEY, title TEXT, color TEXT, collapsed INTEGER, created_at INTEGER);
             INSERT INTO tab_groups VALUES ('g', 'Home', 'red', 0, 100);"
        ).unwrap();
        drop(legacy);
        {
            let work = NexoraDatabase::init(Some(dir.clone())).unwrap();
            assert_eq!(work.db_path, path);
            assert_eq!(work.get_active_profile().unwrap().unwrap().id, "b");
            assert_eq!(work.get_setting("show_bookmarks_bar", ""), "true");
            assert_eq!(work.get_bookmarks_bar().unwrap()[0].id, "old");
            assert_eq!(work.query_history("", 10).unwrap()[0].visit_count, 7);
            assert!(work.get_tab_groups().unwrap().is_empty());
            let home = NexoraDatabase::init(Some(dir.clone())).unwrap();
            home.switch_profile("a").unwrap();
            assert!(home.get_bookmarks().unwrap().is_empty());
            assert_eq!(home.get_open_tabs(None).unwrap()[0].title, "Home");
            assert_eq!(home.get_tab_groups().unwrap()[0].title, "Home");
            work.record_visit("https://example.org", "Work", "default")
                .unwrap();
            assert!(home.query_history("", 10).unwrap().is_empty());
            assert_eq!(work.query_history("", 10).unwrap()[0].visit_count, 8);
            assert!(home.switch_profile("missing").is_err());
        }
        let reopened = NexoraDatabase::init(Some(dir.clone())).unwrap();
        assert_eq!(reopened.get_active_profile().unwrap().unwrap().id, "a");
        assert_eq!(reopened.get_profiles().unwrap().len(), 2);
        drop(reopened);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn failed_upgrade_rolls_back_and_private_databases_never_reopen_a_session() {
        let dir = std::env::temp_dir().join(format!("nexora_test_{}", Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("nexora.db");
        let old = Connection::open(&path).unwrap();
        old.execute_batch(
            "CREATE TABLE settings (key TEXT PRIMARY KEY);
                           INSERT INTO settings VALUES ('preserved');",
        )
        .unwrap();
        drop(old);
        assert!(NexoraDatabase::init(Some(dir.clone())).is_err());
        let old = Connection::open(&path).unwrap();
        let key: String = old
            .query_row("SELECT key FROM settings", [], |r| r.get(0))
            .unwrap();
        assert_eq!(key, "preserved");
        drop(old);
        fs::remove_dir_all(dir).unwrap();

        let private = NexoraDatabase::init_in_memory().unwrap();
        private
            .record_visit("https://example.org", "Private", "private")
            .unwrap();
        drop(private);
        assert!(NexoraDatabase::init_in_memory()
            .unwrap()
            .query_history("", 10)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn test_sqlite_db_init_and_crud() {
        let temp_dir = std::env::temp_dir().join(format!("nexora_test_{}", Uuid::new_v4()));
        let db = NexoraDatabase::init(Some(temp_dir.clone())).expect("DB init failed");

        db.record_visit(
            "https://github.com/Dardcor/Nexora",
            "Nexora Repo",
            "default",
        )
        .unwrap();
        db.record_visit(
            "https://github.com/Dardcor/Nexora",
            "Nexora Browser",
            "default",
        )
        .unwrap();
        let history = db.query_history("Nexora", 10).unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(db.query_history("Nexora", usize::MAX).unwrap().len(), 1);
        assert_eq!(history[0].visit_count, 2);
        assert_eq!(history[0].title, "Nexora Browser");

        let b_id = db
            .add_bookmark("https://rust-lang.org", "Rust Language", "Bookmarks Bar")
            .unwrap();
        assert!(!b_id.is_empty());
        assert!(db.is_bookmarked("https://rust-lang.org"));
        let bookmarks = db.get_bookmarks().unwrap();
        assert!(bookmarks.iter().any(|b| b.url == "https://rust-lang.org"));

        let suggestions = db.get_omnibox_suggestions("rust").unwrap();
        assert!(!suggestions.is_empty());
        assert_eq!(suggestions[0].match_type, "bookmark");

        db.set_setting("search_engine", "duckduckgo").unwrap();
        let val = db.get_setting("search_engine", "google");
        assert_eq!(val, "duckduckgo");

        db.record_shield_blocks(&[("tracker.analytics.com".into(), 1)])
            .unwrap();
        assert!(db.get_shield_total_blocked() >= 1);

        let profiles = db.get_profiles().unwrap();
        assert!(!profiles.is_empty());
        let active = db.get_active_profile().unwrap();
        assert!(active.is_some());
        assert_eq!(active.unwrap().name, "Person 1");

        let temp_prof = db.add_profile("Temp", "", "", "teal").unwrap();
        assert!(!db.delete_profile("prof-default").unwrap());
        assert!(db.delete_profile(&temp_prof.id).unwrap());

        db.add_bookmark("https://example.net", "Lower Bar", "Bookmarks bar")
            .unwrap();
        let bar_bookmarks = db.get_bookmarks_bar().unwrap();
        assert!(bar_bookmarks
            .iter()
            .any(|b| b.url == "https://rust-lang.org"));
        assert!(bar_bookmarks.iter().any(|b| b.url == "https://example.net"));

        db.record_download_full(
            "dl-1",
            "a.bin",
            "https://example.org/f",
            "a.bin",
            "downloading",
            100,
            "application/octet-stream",
            "https://example.org",
        )
        .unwrap();
        db.record_download_full(
            "dl-2",
            "a (1).bin",
            "https://example.org/f",
            "a (1).bin",
            "downloading",
            200,
            "application/octet-stream",
            "https://example.org",
        )
        .unwrap();
        db.update_download_progress("dl-1", 50, 100).unwrap();
        db.update_download_by_id("dl-1", "completed", 100, "")
            .unwrap();
        let dls = db.get_downloads().unwrap();
        assert_eq!(
            dls.iter().find(|d| d.id == "dl-1").unwrap().status,
            "completed"
        );
        assert_eq!(
            dls.iter().find(|d| d.id == "dl-2").unwrap().status,
            "downloading"
        );
        assert!(db.clear_completed_downloads().unwrap() >= 1);
        assert!(db.delete_download("dl-2").unwrap());

        db.add_custom_block_rule("ads.example.com").unwrap();
        assert_eq!(
            db.get_custom_block_rules().unwrap(),
            vec!["ads.example.com"]
        );
        assert!(db.remove_custom_block_rule("ads.example.com").unwrap());

        let (crypto, _) = VaultCrypto::new_from_passphrase("test_master_passphrase", None).unwrap();
        db.save_secure_secret(
            "credentials",
            "user@example.com",
            b"my_secret_password_123",
            &crypto,
        )
        .unwrap();
        let retrieved = db
            .get_secure_secret("credentials", "user@example.com", &crypto)
            .unwrap();
        assert_eq!(retrieved, Some(b"my_secret_password_123".to_vec()));

        db.clear_browsing_data(0, true, false).unwrap();
        let history_after = db.query_history("Nexora", 10).unwrap();
        assert!(history_after.is_empty());

        let group = TabGroupRecord {
            id: "group-work".to_string(),
            title: "Work".to_string(),
            color: "#4285f4".to_string(),
            collapsed: false,
            created_at: 1000,
        };
        db.save_tab_group(&group).unwrap();
        let groups = db.get_tab_groups().unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].title, "Work");

        let test_tabs = vec![
            OpenTabRecord {
                id: "tab-1".to_string(),
                profile_id: "prof-default".to_string(),
                url: "https://github.com/Dardcor/Nexora".to_string(),
                title: "Nexora".to_string(),
                favicon: "".to_string(),
                pinned: true,
                tab_order: 0,
                group_id: Some("group-work".to_string()),
                is_active: true,
                created_at: 1000,
            },
            OpenTabRecord {
                id: "tab-2".to_string(),
                profile_id: "prof-default".to_string(),
                url: "https://rust-lang.org".to_string(),
                title: "Rust".to_string(),
                favicon: "".to_string(),
                pinned: false,
                tab_order: 1,
                group_id: None,
                is_active: false,
                created_at: 1001,
            },
        ];
        db.save_open_tabs(&test_tabs, "prof-default").unwrap();
        let restored = db.get_open_tabs(Some("prof-default")).unwrap();
        assert_eq!(restored.len(), 2);
        assert!(restored[0].pinned);
        assert_eq!(restored[0].group_id.as_deref(), Some("group-work"));

        db.delete_tab_group("group-work").unwrap();
        let groups_after = db.get_tab_groups().unwrap();
        assert!(groups_after.is_empty());
        let restored_after = db.get_open_tabs(Some("prof-default")).unwrap();
        assert_eq!(restored_after[0].group_id, None);

        drop(db);
        fs::remove_dir_all(temp_dir).unwrap();
    }
}
