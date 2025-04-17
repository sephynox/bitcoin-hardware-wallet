use alloc::fmt::Debug;

use base64::prelude::*;
use secrecy::{ExposeSecret, SecretBox};
use serde::ser::SerializeStruct;
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

use crate::core::crypto::Crypto;
use crate::core::errors::ExportResult;
use crate::core::CoinType;
use crate::FS;

use super::utils::constant_time::execute_in_constant_time;

/// Enumeration of different export formats for wallet data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExportFormat {
	/// Bip39 with passphrase export format
	Bip39,
	/// Sparrow export format
	Sparrow,
	/// Our standard export format
	#[default]
	Standard,
}

/// Enumeration of different export data formats.
#[derive(Debug, Serialize, Deserialize)]
pub enum ExportData {
	Bip39(Bip39ExportData),
	Sparrow(SparrowExportData),
	Standard(StandardExportData),
}

/// Our standard export format.
///
/// ```json
/// {
///   "version": 1,
///   "network": "bitcoin",
///   "policy": "wpkh([1a2b3c4d/44h/0h/0h]xpub6.../{0,1}/*)",
///   "last_external_index": 5,
///   "last_internal_index": 2
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StandardExportData {
	version: u16,
	network: CoinType,
	policy: String,
	last_external_index: u32,
	last_internal_index: u32,
}

/// Sparrow export format.
///
/// ```json
/// {
///   "policy": "wpkh([1a2b3c4d/44h/0h/0h]xpub6.../{0,1}/*)",
///   "last_external_index": 5,
///   "last_internal_index": 2
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SparrowExportData {
	policy: String,
	last_external_index: u32,
	last_internal_index: u32,
}

/// Bip39 export format.
///
/// ```json
/// {
///   "seed": "U2FsdGVkX1... (base64-encoded, encrypted mnemonic)"
/// }
/// ```
#[derive(Debug, Deserialize, Zeroize)]
pub struct Bip39ExportData {
	seed: SecretBox<String>,
}

impl Serialize for Bip39ExportData {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: serde::Serializer,
	{
		// Create a proper JSON object with a "seed" field
		let mut state = serializer.serialize_struct("Bip39ExportData", 1)?;

		state.serialize_field(
			"seed",
			self.seed
				.expose_secret(),
		)?;

		state.end()
	}
}

impl Bip39ExportData {
	/// Encrypts the mnemonic with the given passphrase using PBKDF2.
	///
	/// # Parameters
	/// * `mnemonic` - The mnemonic to encrypt
	/// * `passphrase` - The passphrase to use for encryption
	///
	/// # Returns
	/// The encrypted mnemonic
	pub fn encrypt_mnemonic(mnemonic: String, passphrase: &str) -> ExportResult<ExportData> {
		// Use the Crypto module to encrypt the mnemonic
		let encrypted = Crypto::encrypt(mnemonic.as_bytes(), passphrase)?;
		// Encode the encrypted data as base64
		let base64_encoded = BASE64_STANDARD.encode(encrypted);

		// Create the export data with the encrypted mnemonic
		Ok(ExportData::Bip39(Bip39ExportData::from(base64_encoded)))
	}

	/// Load a mnemonic from a file
	///
	/// # Security
	/// - The mnemonic is loaded in constant time to prevent timing attacks
	/// - The mnemonic is stored in a `SecretBox` for additional security
	/// - The mnemonic is zeroized after use to prevent memory leaks
	///
	/// # Parameters
	/// * `file_path` - The path to the file containing the mnemonic
	/// * `passphrase` - The passphrase to use for decryption (if applicable)
	///
	/// # Returns
	/// The mnemonic wrapped in a `SecretBox`
	pub fn load_mnemonic_from_file(file_path: &str, passphrase: String) -> ExportResult<SecretBox<String>> {
		// Read the file content
		let file_content = {
			let fs = FS
				.lock()
				.expect("Failed to lock FS driver");

			fs.read_file_string(file_path)?
		};

		// Try to parse as JSON first
		let export_data: Bip39ExportData = match serde_json::from_str(&file_content) {
			Ok(data) => {
				log::debug!("Successfully parsed export data as JSON");
				data
			}
			Err(e) => {
				log::debug!("Failed to parse as JSON, trying raw format: {}", e);
				// Try the old format as a fallback (direct base64 string)
				Bip39ExportData::from(file_content)
			}
		};

		// Attempt to decrypt the mnemonic
		let mnemonic = export_data.decrypt_mnemonic(&passphrase)?;
		Ok(mnemonic)
	}

	/// Decrypts the mnemonic with the given passphrase using PBKDF2.
	///
	/// # Parameters
	/// * `passphrase` - The passphrase to use for decryption
	///
	/// # Returns
	/// The decrypted mnemonic as a `SecretBox`
	pub fn decrypt_mnemonic(&self, passphrase: &str) -> ExportResult<SecretBox<String>> {
		// Get the encrypted mnemonic from the export data
		let encrypted_mnemonic = self
			.seed
			.expose_secret();

		// Decode the base64-encoded encrypted mnemonic
		log::debug!("Decoding base64 encrypted data...");

		let encrypted_data = match BASE64_STANDARD.decode(encrypted_mnemonic) {
			Ok(data) => data,
			Err(e) => {
				log::error!("Base64 decoding error: {}", e);
				return Err(e.into());
			}
		};

		// Use the Crypto module to decrypt the mnemonic
		log::debug!("Decrypting data with passphrase...");

		let decrypted =
			execute_in_constant_time(|| Crypto::decrypt(encrypted_data, passphrase), 1000 * 500 /* 500ms */)?;

		// Convert the decrypted bytes to a string
		log::debug!("Decryption successful, converting to string...");
		log::debug!("Converting decrypted bytes to string...");

		let mnemonic = match String::from_utf8(decrypted) {
			Ok(s) => s,
			Err(e) => {
				log::error!("UTF-8 conversion error: {}", e);
				return Err(e.into());
			}
		};

		log::debug!("Successfully decrypted mnemonic.");

		Ok(SecretBox::new(Box::new(mnemonic)))
	}

	/// Save a mnemonic to a file
	///
	/// # Parameters
	/// * `file_path` - The path to the file where the mnemonic will be saved
	///
	/// # Returns
	/// Ok if the mnemonic was saved successfully, or an error
	pub fn save_mnemonic_to_file(&self, file_path: &str) -> ExportResult<()> {
		// Serialize the export data to JSON
		let export_data = serde_json::to_string(&self)?;
		log::debug!("Serialized export data to JSON");

		// Write the export data to the file (with proper lock handling)
		{
			let fs = FS
				.lock()
				.expect("Failed to lock FS driver");

			fs.write_file(file_path, export_data.as_bytes())?
		};
		log::debug!("Successfully wrote encrypted seed to file: {}", file_path);
		Ok(())
	}
}

impl From<String> for Bip39ExportData {
	fn from(seed: String) -> Self {
		Self { seed: SecretBox::new(Box::new(seed)) }
	}
}
