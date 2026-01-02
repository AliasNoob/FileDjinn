//! Data models for FileDjinn

use std::path::PathBuf;
use serde::{Deserialize, Serialize};

/// File category for organization purposes
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileCategory {
    Photo,
    RawPhoto,
    Video,
    Document,
    Code,
    Other,
}

impl Default for FileCategory {
    fn default() -> Self {
        FileCategory::Other
    }
}

impl std::fmt::Display for FileCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FileCategory::Photo => write!(f, "Photo"),
            FileCategory::RawPhoto => write!(f, "RAW Photo"),
            FileCategory::Video => write!(f, "Video"),
            FileCategory::Document => write!(f, "Document"),
            FileCategory::Code => write!(f, "Code"),
            FileCategory::Other => write!(f, "Other"),
        }
    }
}

/// File status after comparison with primary library
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileStatus {
    New,
    Duplicate,
    Excluded,
}

impl Default for FileStatus {
    fn default() -> Self {
        FileStatus::New
    }
}

/// Copy operation result status
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CopyStatus {
    Copied,
    Skipped,
    Failed,
}

/// Represents a file entry during scanning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: PathBuf,
    pub size: u64,
    pub modified: i64,
    pub category: FileCategory,
    pub hash: Option<String>,
}

/// Represents a scan result for a source file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub id: i64,
    pub source_path: PathBuf,
    pub hash: String,
    pub size: u64,
    pub category: FileCategory,
    pub status: FileStatus,
    pub destination_path: Option<PathBuf>,
    pub excluded: bool,
}

/// Result of a copy operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopyResult {
    pub source_path: PathBuf,
    pub destination_path: PathBuf,
    pub hash: String,
    pub status: CopyStatus,
    pub error_message: Option<String>,
}

/// Progress update sent to UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressUpdate {
    pub phase: String,
    pub current: usize,
    pub total: usize,
    pub current_file: Option<String>,
    pub bytes_processed: u64,
    pub bytes_total: u64,
}

/// Summary statistics for display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanSummary {
    pub primary_files_scanned: usize,
    pub source_files_scanned: usize,
    pub new_files: usize,
    pub duplicate_files: usize,
    pub excluded_files: usize,
    pub total_size_to_copy: u64,
}

/// Log entry for audit trail
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: String,
    pub source_path: String,
    pub destination_path: String,
    pub hash: String,
    pub category: String,
    pub filter_mode: String,
    pub result: String,
    pub error_message: Option<String>,
}

/// Application state for folder selections
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FolderSelection {
    pub primary_folder: Option<PathBuf>,
    pub source_folders: Vec<PathBuf>,
}

/// Scan phase tracking
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScanPhase {
    Idle,
    ScanningPrimary,
    HashingPrimary,
    ScanningSources,
    HashingSources,
    Comparing,
    Ready,
    Copying,
    Complete,
    Error,
}

impl Default for ScanPhase {
    fn default() -> Self {
        ScanPhase::Idle
    }
}
