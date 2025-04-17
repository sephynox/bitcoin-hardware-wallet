use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use hmac::digest::generic_array::GenericArray;
use hmac::Hmac;
use pbkdf2::pbkdf2_hmac;
use sha2::Sha512;

use crate::core::errors::{CryptoError, CryptoResult};
use crate::drivers::random::random_fill;

/// Struct for handling encryption and decryption
pub struct Crypto;

impl Crypto {
	/// Number of PBKDF2 iterations to use
	const PBKDF2_ITERATIONS: u32 = 2048;
	/// Salt size in bytes
	const SALT_SIZE: usize = 16;
	/// Nonce size in bytes (96 bits is recommended for AES-GCM)
	const NONCE_SIZE: usize = 12;

	/// Encrypts data with a passphrase
	///
	/// # Arguments
	/// * `data` - The data to encrypt
	/// * `passphrase` - The passphrase to use for encryption
	///
	/// # Returns
	/// Byte array of encrypted data
	pub fn encrypt(data: &[u8], passphrase: &str) -> CryptoResult<Vec<u8>> {
		// Generate a random salt for PBKDF2
		let mut salt = [0u8; 16];
		random_fill(&mut salt);

		// Generate a random nonce for AES-GCM (12 bytes is recommended for GCM)
		let mut nonce = [0u8; 12];
		random_fill(&mut nonce);

		// Derive a key using PBKDF2 (similar to BIP39)
		let mut key = [0u8; 32]; // 256 bits for AES-256
		pbkdf2::pbkdf2::<Hmac<Sha512>>(
			passphrase.as_bytes(),
			&salt,
			2048, // Same as BIP39
			&mut key,
		)?;

		let cipher = Aes256Gcm::new_from_slice(&key)?;
		let nonce_slice = GenericArray::from_slice(&nonce);
		let encrypted = cipher.encrypt(nonce_slice, data)?;

		// Combine salt, nonce, and encrypted data
		let mut result = Vec::with_capacity(salt.len() + nonce.len() + encrypted.len());
		result.extend_from_slice(&salt); // First 16 bytes: salt
		result.extend_from_slice(&nonce); // Next 12 bytes: nonce
		result.extend_from_slice(&encrypted); // Remaining bytes: encrypted data

		Ok(result)
	}

	/// Decrypts data that was encrypted with a passphrase
	///
	/// # Arguments
	/// * `encrypted_data` - Base64-encoded encrypted data
	/// * `passphrase` - The passphrase used for encryption
	///
	/// # Returns
	/// The decrypted data
	pub fn decrypt(encrypted_data: Vec<u8>, passphrase: &str) -> CryptoResult<Vec<u8>> {
		// Ensure we have enough data
		let min_size = Self::SALT_SIZE + Self::NONCE_SIZE;
		if encrypted_data.len() <= min_size {
			return Err(CryptoError::InvalidFormat { message: "Encrypted data is too short".to_string() });
		}

		// Extract salt, nonce, and ciphertext
		let salt = &encrypted_data[0..Self::SALT_SIZE];
		let nonce_end = Self::SALT_SIZE + Self::NONCE_SIZE;
		let nonce = &encrypted_data[Self::SALT_SIZE..nonce_end];
		let ciphertext = &encrypted_data[nonce_end..];

		// Derive the key using PBKDF2
		let mut key_bytes = [0u8; 32];
		pbkdf2_hmac::<Sha512>(passphrase.as_bytes(), salt, Self::PBKDF2_ITERATIONS, &mut key_bytes);

		// Create AES-GCM cipher with the derived key
		let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
		let cipher = Aes256Gcm::new(key);
		// Create nonce from slice
		let nonce = Nonce::from_slice(nonce);

		// Decrypt the data
		let plaintext = cipher
			.decrypt(nonce, ciphertext)
			.map_err(|e| CryptoError::DecryptError { message: e.to_string() })?;

		Ok(plaintext)
	}
}
