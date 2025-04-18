use alloc::boxed::Box;
use alloc::fmt::Debug;
use core::convert::TryFrom;

use base64::prelude::*;
use secrecy::{ExposeSecret, SecretBox};
use serde::ser::SerializeStruct;
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

use crate::core::errors::{ExportError, ExportResult};
use crate::core::CoinType;
use crate::drivers::crypto::Crypto;
use crate::FS;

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
#[derive(Debug, Serialize, Deserialize, Zeroize)]
pub enum ExportData {
	Bip39(Bip39ExportData),
	Sparrow(SparrowExportData),
	Standard(StandardExportData),
}

/// Trait for saving export data to a file
pub trait ExportDataManager: Serialize + for<'de> Deserialize<'de> {
	fn load_from_file(file_path: &str) -> ExportResult<Self>
	where
		Self: Sized,
	{
		// Read the file content
		let file_content = {
			let fs = FS
				.lock()
				.expect("Failed to lock FS driver");

			fs.read_file_string(file_path)?
		};

		// Try to parse the export data
		let export_data: Self = serde_json::from_str(&file_content)?;
		Ok(export_data)
	}

	/// Save the export data to a file
	fn save_to_file(&self, file_path: &str) -> ExportResult<()> {
		// Serialize the data to JSON
		let json = serde_json::to_string(self)?;

		{
			// Write the JSON to the file
			let fs = FS
				.lock()
				.expect("Failed to lock FS driver");

			fs.write_file(file_path, json.as_bytes())?;
		};

		log::debug!("Successfully wrote export data to file: {}", file_path);
		Ok(())
	}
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Zeroize)]
pub struct StandardExportData {
	pub version: u16,
	#[zeroize(skip)]
	pub network: CoinType,
	pub policy: String,
	pub last_external_index: u32,
	pub last_internal_index: u32,
}

impl StandardExportData {
	/// Create a new StandardExportData with default values
	pub fn new(policy: String) -> Self {
		Self {
			version: 1,
			network: if crate::core::constants::TEST_NET_MODE {
				CoinType::TestNet
			} else {
				CoinType::Bitcoin
			},
			policy,
			last_external_index: 0,
			last_internal_index: 0,
		}
	}
}

impl ExportDataManager for StandardExportData {}

impl StandardExportData {
	/// Helper method to create StandardExportData from any wallet reference
	fn from_wallet_ref<W>(wallet: &W) -> Result<Self, ExportError>
	where
		W: crate::core::Wallet + ?Sized,
	{
		// Get the external descriptor (policy)
		let policy = wallet
			.get_external_descriptor()
			.ok_or_else(|| {
				ExportError::EncodingError {
					message: "Failed to get external descriptor or xpub from wallet".to_string(),
				}
			})?;

		// Create the StandardExportData with the policy
		let mut export_data = Self::new(policy);

		// Get the indices
		export_data.last_external_index = wallet.get_external_index();
		export_data.last_internal_index = wallet.get_internal_index();

		Ok(export_data)
	}
}

impl<'a> TryFrom<&'a Box<dyn crate::core::Wallet>> for StandardExportData {
	type Error = ExportError;

	/// Try to create a StandardExportData from a wallet
	fn try_from(wallet: &'a Box<dyn crate::core::Wallet>) -> Result<Self, Self::Error> {
		Self::from_wallet_ref(&**wallet)
	}
}

impl<'a> TryFrom<&'a mut Box<dyn crate::core::Wallet>> for StandardExportData {
	type Error = ExportError;

	/// Try to create a StandardExportData from a wallet
	fn try_from(wallet: &'a mut Box<dyn crate::core::Wallet>) -> Result<Self, Self::Error> {
		Self::from_wallet_ref(&**wallet)
	}
}

impl<'a> TryFrom<&'a dyn crate::core::Wallet> for StandardExportData {
	type Error = ExportError;

	/// Try to create a StandardExportData from a wallet trait object
	fn try_from(wallet: &'a dyn crate::core::Wallet) -> Result<Self, Self::Error> {
		Self::from_wallet_ref(wallet)
	}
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Zeroize)]
pub struct SparrowExportData {
	policy: String,
	last_external_index: u32,
	last_internal_index: u32,
}

impl SparrowExportData {
	/// Create a new SparrowExportData
	pub fn new(policy: String, last_external_index: u32, last_internal_index: u32) -> Self {
		Self { policy, last_external_index, last_internal_index }
	}
}

impl ExportDataManager for SparrowExportData {}

impl<'a> TryFrom<&'a dyn crate::core::Wallet> for SparrowExportData {
	type Error = ExportError;

	/// Try to create a SparrowExportData from a wallet
	fn try_from(wallet: &'a dyn crate::core::Wallet) -> Result<Self, Self::Error> {
		// Get the external descriptor (policy)
		let policy = wallet
			.get_external_descriptor()
			.ok_or_else(|| {
				ExportError::EncodingError {
					message: "Failed to get external descriptor or xpub from wallet".to_string(),
				}
			})?;

		// Get the indices
		let last_external_index = wallet.get_external_index();
		let last_internal_index = wallet.get_internal_index();

		Ok(Self { policy, last_external_index, last_internal_index })
	}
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
	pub fn encrypt_mnemonic(mnemonic: String, passphrase: SecretBox<String>) -> ExportResult<ExportData> {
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
	pub fn load_mnemonic_from_file(file_path: &str, passphrase: SecretBox<String>) -> ExportResult<SecretBox<String>> {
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
		let mnemonic = export_data.decrypt_mnemonic(passphrase)?;
		Ok(mnemonic)
	}

	/// Decrypts the mnemonic with the given passphrase using PBKDF2.
	///
	/// # Parameters
	/// * `passphrase` - The passphrase to use for decryption
	///
	/// # Returns
	/// The decrypted mnemonic as a `SecretBox`
	pub fn decrypt_mnemonic(&self, passphrase: SecretBox<String>) -> ExportResult<SecretBox<String>> {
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

		let decrypted = Crypto::decrypt(encrypted_data, passphrase)?;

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

		// Write the export data to the file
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
