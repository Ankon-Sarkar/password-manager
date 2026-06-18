use argon2::{Algorithm, Argon2, Params, Version};
use rand::RngCore;

use crate::error::AppError;

pub struct DerivedKeys {
    pub salt: Vec<u8>,
    pub auth_hash: Vec<u8>,
    pub enc_key: [u8; 32],
}

pub fn derive_keys(password: &str) -> Result<DerivedKeys, AppError> {
    let mut salt = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut salt);

    let params = Params::new(65536, 3, 4, Some(32)).map_err(|e| AppError::Crypto(e.to_string()))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let mut auth_hash = [0u8; 32];
    argon2
        .hash_password_into(password.as_bytes(), &salt, &mut auth_hash)
        .map_err(|e| AppError::Crypto(e.to_string()))?;

    let mut enc_key = [0u8; 32];
    let mut enc_salt = salt.to_vec();
    enc_salt.extend_from_slice(b"enc");
    argon2
        .hash_password_into(password.as_bytes(), &enc_salt, &mut enc_key)
        .map_err(|e| AppError::Crypto(e.to_string()))?;

    Ok(DerivedKeys {
        salt: salt.to_vec(),
        auth_hash: auth_hash.to_vec(),
        enc_key,
    })
}

pub fn verify_password(
    password: &str,
    salt: &[u8],
    expected_hash: &[u8],
) -> Result<bool, AppError> {
    let params = Params::new(65536, 3, 4, Some(32)).map_err(|e| AppError::Crypto(e.to_string()))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let mut computed_hash = [0u8; 32];
    let result = argon2.hash_password_into(password.as_bytes(), salt, &mut computed_hash);

    match result {
        Ok(()) => Ok(computed_hash.as_slice() == expected_hash),
        Err(e) => Err(AppError::Crypto(e.to_string())),
    }
}

pub fn derive_encryption_key(password: &str, salt: &[u8]) -> Result<[u8; 32], AppError> {
    let params = Params::new(65536, 3, 4, Some(32)).map_err(|e| AppError::Crypto(e.to_string()))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let mut enc_key = [0u8; 32];
    let mut enc_salt = salt.to_vec();
    enc_salt.extend_from_slice(b"enc");
    argon2
        .hash_password_into(password.as_bytes(), &enc_salt, &mut enc_key)
        .map_err(|e| AppError::Crypto(e.to_string()))?;

    Ok(enc_key)
}

pub fn verify_password_and_get_key(
    password: &str,
    salt: &[u8],
    expected_hash: &[u8],
) -> Result<[u8; 32], AppError> {
    if !verify_password(password, salt, expected_hash)? {
        return Err(AppError::Auth("Invalid master password".to_string()));
    }
    derive_encryption_key(password, salt)
}
