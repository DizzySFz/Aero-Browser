//! Armazenamento local versionado em SQLite (`rusqlite`, bundled).
//!
//! - O esquema é versionado por `PRAGMA user_version` (migrações incrementais).
//! - O `dados.json` legado é importado uma única vez quando o banco ainda está vazio.
//! - Nenhum dado sai deste computador; não há telemetria.
//! - Senhas nunca são gravadas aqui em texto puro: o cofre guarda apenas blobs
//!   já cifrados com Windows DPAPI (feito na camada `aero-win`).

use crate::data::{
    AeroStore, BookmarkItem, DownloadItem, HistoryEntry, PrivacySiteStats, ReadingListItem,
    SitePermission,
};
use anyhow::{bail, Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::time::Duration;

pub const SCHEMA_VERSION: i32 = 1;

/// Registro opaco do cofre de senhas (blob cifrado com DPAPI na camada Windows).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultRecord {
    pub id: i64,
    pub domain: String,
    pub blob: Vec<u8>,
    pub created_at: String,
}

pub struct AeroDb {
    conn: Connection,
}

impl AeroDb {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Falha ao criar pasta do banco {}", parent.display()))?;
        }
        let conn = Connection::open(path)
            .with_context(|| format!("Falha ao abrir banco SQLite {}", path.display()))?;
        conn.busy_timeout(Duration::from_secs(3))?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    /// Banco apenas em memória (usado em testes e em janela privada quando desejado).
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    pub fn schema_version(&self) -> Result<i32> {
        let v: i32 = self.conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        Ok(v)
    }

    fn migrate(&self) -> Result<()> {
        let current = self.schema_version()?;
        if current > SCHEMA_VERSION {
            bail!(
                "Banco local criado por uma versão mais nova do Aero (esquema {current}, suportado {SCHEMA_VERSION})"
            );
        }
        if current < 1 {
            let tx = self.conn.unchecked_transaction()?;
            tx.execute_batch(
                r#"
                CREATE TABLE IF NOT EXISTS meta (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );
                CREATE TABLE IF NOT EXISTS bookmarks (
                    id INTEGER PRIMARY KEY,
                    title TEXT NOT NULL,
                    url TEXT NOT NULL,
                    folder TEXT NOT NULL,
                    color TEXT NOT NULL,
                    pos INTEGER NOT NULL
                );
                CREATE TABLE IF NOT EXISTS reading_list (
                    id INTEGER PRIMARY KEY,
                    title TEXT NOT NULL,
                    url TEXT NOT NULL,
                    excerpt TEXT NOT NULL,
                    added_at TEXT NOT NULL,
                    read INTEGER NOT NULL,
                    pos INTEGER NOT NULL
                );
                CREATE TABLE IF NOT EXISTS history (
                    url TEXT PRIMARY KEY,
                    title TEXT NOT NULL,
                    visited_at TEXT NOT NULL,
                    visit_count INTEGER NOT NULL,
                    pos INTEGER NOT NULL
                );
                CREATE TABLE IF NOT EXISTS downloads (
                    id INTEGER PRIMARY KEY,
                    filename TEXT NOT NULL,
                    url TEXT NOT NULL,
                    path TEXT NOT NULL,
                    received_bytes INTEGER NOT NULL,
                    total_bytes INTEGER NOT NULL,
                    state TEXT NOT NULL,
                    dangerous INTEGER NOT NULL,
                    pos INTEGER NOT NULL
                );
                CREATE TABLE IF NOT EXISTS privacy_stats (
                    domain TEXT PRIMARY KEY,
                    blocked_trackers INTEGER NOT NULL,
                    last_seen TEXT NOT NULL,
                    pos INTEGER NOT NULL
                );
                CREATE TABLE IF NOT EXISTS site_permissions (
                    domain TEXT PRIMARY KEY,
                    camera TEXT NOT NULL,
                    microfone TEXT NOT NULL,
                    localizacao TEXT NOT NULL,
                    notificacoes TEXT NOT NULL,
                    reproducao_auto TEXT NOT NULL,
                    zoom_pct INTEGER NOT NULL
                );
                CREATE TABLE IF NOT EXISTS vault_entries (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    domain TEXT NOT NULL,
                    blob BLOB NOT NULL,
                    created_at TEXT NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_vault_domain ON vault_entries(domain);
                PRAGMA user_version = 1;
                "#,
            )?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn load_store(&self) -> Result<AeroStore> {
        let mut store = AeroStore::default();
        let next_id: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM meta WHERE key = 'next_id'",
                [],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(raw) = next_id {
            if let Ok(v) = raw.parse::<u64>() {
                store.next_id = v.max(1);
            }
        }

        {
            let mut stmt = self.conn.prepare(
                "SELECT id, title, url, folder, color FROM bookmarks ORDER BY pos ASC, id ASC",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(BookmarkItem {
                    id: r.get::<_, i64>(0)? as u64,
                    title: r.get(1)?,
                    url: r.get(2)?,
                    folder: r.get(3)?,
                    color: r.get(4)?,
                })
            })?;
            for row in rows {
                store.bookmarks.push(row?);
            }
        }
        {
            let mut stmt = self.conn.prepare(
                "SELECT id, title, url, excerpt, added_at, read FROM reading_list ORDER BY pos ASC, id ASC",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(ReadingListItem {
                    id: r.get::<_, i64>(0)? as u64,
                    title: r.get(1)?,
                    url: r.get(2)?,
                    excerpt: r.get(3)?,
                    added_at: r.get(4)?,
                    read: r.get::<_, i64>(5)? != 0,
                })
            })?;
            for row in rows {
                store.reading_list.push(row?);
            }
        }
        {
            let mut stmt = self.conn.prepare(
                "SELECT url, title, visited_at, visit_count FROM history ORDER BY pos ASC",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(HistoryEntry {
                    url: r.get(0)?,
                    title: r.get(1)?,
                    visited_at: r.get(2)?,
                    visit_count: r.get::<_, i64>(3)? as u32,
                })
            })?;
            for row in rows {
                store.history.push(row?);
            }
        }
        {
            let mut stmt = self.conn.prepare(
                "SELECT id, filename, url, path, received_bytes, total_bytes, state, dangerous FROM downloads ORDER BY pos ASC, id DESC",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(DownloadItem {
                    id: r.get::<_, i64>(0)? as u64,
                    filename: r.get(1)?,
                    url: r.get(2)?,
                    path: r.get(3)?,
                    received_bytes: r.get::<_, i64>(4)? as u64,
                    total_bytes: r.get::<_, i64>(5)? as u64,
                    state: r.get(6)?,
                    dangerous: r.get::<_, i64>(7)? != 0,
                })
            })?;
            for row in rows {
                store.downloads.push(row?);
            }
        }
        {
            let mut stmt = self.conn.prepare(
                "SELECT domain, blocked_trackers, last_seen FROM privacy_stats ORDER BY pos ASC",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(PrivacySiteStats {
                    domain: r.get(0)?,
                    blocked_trackers: r.get::<_, i64>(1)? as u32,
                    last_seen: r.get(2)?,
                })
            })?;
            for row in rows {
                store.privacy_stats.push(row?);
            }
        }
        {
            let mut stmt = self.conn.prepare(
                "SELECT domain, camera, microfone, localizacao, notificacoes, reproducao_auto, zoom_pct FROM site_permissions ORDER BY domain ASC",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(SitePermission {
                    domain: r.get(0)?,
                    camera: r.get(1)?,
                    microfone: r.get(2)?,
                    localizacao: r.get(3)?,
                    notificacoes: r.get(4)?,
                    reproducao_auto: r.get(5)?,
                    zoom_pct: r.get::<_, i64>(6)? as u32,
                })
            })?;
            for row in rows {
                store.site_permissions.push(row?);
            }
        }

        // Mantém o contador coerente mesmo se o meta estiver defasado.
        let max_id = store
            .bookmarks
            .iter()
            .map(|b| b.id)
            .chain(store.reading_list.iter().map(|r| r.id))
            .chain(store.downloads.iter().map(|d| d.id))
            .max()
            .unwrap_or(0);
        if store.next_id <= max_id {
            store.next_id = max_id + 1;
        }
        Ok(store)
    }

    /// Substitui o conteúdo das tabelas do perfil dentro de uma transação.
    pub fn save_store(&self, store: &AeroStore) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO meta(key, value) VALUES('next_id', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![store.next_id.to_string()],
        )?;
        tx.execute("DELETE FROM bookmarks", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO bookmarks(id, title, url, folder, color, pos) VALUES(?1,?2,?3,?4,?5,?6)",
            )?;
            for (i, b) in store.bookmarks.iter().enumerate() {
                stmt.execute(params![
                    b.id as i64,
                    b.title,
                    b.url,
                    b.folder,
                    b.color,
                    i as i64
                ])?;
            }
        }
        tx.execute("DELETE FROM reading_list", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO reading_list(id, title, url, excerpt, added_at, read, pos) VALUES(?1,?2,?3,?4,?5,?6,?7)",
            )?;
            for (i, r) in store.reading_list.iter().enumerate() {
                stmt.execute(params![
                    r.id as i64,
                    r.title,
                    r.url,
                    r.excerpt,
                    r.added_at,
                    if r.read { 1i64 } else { 0i64 },
                    i as i64
                ])?;
            }
        }
        tx.execute("DELETE FROM history", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO history(url, title, visited_at, visit_count, pos) VALUES(?1,?2,?3,?4,?5)
                 ON CONFLICT(url) DO UPDATE SET title=excluded.title, visited_at=excluded.visited_at, visit_count=excluded.visit_count, pos=excluded.pos",
            )?;
            for (i, h) in store.history.iter().enumerate() {
                stmt.execute(params![
                    h.url,
                    h.title,
                    h.visited_at,
                    h.visit_count as i64,
                    i as i64
                ])?;
            }
        }
        tx.execute("DELETE FROM downloads", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO downloads(id, filename, url, path, received_bytes, total_bytes, state, dangerous, pos)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            )?;
            for (i, d) in store.downloads.iter().enumerate() {
                stmt.execute(params![
                    d.id as i64,
                    d.filename,
                    d.url,
                    d.path,
                    d.received_bytes as i64,
                    d.total_bytes as i64,
                    d.state,
                    if d.dangerous { 1i64 } else { 0i64 },
                    i as i64
                ])?;
            }
        }
        tx.execute("DELETE FROM privacy_stats", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO privacy_stats(domain, blocked_trackers, last_seen, pos) VALUES(?1,?2,?3,?4)",
            )?;
            for (i, s) in store.privacy_stats.iter().enumerate() {
                stmt.execute(params![
                    s.domain,
                    s.blocked_trackers as i64,
                    s.last_seen,
                    i as i64
                ])?;
            }
        }
        tx.execute("DELETE FROM site_permissions", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO site_permissions(domain, camera, microfone, localizacao, notificacoes, reproducao_auto, zoom_pct)
                 VALUES(?1,?2,?3,?4,?5,?6,?7)",
            )?;
            for p in &store.site_permissions {
                stmt.execute(params![
                    p.domain,
                    p.camera,
                    p.microfone,
                    p.localizacao,
                    p.notificacoes,
                    p.reproducao_auto,
                    p.zoom_pct as i64
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Importa `dados.json` legado quando o banco está vazio. Retorna `true` se migrou.
    pub fn load_store_migrating_legacy(&self, legacy_json: &Path) -> Result<(AeroStore, bool)> {
        let current = self.load_store()?;
        if !current.is_empty() || !legacy_json.exists() {
            return Ok((current, false));
        }
        let legacy = AeroStore::load(legacy_json);
        if legacy.is_empty() {
            return Ok((current, false));
        }
        self.save_store(&legacy)?;
        // Evita reimportar caso o arquivo seja recriado por uma versão antiga.
        let migrated = legacy_json.with_extension("json.migrado");
        let _ = std::fs::rename(legacy_json, migrated);
        Ok((legacy, true))
    }

    // ==================== COFRE (BLOBS DPAPI) ====================

    pub fn vault_insert(&self, domain: &str, blob: &[u8], created_at: &str) -> Result<i64> {
        let d = crate::credentials::normalize_host(domain);
        if d.is_empty() || blob.is_empty() {
            bail!("Domínio ou blob do cofre vazio");
        }
        self.conn.execute(
            "INSERT INTO vault_entries(domain, blob, created_at) VALUES(?1, ?2, ?3)",
            params![d, blob, created_at],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn vault_update_blob(&self, id: i64, blob: &[u8]) -> Result<()> {
        if blob.is_empty() {
            bail!("Blob do cofre vazio");
        }
        self.conn.execute(
            "UPDATE vault_entries SET blob = ?1 WHERE id = ?2",
            params![blob, id],
        )?;
        Ok(())
    }

    pub fn vault_get(&self, id: i64) -> Result<Option<VaultRecord>> {
        let rec = self
            .conn
            .query_row(
                "SELECT id, domain, blob, created_at FROM vault_entries WHERE id = ?1",
                params![id],
                row_to_vault,
            )
            .optional()?;
        Ok(rec)
    }

    pub fn vault_list(&self) -> Result<Vec<VaultRecord>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, domain, blob, created_at FROM vault_entries ORDER BY domain ASC, id ASC")?;
        let rows = stmt.query_map([], row_to_vault)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    /// Busca por domínio exato (normalizado como host: minúsculas, sem `www.`).
    pub fn vault_find_by_domain(&self, domain: &str) -> Result<Vec<VaultRecord>> {
        let d = crate::credentials::normalize_host(domain);
        if d.is_empty() {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn.prepare(
            "SELECT id, domain, blob, created_at FROM vault_entries WHERE domain = ?1 ORDER BY id ASC",
        )?;
        let rows = stmt.query_map(params![d], row_to_vault)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn vault_delete(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM vault_entries WHERE id = ?1", params![id])?;
        Ok(())
    }
}

fn row_to_vault(r: &rusqlite::Row<'_>) -> rusqlite::Result<VaultRecord> {
    Ok(VaultRecord {
        id: r.get(0)?,
        domain: r.get(1)?,
        blob: r.get(2)?,
        created_at: r.get(3)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> std::path::PathBuf {
        let n = SEQ.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "aero-teste-{label}-{}-{}-{n}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn store_exemplo() -> AeroStore {
        let mut s = AeroStore::default();
        let b = s.add_bookmark("Rust", "https://rust-lang.org/", "Favoritos");
        assert_eq!(b.id, 1);
        s.toggle_reading_list("Artigo", "https://example.com/artigo", "2026-12-23");
        s.record_visit("https://example.com/", "Exemplo", "2026-12-23T17:00");
        s.record_visit("https://example.com/", "Exemplo novo", "2026-12-23T17:05");
        s.set_site_zoom("Exemplo.com", 125);
        s.set_site_permission("exemplo.com", "camera", "perguntar");
        s.record_blocked("exemplo.com", 3, "2026-12-23");
        s.downloads.push(DownloadItem {
            id: 99,
            filename: "arquivo.zip".into(),
            url: "https://example.com/arquivo.zip".into(),
            path: "C:/tmp/arquivo.zip".into(),
            received_bytes: 10,
            total_bytes: 100,
            state: "pausado".into(),
            dangerous: false,
        });
        s.next_id = 100;
        s
    }

    #[test]
    fn esquema_versionado_e_ida_volta_de_dados() {
        let dir = temp_dir("roundtrip");
        let db_path = dir.join("aero.db");
        let original = store_exemplo();
        {
            let db = AeroDb::open(&db_path).unwrap();
            assert_eq!(db.schema_version().unwrap(), SCHEMA_VERSION);
            db.save_store(&original).unwrap();
            assert_eq!(db.schema_version().unwrap(), SCHEMA_VERSION);
        }
        {
            let db = AeroDb::open(&db_path).unwrap();
            let loaded = db.load_store().unwrap();
            assert_eq!(loaded.next_id, original.next_id);
            assert_eq!(loaded.bookmarks, original.bookmarks);
            assert_eq!(loaded.reading_list, original.reading_list);
            assert_eq!(loaded.history, original.history);
            assert_eq!(loaded.downloads, original.downloads);
            assert_eq!(loaded.privacy_stats, original.privacy_stats);
            assert_eq!(loaded.site_permissions, original.site_permissions);
            assert_eq!(loaded.site_zoom("exemplo.com"), Some(125));
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn migra_dados_json_legado_uma_vez() {
        let dir = temp_dir("migracao");
        let legacy = dir.join("dados.json");
        let db_path = dir.join("aero.db");
        let original = store_exemplo();
        original.save(&legacy).unwrap();

        let db = AeroDb::open(&db_path).unwrap();
        let (loaded, migrated) = db.load_store_migrating_legacy(&legacy).unwrap();
        assert!(migrated);
        assert_eq!(loaded.bookmarks.len(), 1);
        assert_eq!(loaded.history.len(), 1);
        assert_eq!(loaded.downloads.len(), 1);
        assert_eq!(loaded.bookmarks, original.bookmarks);
        assert!(!legacy.exists());
        assert!(dir.join("dados.json.migrado").exists());

        // Segunda abertura não reimporta nem apaga o banco.
        let db2 = AeroDb::open(&db_path).unwrap();
        let (loaded2, migrated2) = db2.load_store_migrating_legacy(&legacy).unwrap();
        assert!(!migrated2);
        assert_eq!(loaded2.bookmarks.len(), 1);
        drop(db);
        drop(db2);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn recusa_banco_de_versao_mais_nova() {
        let dir = temp_dir("versao");
        let db_path = dir.join("aero.db");
        {
            let conn = Connection::open(&db_path).unwrap();
            conn.pragma_update(None, "user_version", 99).unwrap();
        }
        let err = AeroDb::open(&db_path).err().unwrap();
        assert!(err.to_string().contains("versão mais nova"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn cofre_guarda_blobs_e_busca_dominio_exato() {
        let db = AeroDb::open_in_memory().unwrap();
        let id1 = db.vault_insert("Exemplo.com", &[1, 2, 3, 4], "t1").unwrap();
        let id2 = db.vault_insert("outro.com", &[9, 8], "t2").unwrap();
        assert_eq!(db.vault_list().unwrap().len(), 2);
        assert_eq!(db.vault_get(id1).unwrap().unwrap().domain, "exemplo.com");
        assert_eq!(db.vault_find_by_domain("EXEMPLO.com").unwrap().len(), 1);
        assert_eq!(db.vault_find_by_domain("sub.exemplo.com").unwrap().len(), 0);
        db.vault_update_blob(id2, &[7, 7, 7]).unwrap();
        assert_eq!(db.vault_get(id2).unwrap().unwrap().blob, vec![7, 7, 7]);
        db.vault_delete(id1).unwrap();
        assert!(db.vault_get(id1).unwrap().is_none());
        assert!(db.vault_insert("", &[1], "t").is_err());
    }
}
