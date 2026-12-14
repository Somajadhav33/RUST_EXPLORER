mod commands;
mod models;
mod services;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::explorer::copy_items,
            commands::explorer::delete_items,
            commands::explorer::get_home_directory,
            commands::explorer::list_directory,
            commands::explorer::move_items,
            commands::explorer::open_file,
            commands::explorer::rename_item,
            commands::explorer::search_directory,
            commands::workspace::load_bookmarks,
            commands::workspace::save_bookmarks,
            commands::workspace::validate_paths,
            commands::workspace::load_recents,
            commands::workspace::save_recents,
            commands::developer::detect_repository,
            commands::developer::git_status,
            commands::project::detect_project_types,
            commands::launch::open_in_terminal,
            commands::launch::open_in_editor,
            commands::storage::analyze_storage,
            commands::storage::find_large_files,
            commands::storage::find_duplicates,
            commands::storage::cancel_storage_scan
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
