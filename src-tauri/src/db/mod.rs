//! Database module - SQLite operations for hash caching and scan results

pub mod schema;
pub mod operations;

use rusqlite::{Connection, Result as SqliteResult};
use std::path::PathBuf;
use std::sync::Mutex;

/// Database wrapper with connection management
pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// Create a new database connection
    pub fn new() -> SqliteResult<Self> {
        let db_path = Self::get_db_path();
        
        // Ensure parent directory exists
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        
        let conn = Connection::open(&db_path)?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        
        db.initialize()?;
        Ok(db)
    }
    
    /// Create an in-memory database (for testing)
    pub fn new_in_memory() -> SqliteResult<Self> {
        let conn = Connection::open_in_memory()?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        
        db.initialize()?;
        Ok(db)
    }
    
    /// Get the database file path
    fn get_db_path() -> PathBuf {
        let mut path = dirs_next::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."));
        path.push("FileDjinn");
        path.push("filedjinn.db");
        path
    }
    
    /// Initialize database schema
    fn initialize(&self) -> SqliteResult<()> {
        let conn = self.conn.lock().unwrap();
        schema::create_tables(&conn)
    }
    
    /// Get a reference to the connection
    pub fn connection(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap()
    }
}

// Add dirs-next to Cargo.toml for cross-platform paths
