use password_vault_lib::crypto::{cipher, hash};

#[test]
fn test_aes_gcm_round_trip() {
    let key = [0x42u8; 32];
    let plaintext = b"Hello, Password Vault!";

    let encrypted = cipher::encrypt(plaintext, &key).unwrap();
    let decrypted = cipher::decrypt(&encrypted, &key).unwrap();

    assert_eq!(decrypted, plaintext);
}

#[test]
fn test_aes_gcm_different_ciphertext_each_time() {
    let key = [0x42u8; 32];
    let plaintext = b"same plaintext";

    let encrypted1 = cipher::encrypt(plaintext, &key).unwrap();
    let encrypted2 = cipher::encrypt(plaintext, &key).unwrap();

    assert_ne!(encrypted1, encrypted2);

    assert_eq!(cipher::decrypt(&encrypted1, &key).unwrap(), plaintext);
    assert_eq!(cipher::decrypt(&encrypted2, &key).unwrap(), plaintext);
}

#[test]
fn test_aes_gcm_rejects_tampered_ciphertext() {
    let key = [0x42u8; 32];
    let plaintext = b"tamper test";

    let mut encrypted = cipher::encrypt(plaintext, &key).unwrap();
    let last = encrypted.len() - 1;
    encrypted[last] ^= 0x01;

    assert!(cipher::decrypt(&encrypted, &key).is_err());
}

#[test]
fn test_derive_keys_produces_correct_lengths() {
    let derived = hash::derive_keys("test_password").unwrap();

    assert_eq!(derived.salt.len(), 16);
    assert_eq!(derived.auth_hash.len(), 32);
    assert_eq!(derived.enc_key.len(), 32);
    assert_ne!(derived.auth_hash, derived.enc_key);
}

#[test]
fn test_same_password_different_salt() {
    let derived1 = hash::derive_keys("test_password").unwrap();
    let derived2 = hash::derive_keys("test_password").unwrap();

    assert_ne!(derived1.salt, derived2.salt);
    assert_ne!(derived1.auth_hash, derived2.auth_hash);
}

#[test]
fn test_verify_password() {
    let derived = hash::derive_keys("correct_password").unwrap();
    let salt = &derived.salt;
    let auth_hash = &derived.auth_hash;

    assert!(hash::verify_password("correct_password", salt, auth_hash).unwrap());
    assert!(!hash::verify_password("wrong_password", salt, auth_hash).unwrap());
}

#[test]
fn test_derive_encryption_key() {
    let password = "test_password";
    let salt = b"0123456789abcdef";

    let key1 = hash::derive_encryption_key(password, salt).unwrap();
    let key2 = hash::derive_encryption_key(password, salt).unwrap();

    assert_eq!(key1, key2);
    assert_eq!(key1.len(), 32);
}

#[test]
fn test_verify_password_and_get_key() {
    let derived = hash::derive_keys("test_password").unwrap();

    let key = hash::verify_password_and_get_key("test_password", &derived.salt, &derived.auth_hash)
        .unwrap();
    assert_eq!(key, derived.enc_key);

    let result =
        hash::verify_password_and_get_key("wrong_password", &derived.salt, &derived.auth_hash);
    assert!(result.is_err());
}
