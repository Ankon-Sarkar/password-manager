use password_vault_lib::crypto::cipher;
use password_vault_lib::crypto::hash;

#[test]
fn test_password_derivation_consistency() {
    let password = "test_master_password";

    let derived = hash::derive_keys(password).unwrap();

    assert_eq!(derived.salt.len(), 16);
    assert_eq!(derived.auth_hash.len(), 32);
    assert_eq!(derived.enc_key.len(), 32);

    let is_valid = hash::verify_password(password, &derived.salt, &derived.auth_hash).unwrap();
    assert!(is_valid);

    let is_invalid =
        hash::verify_password("wrong_password", &derived.salt, &derived.auth_hash).unwrap();
    assert!(!is_invalid);
}

#[test]
fn test_encrypt_decrypt_round_trip_with_derived_key() {
    let password = "test_password";
    let derived = hash::derive_keys(password).unwrap();

    let plaintext = b"sensitive vault data goes here";

    let encrypted = cipher::encrypt(plaintext, &derived.enc_key).unwrap();
    let decrypted = cipher::decrypt(&encrypted, &derived.enc_key).unwrap();

    assert_eq!(decrypted, plaintext);
}

#[test]
fn test_encrypted_data_indistinguishable() {
    let derived = hash::derive_keys("test").unwrap();

    let plaintext1 = b"hello";
    let plaintext2 = b"world";

    let enc1 = cipher::encrypt(plaintext1, &derived.enc_key).unwrap();
    let enc2 = cipher::encrypt(plaintext2, &derived.enc_key).unwrap();

    assert_ne!(enc1, enc2);
    assert!(enc1.len() > 12);
    assert!(enc2.len() > 12);
}

#[test]
fn test_wrong_key_fails_decryption() {
    let password1 = "password_one";
    let password2 = "password_two";

    let derived1 = hash::derive_keys(password1).unwrap();
    let derived2 = hash::derive_keys(password2).unwrap();

    let plaintext = b"secret data";
    let encrypted = cipher::encrypt(plaintext, &derived1.enc_key).unwrap();

    let result = cipher::decrypt(&encrypted, &derived2.enc_key);
    assert!(result.is_err());
}

#[test]
fn test_tampered_ciphertext_detected() {
    let derived = hash::derive_keys("test").unwrap();

    let mut encrypted = cipher::encrypt(b"important data", &derived.enc_key).unwrap();
    let len = encrypted.len();
    if len > 13 {
        encrypted[13] ^= 0xFF;
    }

    let result = cipher::decrypt(&encrypted, &derived.enc_key);
    assert!(result.is_err());
}

#[test]
fn test_short_ciphertext_rejected() {
    let derived = hash::derive_keys("test").unwrap();

    let result = cipher::decrypt(&[0u8; 5], &derived.enc_key);
    assert!(result.is_err());
}
