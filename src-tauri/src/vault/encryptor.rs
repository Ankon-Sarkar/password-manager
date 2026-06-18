use std::path::PathBuf;

use rusqlite::Connection;
use tauri::Manager;

use crate::crypto::{cipher, hash};
use crate::db::{connection::DatabaseManager, migrations};
use crate::error::AppError;

pub fn vault_path(app_handle: &tauri::AppHandle) -> Result<PathBuf, AppError> {
    let app_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Vault(e.to_string()))?;
    std::fs::create_dir_all(&app_dir)?;
    Ok(app_dir.join("vault.dat"))
}

pub fn vault_exists(app_handle: &tauri::AppHandle) -> bool {
    vault_path(app_handle).map(|p| p.exists()).unwrap_or(false)
}

pub fn create_vault(
    app_handle: &tauri::AppHandle,
    password: &str,
) -> Result<DatabaseManager, AppError> {
    let derived = hash::derive_keys(password)?;

    let conn = Connection::open_in_memory()?;
    migrations::run_migrations(&conn)?;

    conn.execute(
        "INSERT INTO vault_meta (key, value) VALUES ('salt', ?1)",
        [hex::encode(&derived.salt)],
    )?;
    conn.execute(
        "INSERT INTO vault_meta (key, value) VALUES ('auth_hash', ?1)",
        [hex::encode(&derived.auth_hash)],
    )?;

    let mut db_manager = DatabaseManager::new();
    db_manager.set_connection(conn);
    db_manager.set_enc_key(derived.enc_key);

    save_vault(app_handle, &db_manager)?;

    Ok(db_manager)
}

pub fn open_vault(
    app_handle: &tauri::AppHandle,
    password: &str,
    db: &mut DatabaseManager,
) -> Result<(), AppError> {
    let path = vault_path(app_handle)?;
    let data = std::fs::read(&path)?;

    if data.len() < 48 {
        return Err(AppError::Vault("Vault file is corrupt".to_string()));
    }

    let (header, encrypted) = data.split_at(48);
    let (salt, auth_hash) = header.split_at(16);

    let enc_key = hash::verify_password_and_get_key(password, salt, auth_hash)?;

    let plaintext = cipher::decrypt(encrypted, &enc_key)?;

    let temp_dir = std::env::temp_dir();
    let temp_path = temp_dir.join(format!("password_vault_{}.db", std::process::id()));
    std::fs::write(&temp_path, &plaintext)?;

    let file_conn = Connection::open(&temp_path)?;
    let mut mem_conn = Connection::open_in_memory()?;

    {
        let backup =
            rusqlite::backup::Backup::new(&file_conn, &mut mem_conn).map_err(AppError::Database)?;
        backup
            .run_to_completion(100, std::time::Duration::from_millis(0), None)
            .map_err(AppError::Database)?;
    }

    drop(file_conn);
    let _ = std::fs::remove_file(&temp_path);

    db.set_connection(mem_conn);
    db.set_enc_key(enc_key);

    Ok(())
}

pub fn save_vault(app_handle: &tauri::AppHandle, db: &DatabaseManager) -> Result<(), AppError> {
    let path = vault_path(app_handle)?;

    if path.exists() {
        let bak_path = path.with_extension("dat.bak");
        let _ = std::fs::copy(&path, &bak_path);
    }

    let conn = db.connection()?;

    let temp_dir = std::env::temp_dir();
    let temp_path = temp_dir.join(format!("password_vault_out_{}.db", std::process::id()));

    let mut dst = Connection::open(&temp_path)?;
    {
        let backup = rusqlite::backup::Backup::new(conn, &mut dst).map_err(AppError::Database)?;
        backup
            .run_to_completion(100, std::time::Duration::from_millis(0), None)
            .map_err(AppError::Database)?;
    }
    drop(dst);

    let db_bytes = std::fs::read(&temp_path)?;
    let _ = std::fs::remove_file(&temp_path);

    let enc_key = db
        .get_enc_key()
        .ok_or_else(|| AppError::Vault("Encryption key not available".to_string()))?;

    let ciphertext = cipher::encrypt(&db_bytes, enc_key)?;

    let salt_hex: String = conn
        .query_row(
            "SELECT value FROM vault_meta WHERE key = 'salt'",
            [],
            |row| row.get(0),
        )
        .map_err(|_| AppError::Vault("Salt not found in vault".to_string()))?;
    let auth_hash_hex: String = conn
        .query_row(
            "SELECT value FROM vault_meta WHERE key = 'auth_hash'",
            [],
            |row| row.get(0),
        )
        .map_err(|_| AppError::Vault("Auth hash not found in vault".to_string()))?;

    let salt = hex::decode(&salt_hex).map_err(|e| AppError::Vault(e.to_string()))?;
    let auth_hash = hex::decode(&auth_hash_hex).map_err(|e| AppError::Vault(e.to_string()))?;

    let mut output = Vec::new();
    output.extend_from_slice(&salt);
    output.extend_from_slice(&auth_hash);
    output.extend_from_slice(&ciphertext);

    std::fs::write(&path, &output)?;

    Ok(())
}
