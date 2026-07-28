mod commands;
mod error;
mod matrix;
mod workspace;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::pick_folder,
            commands::detect_helm,
            commands::compare_folders,
            commands::export_report,
            commands::load_rules,
            commands::save_rules,
            commands::list_workspaces,
            commands::get_workspace,
            commands::save_workspace,
            commands::delete_workspace,
            commands::compute_matrix,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
