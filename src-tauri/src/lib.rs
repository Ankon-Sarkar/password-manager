pub mod commands;
pub mod crypto;
pub mod db;
pub mod error;
pub mod vault;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(std::sync::Mutex::new(db::connection::DatabaseManager::new()))
        .invoke_handler(tauri::generate_handler![
            commands::auth::register,
            commands::auth::login,
            commands::auth::lock_vault,
            commands::auth::vault_exists,
            commands::vault::list_entries,
            commands::vault::add_entry,
            commands::vault::update_entry,
            commands::vault::delete_entry,
            commands::vault::generate_password,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
