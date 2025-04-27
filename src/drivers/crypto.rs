use hmac::Hmac;
use pbkdf2::pbkdf2_hmac;
use secrecy::{ExposeSecret, SecretBox};
use sha2::Sha512;

use crate::core::errors::{CryptoError, CryptoResult};
use crate::drivers::random::random_fill;

// ESP-IDF hardware acceleration for AES
use esp_idf_sys::{
	esp_aes_context, esp_aes_crypt_cbc, esp_aes_free, esp_aes_init, esp_aes_setkey, ESP_AES_DECRYPT, ESP_AES_ENCRYPT,
};

const AES_BLOCK_SIZE: usize = 16;

/// Struct for handling encryption and decryption
pub struct Crypto;

impl Crypto {
	/// Number of PBKDF2 iterations to use
	const PBKDF2_ITERATIONS: u32 = 2048;
	/// Salt size in bytes
	const SALT_SIZE: usize = 16;

	/// Encrypts data with a passphrase
	///
	/// # Arguments
	/// * `data` - The data to encrypt
	/// * `passphrase` - The passphrase to use for encryption
	///
	/// # Returns
	/// Byte array of encrypted data
	pub fn encrypt(data: &[u8], passphrase: SecretBox<String>) -> CryptoResult<Vec<u8>> {
		// Get the passphrase from the SecretBox
		let passphrase = passphrase.expose_secret();

		// Generate a random salt for PBKDF2
		let mut salt = [0u8; Self::SALT_SIZE];
		random_fill(&mut salt);

		// Generate a random IV for AES-CBC (16 bytes for AES)
		let mut iv = [0u8; 16];
		random_fill(&mut iv);

		// Derive a key using PBKDF2
		let mut key = [0u8; 32]; // 256 bits for AES-256
		pbkdf2::pbkdf2::<Hmac<Sha512>>(passphrase.as_bytes(), &salt, Self::PBKDF2_ITERATIONS, &mut key)?;

		// Pad the data to a multiple of 16 bytes (AES block size)
		let padded_data = Self::pad_data(data);

		// Encrypt the data using AES-CBC with hardware acceleration
		let encrypted = unsafe {
			let mut ctx: esp_aes_context = core::mem::zeroed();
			esp_aes_init(&mut ctx);
			esp_aes_setkey(&mut ctx, key.as_ptr(), 256);

			let mut output = vec![0u8; padded_data.len()];
			let mut iv_copy = iv; // esp_aes_crypt_cbc modifies the IV

			esp_aes_crypt_cbc(
				&mut ctx,
				ESP_AES_ENCRYPT as i32,
				padded_data.len(),
				iv_copy.as_mut_ptr(),
				padded_data.as_ptr(),
				output.as_mut_ptr(),
			);

			esp_aes_free(&mut ctx);
			output
		};

		// Combine salt, IV, and encrypted data
		let mut result = Vec::with_capacity(salt.len() + iv.len() + encrypted.len());
		result.extend_from_slice(&salt);
		result.extend_from_slice(&iv);
		result.extend_from_slice(&encrypted);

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
	pub fn decrypt(encrypted_data: Vec<u8>, passphrase: SecretBox<String>) -> CryptoResult<Vec<u8>> {
		// Get the passphrase from the SecretBox
		let passphrase = passphrase.expose_secret();

		// Ensure we have enough data
		let min_size = Self::SALT_SIZE + 16; // Salt + IV
		if encrypted_data.len() <= min_size {
			return Err(CryptoError::InvalidFormat { message: "Encrypted data is too short".to_string() });
		}

		// Extract salt, IV, and ciphertext
		let salt = &encrypted_data[0..Self::SALT_SIZE];
		let iv = &encrypted_data[Self::SALT_SIZE..Self::SALT_SIZE + 16];
		let ciphertext = &encrypted_data[Self::SALT_SIZE + 16..];

		// Derive the key using PBKDF2
		let mut key = [0u8; 32];
		pbkdf2_hmac::<Sha512>(passphrase.as_bytes(), salt, Self::PBKDF2_ITERATIONS, &mut key);

		// Decrypt the data using AES-CBC with hardware acceleration
		let decrypted = unsafe {
			let mut ctx: esp_aes_context = core::mem::zeroed();
			esp_aes_init(&mut ctx);
			esp_aes_setkey(&mut ctx, key.as_ptr(), 256);

			let mut output = vec![0u8; ciphertext.len()];
			let mut iv_copy = [0u8; 16];
			iv_copy.copy_from_slice(iv);

			esp_aes_crypt_cbc(
				&mut ctx,
				ESP_AES_DECRYPT as i32,
				ciphertext.len(),
				iv_copy.as_mut_ptr(),
				ciphertext.as_ptr(),
				output.as_mut_ptr(),
			);

			esp_aes_free(&mut ctx);
			output
		};

		// Unpad the decrypted data
		let unpadded_data = Self::unpad_data(&decrypted)?;
		Ok(unpadded_data)
	}

	/// Pad data to a multiple of 16 bytes (AES block size) using PKCS#7 padding
	fn pad_data(data: &[u8]) -> Vec<u8> {
		let padding_len = AES_BLOCK_SIZE - (data.len() % AES_BLOCK_SIZE);

		let mut padded_data = Vec::with_capacity(data.len() + padding_len);
		padded_data.extend_from_slice(data);
		padded_data.extend(alloc::iter::repeat(padding_len as u8).take(padding_len));

		padded_data
	}

	/// Remove PKCS#7 padding from data.
	/// Assumes AES with a block size of 16 bytes.
	fn unpad_data(data: &[u8]) -> CryptoResult<Vec<u8>> {
		if data.is_empty() {
			return Err(CryptoError::InvalidFormat { message: "Empty data cannot be unpadded".to_string() });
		}

		// Ensure data length is a multiple of the block size
		if data.len() % AES_BLOCK_SIZE != 0 {
			log::warn!(
				"Data length {} is not a multiple of block size {}. Returning data without unpadded.",
				data.len(),
				AES_BLOCK_SIZE
			);
			return Ok(data.to_vec());
		}

		let padding_len = data[data.len() - 1] as usize;

		// Check if padding length is valid (1 to AES_BLOCK_SIZE)
		if padding_len == 0 || padding_len > AES_BLOCK_SIZE {
			log::warn!("Invalid padding length: {}. Returning data without unpadded.", padding_len);
			return Ok(data.to_vec());
		}

		// Ensure enough data for the padding
		if padding_len > data.len() {
			log::warn!(
				"Padding length {} exceeds data length {}. Returning data without unpadded.",
				padding_len,
				data.len()
			);
			return Ok(data.to_vec());
		}

		// Verify padding
		let padding = &data[data.len() - padding_len..];
		if padding
			.iter()
			.all(|&b| b == padding_len as u8)
		{
			Ok(data[..data.len() - padding_len].to_vec())
		} else {
			log::warn!("Invalid padding detected. Returning data without unpadded.");
			Ok(data.to_vec())
		}
	}
}
