//! Tauri command handlers - bridge between frontend and backend

use crate::config::{Settings, SettingsDto};
use crate::core::{
    copier::generate_destination_path,
    deduplicator::{calculate_stats, classify_source_files, PrimaryIndex},
    hasher::{batch_hash_files, HashAlgorithm},
    scanner::{scan_directory, validate_folder_config},
};
use crate::db::{operations, schema, Database};
use crate::models::{
    CopyResult, FileEntry, FileStatus, LogEntry, ScanPhase, ScanResult,
    ScanSummary,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};
use tokio::sync::Mutex;

/// Application state shared across commands
pub struct AppState {
    pub db: Arc<Mutex<Database>>,
    pub settings: Arc<Mutex<Settings>>,
    pub primary_folder: Arc<Mutex<Option<PathBuf>>>,
    pub source_folders: Arc<Mutex<Vec<PathBuf>>>,
    pub scan_results: Arc<Mutex<Vec<ScanResult>>>,
    pub primary_index: Arc<Mutex<PrimaryIndex>>,
    pub cancel_flag: Arc<AtomicBool>,
    pub current_phase: Arc<Mutex<ScanPhase>>,
}

impl AppState {
    pub fn new(db: Database) -> Self {
        Self {
            db: Arc::new(Mutex::new(db)),
            settings: Arc::new(Mutex::new(Settings::load())),
            primary_folder: Arc::new(Mutex::new(None)),
            source_folders: Arc::new(Mutex::new(Vec::new())),
            scan_results: Arc::new(Mutex::new(Vec::new())),
            primary_index: Arc::new(Mutex::new(PrimaryIndex::new())),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            current_phase: Arc::new(Mutex::new(ScanPhase::Idle)),
        }
    }
}

// ============================================================================
// Folder Selection Commands
// ============================================================================

#[tauri::command]
pub async fn get_current_folders(state: State<'_, AppState>) -> Result<(Option<String>, Vec<String>), String> {
    let primary = state.primary_folder.lock().await;
    let sources = state.source_folders.lock().await;
    
    let primary_str = primary.as_ref().map(|p| p.to_string_lossy().to_string());
    let sources_str: Vec<String> = sources.iter().map(|p| p.to_string_lossy().to_string()).collect();
    
    Ok((primary_str, sources_str))
}

#[tauri::command]
pub async fn clear_folders(state: State<'_, AppState>) -> Result<(), String> {
    let mut primary = state.primary_folder.lock().await;
    let mut sources = state.source_folders.lock().await;
    
    *primary = None;
    sources.clear();
    
    Ok(())
}

#[tauri::command]
pub async fn select_primary_folder(
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let path = PathBuf::from(&path);

    if !path.exists() {
        return Err("Selected folder does not exist".to_string());
    }

    if !path.is_dir() {
        return Err("Selected path is not a directory".to_string());
    }

    let mut primary = state.primary_folder.lock().await;
    *primary = Some(path);

    Ok(())
}

#[tauri::command]
pub async fn add_source_folder(path: String, state: State<'_, AppState>) -> Result<(), String> {
    let path = PathBuf::from(&path);

    if !path.exists() {
        return Err("Selected folder does not exist".to_string());
    }

    if !path.is_dir() {
        return Err("Selected path is not a directory".to_string());
    }

    let mut sources = state.source_folders.lock().await;

    // Check for duplicates
    let canonical = path
        .canonicalize()
        .map_err(|e| format!("Cannot resolve path: {}", e))?;

    for existing in sources.iter() {
        let existing_canonical = existing
            .canonicalize()
            .map_err(|e| format!("Cannot resolve path: {}", e))?;
        if canonical == existing_canonical {
            return Err("This folder is already in the source list".to_string());
        }
    }

    sources.push(path);
    Ok(())
}

#[tauri::command]
pub async fn remove_source_folder(index: usize, state: State<'_, AppState>) -> Result<(), String> {
    let mut sources = state.source_folders.lock().await;

    if index >= sources.len() {
        return Err("Invalid folder index".to_string());
    }

    sources.remove(index);
    Ok(())
}

#[tauri::command]
pub async fn validate_folders(state: State<'_, AppState>) -> Result<(), String> {
    let primary = state.primary_folder.lock().await;
    let sources = state.source_folders.lock().await;

    let primary_path = primary
        .as_ref()
        .ok_or("Primary folder not selected")?;

    validate_folder_config(primary_path, &sources)
}

// ============================================================================
// Scan Commands
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanProgress {
    pub phase: String,
    pub current: usize,
    pub total: usize,
    pub current_file: Option<String>,
}

