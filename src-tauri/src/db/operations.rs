//! Database operations - CRUD functions for all tables

use rusqlite::{Connection, params, Result as SqliteResult, OptionalExtension};
use crate::models::{FileCategory, ScanResult, FileStatus, LogEntry};
use std::path::PathBuf;

// ============================================================================
// Hash Cache Operations
// ============================================================================

/// Check if a cached hash is still valid
pub fn get_cached_hash(
    conn: &Connection,
    path: &str,
    size: u64,
    modified: i64,
) -> SqliteResult<Option<String>> {
    conn.query_row(
        "SELECT hash FROM hash_cache WHERE path = ?1 AND size = ?2 AND modified = ?3",
        params![path, size as i64, modified],
        |row| row.get(0),
    ).optional()
}

/// Insert or update a hash in the cache
pub fn upsert_hash_cache(
    conn: &Connection,
    path: &str,
    hash: &str,
    size: u64,
    modified: i64,
    category: &str,
) -> SqliteResult<()> {
    conn.execute(
        "INSERT OR REPLACE INTO hash_cache (path, hash, size, modified, category)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![path, hash, size as i64, modified, category],
    )?;
    Ok(())
}

// ============================================================================
// Primary Files Operations
// ============================================================================

/// Insert a file into the primary library index
pub fn insert_primary_file(
    conn: &Connection,
    hash: &str,
    size: u64,
    category: &str,
    path: &str,
) -> SqliteResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO files (hash, size, category, first_seen_path)
         VALUES (?1, ?2, ?3, ?4)",
        params![hash, size as i64, category, path],
    )?;
    Ok(())
}

/// Check if a hash exists in the primary library
pub fn hash_exists_in_primary(conn: &Connection, hash: &str) -> SqliteResult<bool> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM files WHERE hash = ?1",
        params![hash],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

/// Get all hashes from primary library
pub fn get_all_primary_hashes(conn: &Connection) -> SqliteResult<Vec<String>> {
    let mut stmt = conn.prepare("SELECT hash FROM files")?;
    let hashes = stmt.query_map([], |row| row.get(0))?
        .filter_map(|r| r.ok())
        .collect();
    Ok(hashes)
}

/// Get count of files in primary library
pub fn get_primary_file_count(conn: &Connection) -> SqliteResult<usize> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM files",
        [],
        |row| row.get(0),
    )?;
    Ok(count as usize)
}

// ============================================================================
// Scan Results Operations
// ============================================================================

