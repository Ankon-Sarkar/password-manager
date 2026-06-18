use std::sync::Mutex;

use chrono::Utc;
use rand::Rng;
use tauri::State;
use uuid::Uuid;

use crate::db::connection::DatabaseManager;
use crate::error::AppError;
use crate::vault::encryptor;
use crate::vault::models::VaultEntry;

macro_rules! ok {
    ($e:expr) => {
        $e.map_err(|e| e.to_string())?
    };
}

#[tauri::command]
pub fn list_entries(
    _app_handle: tauri::AppHandle,
    state: State<'_, Mutex<DatabaseManager>>,
    search: Option<String>,
) -> Result<Vec<VaultEntry>, String> {
    let db = state.lock().map_err(|e| AppError::Vault(e.to_string()))?;
    let conn = db.connection()?;

    if let Some(query) = search {
        let pattern = format!("%{}%", query);
        let mut stmt = ok!(conn.prepare(
            "SELECT id, title, username, password, url, notes, created_at, updated_at
             FROM vault_entries
             WHERE title LIKE ?1 OR username LIKE ?1 OR url LIKE ?1
             ORDER BY updated_at DESC",
        ));
        let entries: Vec<VaultEntry> = ok!(stmt.query_map([&pattern], map_entry))
            .filter_map(|r| r.ok())
            .collect();
        Ok(entries)
    } else {
        let mut stmt = ok!(conn.prepare(
            "SELECT id, title, username, password, url, notes, created_at, updated_at
             FROM vault_entries
             ORDER BY updated_at DESC",
        ));
        let entries: Vec<VaultEntry> = ok!(stmt.query_map([], map_entry))
            .filter_map(|r| r.ok())
            .collect();
        Ok(entries)
    }
}

fn map_entry(row: &rusqlite::Row) -> rusqlite::Result<VaultEntry> {
    Ok(VaultEntry {
        id: row.get(0)?,
        title: row.get(1)?,
        username: row.get(2)?,
        password: row.get(3)?,
        url: row.get(4)?,
        notes: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

#[tauri::command]
pub fn add_entry(
    app_handle: tauri::AppHandle,
    state: State<'_, Mutex<DatabaseManager>>,
    title: String,
    username: String,
    password: String,
    url: String,
    notes: String,
) -> Result<VaultEntry, String> {
    let db = state.lock().map_err(|e| AppError::Vault(e.to_string()))?;
    let conn = db.connection()?;

    if title.is_empty() || username.is_empty() || password.is_empty() {
        return Err(
            AppError::Vault("Title, username, and password are required".to_string()).into(),
        );
    }

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    ok!(conn.execute(
        "INSERT INTO vault_entries (id, title, username, password, url, notes, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![id, title, username, password, url, notes, now, now],
    ));

    encryptor::save_vault(&app_handle, &db)?;

    Ok(VaultEntry {
        id,
        title,
        username,
        password,
        url,
        notes,
        created_at: now.clone(),
        updated_at: now,
    })
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub fn update_entry(
    app_handle: tauri::AppHandle,
    state: State<'_, Mutex<DatabaseManager>>,
    id: String,
    title: Option<String>,
    username: Option<String>,
    password: Option<String>,
    url: Option<String>,
    notes: Option<String>,
) -> Result<VaultEntry, String> {
    let db = state.lock().map_err(|e| AppError::Vault(e.to_string()))?;
    let conn = db.connection()?;

    let now = Utc::now().to_rfc3339();

    let mut sets = vec!["updated_at = ?1".to_string()];
    let mut param_idx = 2;

    if let Some(ref _val) = title {
        sets.push(format!("title = ?{}", param_idx));
        param_idx += 1;
    }
    if let Some(ref _val) = username {
        sets.push(format!("username = ?{}", param_idx));
        param_idx += 1;
    }
    if let Some(ref _val) = password {
        sets.push(format!("password = ?{}", param_idx));
        param_idx += 1;
    }
    if let Some(ref _val) = url {
        sets.push(format!("url = ?{}", param_idx));
        param_idx += 1;
    }
    if let Some(ref _val) = notes {
        sets.push(format!("notes = ?{}", param_idx));
        param_idx += 1;
    }

    let sql = format!(
        "UPDATE vault_entries SET {} WHERE id = ?{}",
        sets.join(", "),
        param_idx
    );

    let mut stmt = ok!(conn.prepare(&sql));
    {
        let mut param_idx = 2;
        if let Some(ref val) = title {
            ok!(stmt.raw_bind_parameter(param_idx, val));
            param_idx += 1;
        }
        if let Some(ref val) = username {
            ok!(stmt.raw_bind_parameter(param_idx, val));
            param_idx += 1;
        }
        if let Some(ref val) = password {
            ok!(stmt.raw_bind_parameter(param_idx, val));
            param_idx += 1;
        }
        if let Some(ref val) = url {
            ok!(stmt.raw_bind_parameter(param_idx, val));
            param_idx += 1;
        }
        if let Some(ref val) = notes {
            ok!(stmt.raw_bind_parameter(param_idx, val));
            param_idx += 1;
        }
        ok!(stmt.raw_bind_parameter(1, &now));
        ok!(stmt.raw_bind_parameter(param_idx, &id));
    }
    ok!(stmt.raw_execute());

    encryptor::save_vault(&app_handle, &db)?;

    let entry = ok!(conn.query_row(
        "SELECT id, title, username, password, url, notes, created_at, updated_at
         FROM vault_entries WHERE id = ?1",
        [&id],
        map_entry,
    ));

    Ok(entry)
}

#[tauri::command]
pub fn delete_entry(
    app_handle: tauri::AppHandle,
    state: State<'_, Mutex<DatabaseManager>>,
    id: String,
) -> Result<(), String> {
    let db = state.lock().map_err(|e| AppError::Vault(e.to_string()))?;
    let conn = db.connection()?;

    ok!(conn.execute("DELETE FROM vault_entries WHERE id = ?1", [&id]));

    encryptor::save_vault(&app_handle, &db)?;

    Ok(())
}

#[tauri::command]
pub fn generate_password(
    length: Option<usize>,
    use_uppercase: Option<bool>,
    use_lowercase: Option<bool>,
    use_digits: Option<bool>,
    use_symbols: Option<bool>,
) -> Result<String, String> {
    let length = length.unwrap_or(20).clamp(8, 128);
    let use_uppercase = use_uppercase.unwrap_or(true);
    let use_lowercase = use_lowercase.unwrap_or(true);
    let use_digits = use_digits.unwrap_or(true);
    let use_symbols = use_symbols.unwrap_or(true);

    let mut charset = String::new();
    if use_uppercase {
        charset.push_str("ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    }
    if use_lowercase {
        charset.push_str("abcdefghijklmnopqrstuvwxyz");
    }
    if use_digits {
        charset.push_str("0123456789");
    }
    if use_symbols {
        charset.push_str("!@#$%^&*()-_=+[]{}|;:,.<>?");
    }

    if charset.is_empty() {
        return Err("At least one character set must be enabled".to_string());
    }

    let charset_bytes = charset.as_bytes();
    let mut rng = rand::thread_rng();
    let password: String = (0..length)
        .map(|_| {
            let idx = rng.gen_range(0..charset_bytes.len());
            charset_bytes[idx] as char
        })
        .collect();

    Ok(password)
}