#[tauri::command]
pub async fn start_scan(app: AppHandle, state: State<'_, AppState>) -> Result<ScanSummary, String> {
    // Reset cancel flag
    state.cancel_flag.store(false, Ordering::SeqCst);

    // Validate folders first
    let primary = state.primary_folder.lock().await.clone();
    let sources = state.source_folders.lock().await.clone();

    let primary_path = primary.ok_or("Primary folder not selected")?;

    if sources.is_empty() {
        return Err("At least one source folder must be selected".to_string());
    }

    validate_folder_config(&primary_path, &sources)?;

    let settings = state.settings.lock().await.clone();
    let algorithm = HashAlgorithm::from(settings.hash_algorithm.as_str());

    // Clear previous results
    {
        let db = state.db.lock().await;
        let conn = db.connection();
        schema::clear_scan_results(&conn).map_err(|e| e.to_string())?;
        schema::clear_primary_files(&conn).map_err(|e| e.to_string())?;
    }

    // Phase 1: Scan Primary Library
    *state.current_phase.lock().await = ScanPhase::ScanningPrimary;
    emit_progress(&app, "Scanning primary library...", 0, 0, None);

    let mut primary_files = scan_directory(&primary_path, &settings, None)?;

    if state.cancel_flag.load(Ordering::SeqCst) {
        return Err("Operation cancelled".to_string());
    }

    // Phase 2: Hash Primary Files
    *state.current_phase.lock().await = ScanPhase::HashingPrimary;
    let primary_total = primary_files.len();

    emit_progress(
        &app,
        "Hashing primary library...",
        0,
        primary_total,
        None,
    );

    batch_hash_files(&mut primary_files, algorithm)?;

    if state.cancel_flag.load(Ordering::SeqCst) {
        return Err("Operation cancelled".to_string());
    }

    // Build primary index
    let primary_index = PrimaryIndex::from_files(primary_files.clone());

    // Store hashes in database
    {
        let db = state.db.lock().await;
        let conn = db.connection();

        for file in &primary_files {
            if let Some(hash) = &file.hash {
                operations::insert_primary_file(
                    &conn,
                    hash,
                    file.size,
                    &file.category.to_string(),
                    &file.path.to_string_lossy(),
                )
                .map_err(|e| e.to_string())?;
            }
        }
    }

    *state.primary_index.lock().await = primary_index;

    // Phase 3: Scan Source Folders
    *state.current_phase.lock().await = ScanPhase::ScanningSources;
    let mut all_source_files: Vec<FileEntry> = Vec::new();

    for (idx, source) in sources.iter().enumerate() {
        emit_progress(
            &app,
            &format!("Scanning source folder {}/{}...", idx + 1, sources.len()),
            idx,
            sources.len(),
            Some(&source.to_string_lossy()),
        );

        let source_files = scan_directory(source, &settings, None)?;
        all_source_files.extend(source_files);

        if state.cancel_flag.load(Ordering::SeqCst) {
            return Err("Operation cancelled".to_string());
        }
    }

    // Phase 4: Hash Source Files
    *state.current_phase.lock().await = ScanPhase::HashingSources;
    let source_total = all_source_files.len();

    emit_progress(&app, "Hashing source files...", 0, source_total, None);

    batch_hash_files(&mut all_source_files, algorithm)?;

    if state.cancel_flag.load(Ordering::SeqCst) {
        return Err("Operation cancelled".to_string());
    }

    // Phase 5: Compare and classify
    *state.current_phase.lock().await = ScanPhase::Comparing;
    emit_progress(&app, "Comparing files...", 0, 0, None);

    let primary_index = state.primary_index.lock().await;
    let mut scan_results = classify_source_files(all_source_files, &primary_index);

    // Generate destination paths for new files
    for result in &mut scan_results {
        if result.status == FileStatus::New {
            let dest = generate_destination_path(&primary_path, &result.source_path, &result.category);
            result.destination_path = Some(dest);
        }
    }

    // Store scan results in database
    {
        let db = state.db.lock().await;
        let conn = db.connection();

        for result in &mut scan_results {
            let status_str = match result.status {
                FileStatus::New => "NEW",
                FileStatus::Duplicate => "DUPLICATE",
                FileStatus::Excluded => "EXCLUDED",
            };

            let dest_str = result.destination_path.as_ref().map(|p| p.to_string_lossy().to_string());

            let id = operations::insert_scan_result(
                &conn,
                &result.source_path.to_string_lossy(),
                &result.hash,
                result.size,
                &result.category.to_string(),
                status_str,
                dest_str.as_deref(),
            )
            .map_err(|e| e.to_string())?;

            result.id = id;
        }
    }

    // Calculate summary
    let stats = calculate_stats(&scan_results);

    let summary = ScanSummary {
        primary_files_scanned: primary_total,
        source_files_scanned: source_total,
        new_files: stats.new_files,
        duplicate_files: stats.duplicate_files,
        excluded_files: stats.excluded_files,
        total_size_to_copy: stats.new_size,
    };

    *state.scan_results.lock().await = scan_results;
    *state.current_phase.lock().await = ScanPhase::Ready;

    emit_progress(&app, "Scan complete", 0, 0, None);

    Ok(summary)
}

#[tauri::command]
pub async fn get_scan_results(state: State<'_, AppState>) -> Result<Vec<ScanResult>, String> {
    let results = state.scan_results.lock().await;
    Ok(results.clone())
}

// ============================================================================
// Review Commands
// ============================================================================

