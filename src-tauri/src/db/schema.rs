//! Database schema definitions and migrations

use rusqlite::{Connection, Result as SqliteResult};

/// Create all required database tables
pub fn create_tables(conn: &Connection) -> SqliteResult<()> {
    // Hash cache table - stores computed hashes for files
    conn.execute(
        "CREATE TABLE IF NOT EXISTS hash_cache (
            path TEXT PRIMARY KEY,
            hash TEXT NOT NULL,
            size INTEGER NOT NULL,
            modified INTEGER NOT NULL,
            category TEXT NOT NULL,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )?;
    
    // Primary library files table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS files (
            hash TEXT PRIMARY KEY,
            size INTEGER NOT NULL,
            category TEXT NOT NULL,
            first_seen_path TEXT,
            last_seen TEXT DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )?;
    
    // Scan results table - stores results from source folder scans
    conn.execute(
        "CREATE TABLE IF NOT EXISTS scan_results (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            source_path TEXT NOT NULL,
            hash TEXT NOT NULL,
            size INTEGER NOT NULL,
            category TEXT NOT NULL,
            status TEXT NOT NULL,
            destination_path TEXT,
            excluded INTEGER DEFAULT 0,
            scan_session TEXT,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )?;
    
    // Copy log table - audit trail of copy operations
    conn.execute(
        "CREATE TABLE IF NOT EXISTS copy_log (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp TEXT NOT NULL,
            source_path TEXT NOT NULL,
            destination_path TEXT NOT NULL,
            hash TEXT NOT NULL,
            category TEXT NOT NULL,
            filter_mode TEXT NOT NULL,
            result TEXT NOT NULL,
            error_message TEXT,
            session_id TEXT
        )",
        [],
    )?;
    
    // Settings table - persistent app settings
    conn.execute(
        "CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        )",
        [],
    )?;
    
    // Create indexes for better query performance
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_hash_cache_hash ON hash_cache(hash)",
        [],
    )?;
    
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_scan_results_hash ON scan_results(hash)",
        [],
    )?;
    
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_scan_results_status ON scan_results(status)",
        [],
    )?;
    
    Ok(())
}

/// Clear scan results for a new scan session
pub fn clear_scan_results(conn: &Connection) -> SqliteResult<()> {
    conn.execute("DELETE FROM scan_results", [])?;
    Ok(())
}

/// Clear hash cache (force full rehash)
pub fn clear_hash_cache(conn: &Connection) -> SqliteResult<()> {
    conn.execute("DELETE FROM hash_cache", [])?;
    Ok(())
}

/// Clear primary library index
pub fn clear_primary_files(conn: &Connection) -> SqliteResult<()> {
    conn.execute("DELETE FROM files", [])?;
    Ok(())
}
