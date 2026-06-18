use rusqlite::Connection;

use crate::error::AppError;

pub struct DatabaseManager {
    conn: Option<Connection>,
    enc_key: Option<Box<[u8; 32]>>,
}

impl Default for DatabaseManager {
    fn default() -> Self {
        Self::new()
    }
}

impl DatabaseManager {
    pub fn new() -> Self {
        Self {
            conn: None,
            enc_key: None,
        }
    }

    pub fn connection(&self) -> Result<&Connection, AppError> {
        self.conn
            .as_ref()
            .ok_or_else(|| AppError::Vault("Vault is locked".to_string()))
    }

    pub fn set_connection(&mut self, conn: Connection) {
        self.conn = Some(conn);
    }

    pub fn set_enc_key(&mut self, key: [u8; 32]) {
        self.enc_key = Some(Box::new(key));
    }

    pub fn take_enc_key(&mut self) -> Option<[u8; 32]> {
        self.enc_key.take().map(|b| *b)
    }

    pub fn get_enc_key(&self) -> Option<&[u8; 32]> {
        self.enc_key.as_deref()
    }

    pub fn is_locked(&self) -> bool {
        self.conn.is_none()
    }

    pub fn take_connection(&mut self) -> Option<Connection> {
        self.conn.take()
    }

    pub fn lock(&mut self) {
        self.conn = None;
        if let Some(ref mut key) = self.enc_key {
            for byte in key.iter_mut() {
                *byte = 0;
            }
        }
        self.enc_key = None;
    }
}

impl Drop for DatabaseManager {
    fn drop(&mut self) {
        self.lock();
    }
}
