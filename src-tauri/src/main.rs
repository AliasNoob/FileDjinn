//! FileDjinn Main Entry Point

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use filedjinn_lib::commands::{self, AppState};
use filedjinn_lib::db::Database;

fn main() {
    // Initialize the database
    let db = Database::new().expect("Failed to initialize database");
    let app_state = AppState::new(db);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            commands::get_current_folders,
            commands::clear_folders,
            commands::select_primary_folder,
            commands::add_source_folder,
            commands::remove_source_folder,
            commands::validate_folders,
            commands::start_scan,
            commands::get_scan_results,
            commands::toggle_file_exclusion,
            commands::set_multiple_exclusions,
            commands::execute_copy,
            commands::cancel_operation,
            commands::export_log,
            commands::get_settings,
            commands::save_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
