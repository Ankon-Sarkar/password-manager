use std::sync::Mutex;

use tauri::State;

use crate::db::connection::DatabaseManager;
use crate::error::AppError;
use crate::vault::encryptor;

#[tauri::command]
pub fn register(
    app_handle: tauri::AppHandle,
    state: State<'_, Mutex<DatabaseManager>>,
    password: String,
) -> Result<(), String> {
    if password.len() < 8 {
        return Err("Password must be at least 8 characters".to_string());
    }

    let mut db = state.lock().map_err(|e| AppError::Vault(e.to_string()))?;

    if encryptor::vault_exists(&app_handle) {
        return Err(AppError::Vault("Vault already exists".to_string()).into());
    }

    let new_db = encryptor::create_vault(&app_handle, &password)?;
    *db = new_db;

    Ok(())
}

#[tauri::command]
pub fn login(
    app_handle: tauri::AppHandle,
    state: State<'_, Mutex<DatabaseManager>>,
    password: String,
) -> Result<(), String> {
    let mut db = state.lock().map_err(|e| AppError::Vault(e.to_string()))?;

    if !encryptor::vault_exists(&app_handle) {
        return Err(AppError::Vault("No vault found. Please register first.".to_string()).into());
    }

    encryptor::open_vault(&app_handle, &password, &mut db)?;

    Ok(())
}

#[tauri::command]
pub fn lock_vault(state: State<'_, Mutex<DatabaseManager>>) -> Result<(), String> {
    let mut db = state.lock().map_err(|e| AppError::Vault(e.to_string()))?;
    db.lock();
    Ok(())
}

#[tauri::command]
pub fn vault_exists(app_handle: tauri::AppHandle) -> bool {
    encryptor::vault_exists(&app_handle)
}