#[tauri::command]
pub async fn toggle_file_exclusion(id: i64, excluded: bool, state: State<'_, AppState>) -> Result<(), String> {
    // Update in memory
    {
        let mut results = state.scan_results.lock().await;
        if let Some(result) = results.iter_mut().find(|r| r.id == id) {
            result.excluded = excluded;
        }
    }

    // Update in database
    {
        let db = state.db.lock().await;
        let conn = db.connection();
        operations::toggle_exclusion(&conn, id, excluded).map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
pub async fn set_multiple_exclusions(ids: Vec<i64>, excluded: bool, state: State<'_, AppState>) -> Result<(), String> {
    // Update in memory
    {
        let mut results = state.scan_results.lock().await;
        for result in results.iter_mut() {
            if ids.contains(&result.id) {
                result.excluded = excluded;
            }
        }
    }

    // Update in database
    {
        let db = state.db.lock().await;
        let conn = db.connection();
        for id in &ids {
            operations::toggle_exclusion(&conn, *id, excluded).map_err(|e| e.to_string())?;
        }
    }

    Ok(())
}

// ============================================================================
// Copy Execution Commands
// ============================================================================

#[tauri::command]
pub async fn execute_copy(app: AppHandle, state: State<'_, AppState>) -> Result<Vec<CopyResult>, String> {
    state.cancel_flag.store(false, Ordering::SeqCst);
    *state.current_phase.lock().await = ScanPhase::Copying;

    let primary = state.primary_folder.lock().await.clone();
    let primary_path = primary.ok_or("Primary folder not selected")?;

    let results = state.scan_results.lock().await.clone();
    let settings = state.settings.lock().await.clone();

    let approved: Vec<_> = results
        .iter()
        .filter(|r| !r.excluded && r.status == FileStatus::New)
        .cloned()
        .collect();

    let total = approved.len();
    let mut copy_results = Vec::with_capacity(total);

    for (idx, file) in approved.iter().enumerate() {
        if state.cancel_flag.load(Ordering::SeqCst) {
            break;
        }

        emit_progress(
            &app,
            "Copying files...",
            idx + 1,
            total,
            Some(&file.source_path.to_string_lossy()),
        );

        let dest = file.destination_path.clone().unwrap_or_else(|| {
            generate_destination_path(&primary_path, &file.source_path, &file.category)
        });

        let result = crate::core::copier::copy_file(&file.source_path, &dest, &file.hash);

        // Log the result
        {
            let db = state.db.lock().await;
            let conn = db.connection();

            let log_entry = LogEntry {
                timestamp: chrono::Utc::now().to_rfc3339(),
                source_path: file.source_path.to_string_lossy().to_string(),
                destination_path: result.destination_path.to_string_lossy().to_string(),
                hash: file.hash.clone(),
                category: file.category.to_string(),
                filter_mode: settings.filter_mode.clone(),
                result: format!("{:?}", result.status),
                error_message: result.error_message.clone(),
            };

            operations::insert_copy_log(&conn, &log_entry, "current").ok();
        }

        copy_results.push(result);
    }

    *state.current_phase.lock().await = ScanPhase::Complete;
    emit_progress(&app, "Copy complete", total, total, None);

    Ok(copy_results)
}

#[tauri::command]
pub async fn cancel_operation(state: State<'_, AppState>) -> Result<(), String> {
    state.cancel_flag.store(true, Ordering::SeqCst);
    Ok(())
}

// ============================================================================
// Export Commands
// ============================================================================

#[tauri::command]
pub async fn export_log(path: String, format: String, state: State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock().await;
    let conn = db.connection();

    let logs = operations::get_copy_log(&conn, None).map_err(|e| e.to_string())?;

    match format.as_str() {
        "csv" => export_csv(&path, &logs)?,
        "json" => export_json(&path, &logs)?,
        _ => return Err("Unsupported export format".to_string()),
    }

    Ok(())
}

fn export_csv(path: &str, logs: &[LogEntry]) -> Result<(), String> {
    let mut writer = csv::Writer::from_path(path).map_err(|e| e.to_string())?;

    for log in logs {
        writer.serialize(log).map_err(|e| e.to_string())?;
    }

    writer.flush().map_err(|e| e.to_string())?;
    Ok(())
}

fn export_json(path: &str, logs: &[LogEntry]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(logs).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(())
}

// ============================================================================
// Settings Commands
// ============================================================================

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<SettingsDto, String> {
    let settings = state.settings.lock().await;
    Ok(SettingsDto::from(&*settings))
}

#[tauri::command]
pub async fn save_settings(dto: SettingsDto, state: State<'_, AppState>) -> Result<(), String> {
    let mut settings = state.settings.lock().await;
    *settings = Settings::from(dto);
    settings.save()?;
    Ok(())
}

// ============================================================================
// Helper Functions
// ============================================================================

fn emit_progress(app: &AppHandle, phase: &str, current: usize, total: usize, file: Option<&str>) {
    let progress = ScanProgress {
        phase: phase.to_string(),
        current,
        total,
        current_file: file.map(|s| s.to_string()),
    };

    app.emit("scan-progress", progress).ok();
}