/// Insert a scan result
pub fn insert_scan_result(
    conn: &Connection,
    source_path: &str,
    hash: &str,
    size: u64,
    category: &str,
    status: &str,
    destination_path: Option<&str>,
) -> SqliteResult<i64> {
    conn.execute(
        "INSERT INTO scan_results (source_path, hash, size, category, status, destination_path)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![source_path, hash, size as i64, category, status, destination_path],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Get all scan results
pub fn get_all_scan_results(conn: &Connection) -> SqliteResult<Vec<ScanResult>> {
    let mut stmt = conn.prepare(
        "SELECT id, source_path, hash, size, category, status, destination_path, excluded
         FROM scan_results
         ORDER BY source_path"
    )?;
    
    let results = stmt.query_map([], |row| {
        let category_str: String = row.get(4)?;
        let status_str: String = row.get(5)?;
        let dest_path: Option<String> = row.get(6)?;
        
        Ok(ScanResult {
            id: row.get(0)?,
            source_path: PathBuf::from(row.get::<_, String>(1)?),
            hash: row.get(2)?,
            size: row.get::<_, i64>(3)? as u64,
            category: parse_category(&category_str),
            status: parse_status(&status_str),
            destination_path: dest_path.map(PathBuf::from),
            excluded: row.get::<_, i64>(7)? != 0,
        })
    })?
    .filter_map(|r| r.ok())
    .collect();
    
    Ok(results)
}

/// Get scan results filtered by status
pub fn get_scan_results_by_status(
    conn: &Connection,
    status: &str,
) -> SqliteResult<Vec<ScanResult>> {
    let mut stmt = conn.prepare(
        "SELECT id, source_path, hash, size, category, status, destination_path, excluded
         FROM scan_results
         WHERE status = ?1
         ORDER BY source_path"
    )?;
    
    let results = stmt.query_map(params![status], |row| {
        let category_str: String = row.get(4)?;
        let status_str: String = row.get(5)?;
        let dest_path: Option<String> = row.get(6)?;
        
        Ok(ScanResult {
            id: row.get(0)?,
            source_path: PathBuf::from(row.get::<_, String>(1)?),
            hash: row.get(2)?,
            size: row.get::<_, i64>(3)? as u64,
            category: parse_category(&category_str),
            status: parse_status(&status_str),
            destination_path: dest_path.map(PathBuf::from),
            excluded: row.get::<_, i64>(7)? != 0,
        })
    })?
    .filter_map(|r| r.ok())
    .collect();
    
    Ok(results)
}

/// Toggle exclusion status for a scan result
pub fn toggle_exclusion(conn: &Connection, id: i64, excluded: bool) -> SqliteResult<()> {
    conn.execute(
        "UPDATE scan_results SET excluded = ?1 WHERE id = ?2",
        params![excluded as i64, id],
    )?;
    Ok(())
}

/// Update destination path for a scan result
pub fn update_destination_path(
    conn: &Connection,
    id: i64,
    destination_path: &str,
) -> SqliteResult<()> {
    conn.execute(
        "UPDATE scan_results SET destination_path = ?1 WHERE id = ?2",
        params![destination_path, id],
    )?;
    Ok(())
}

// ============================================================================
// Copy Log Operations
// ============================================================================

/// Insert a copy log entry
pub fn insert_copy_log(
    conn: &Connection,
    entry: &LogEntry,
    session_id: &str,
) -> SqliteResult<()> {
    conn.execute(
        "INSERT INTO copy_log (timestamp, source_path, destination_path, hash, category, filter_mode, result, error_message, session_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            entry.timestamp,
            entry.source_path,
            entry.destination_path,
            entry.hash,
            entry.category,
            entry.filter_mode,
            entry.result,
            entry.error_message,
            session_id
        ],
    )?;
    Ok(())
}

/// Get all copy log entries for export
pub fn get_copy_log(conn: &Connection, session_id: Option<&str>) -> SqliteResult<Vec<LogEntry>> {
    let query = if session_id.is_some() {
        "SELECT timestamp, source_path, destination_path, hash, category, filter_mode, result, error_message
         FROM copy_log WHERE session_id = ?1 ORDER BY timestamp"
    } else {
        "SELECT timestamp, source_path, destination_path, hash, category, filter_mode, result, error_message
         FROM copy_log ORDER BY timestamp"
    };
    
    let mut stmt = conn.prepare(query)?;
    
    let results = if let Some(sid) = session_id {
        stmt.query_map(params![sid], map_log_entry)?
            .filter_map(|r| r.ok())
            .collect()
    } else {
        stmt.query_map([], map_log_entry)?
            .filter_map(|r| r.ok())
            .collect()
    };
    
    Ok(results)
}

fn map_log_entry(row: &rusqlite::Row) -> rusqlite::Result<LogEntry> {
    Ok(LogEntry {
        timestamp: row.get(0)?,
        source_path: row.get(1)?,
        destination_path: row.get(2)?,
        hash: row.get(3)?,
        category: row.get(4)?,
        filter_mode: row.get(5)?,
        result: row.get(6)?,
        error_message: row.get(7)?,
    })
}

// ============================================================================
// Settings Operations
// ============================================================================

/// Get a setting value
pub fn get_setting(conn: &Connection, key: &str) -> SqliteResult<Option<String>> {
    conn.query_row(
        "SELECT value FROM settings WHERE key = ?1",
        params![key],
        |row| row.get(0),
    ).optional()
}

/// Set a setting value
pub fn set_setting(conn: &Connection, key: &str, value: &str) -> SqliteResult<()> {
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        params![key, value],
    )?;
    Ok(())
}

// ============================================================================
// Helper Functions
// ============================================================================

fn parse_category(s: &str) -> FileCategory {
    match s {
        "Photo" => FileCategory::Photo,
        "RawPhoto" | "RAW Photo" => FileCategory::RawPhoto,
        "Video" => FileCategory::Video,
        "Document" => FileCategory::Document,
        "Code" => FileCategory::Code,
        _ => FileCategory::Other,
    }
}

fn parse_status(s: &str) -> FileStatus {
    match s {
        "New" | "NEW" => FileStatus::New,
        "Duplicate" | "DUPLICATE" => FileStatus::Duplicate,
        _ => FileStatus::Excluded,
    }
}
