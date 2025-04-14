use hex;
use sha2::{Digest, Sha256};
use bdk_wallet::keys::bip39::Mnemonic;

/// Verify a PIN by attempting to decrypt the encrypted seed
pub fn verify_pin(encrypted_seed: &str, pin: &str) -> Result<String, String> {
    // Decode the hex-encoded encrypted seed
    let encrypted_data = match hex::decode(encrypted_seed) {
        Ok(data) => data,
        Err(_) => return Err("Failed to decode encrypted seed".to_string()),
    };

    // Decrypt the seed using XOR with the PIN-derived key
    let decrypted_data = xor_with_key(&encrypted_data, pin);

    // Convert the decrypted data to a string (mnemonic)
    let mnemonic_phrase = match String::from_utf8(decrypted_data) {
        Ok(phrase) => phrase,
        Err(_) => {
            return Err("Decrypted data is not valid UTF-8".to_string())
        }
    };

    // Validate the mnemonic
    if Mnemonic::parse(&mnemonic_phrase).is_err() {
        return Err("Invalid mnemonic phrase - incorrect PIN".to_string());
    }

    // Return the mnemonic phrase if valid
    Ok(mnemonic_phrase)
}

/// Simple XOR encryption/decryption with a key derived from the passphrase
fn xor_with_key(data: &[u8], passphrase: &str) -> Vec<u8> {
    // Derive a key from the passphrase using SHA-256
    let mut hasher = Sha256::new();
    hasher.update(passphrase.as_bytes());
    let key = hasher.finalize();

    // XOR each byte of data with the corresponding byte of the key (cycling through the key)
    data.iter()
        .enumerate()
        .map(|(i, &byte)| byte ^ key[i % key.len()])
        .collect()
}
