use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use bip39::Mnemonic;
use bitcoin::{Address, Network};
use sha2::{Digest, Sha256};

use crate::core::btc::bip::bip44::HDWallet;
use crate::core::btc::bip::bip44::{Legacy, LegacyDerivationPathScheme};
use crate::core::btc::bip::bip84::{SegWitDerivationPathScheme, Segwitv0};
use crate::core::btc::bip::bip86::{Tap, TaprootDerivationPathScheme};
use crate::core::btc::ScriptContext;
use crate::core::errors::{WalletError, WalletResult};
use crate::core::DerivationPathScheme;
use crate::core::Wallet;

/// AddressManager handles address generation and tracking to prevent address
/// reuse
///
/// This implementation supports multiple address types through different
/// derivation path schemes:
/// - BIP44: Legacy addresses (P2PKH) with
///   m/44'/coin_type'/account'/change/index
/// - BIP84: SegWit v0 addresses (P2WPKH) with
///   m/84'/coin_type'/account'/change/index
/// - BIP86: Taproot addresses (P2TR) with
///   m/86'/coin_type'/account'/change/index
///
/// It maintains a record of used addresses to prevent reuse, even when
/// restoring from a seed phrase on a new device.
pub struct BitcoinWallet<Context: ScriptContext, Scheme: DerivationPathScheme> {
	/// The HD wallet for address derivation
	account: HDWallet<Context, Scheme>,
	/// Set of used external (receiving) addresses
	used_external_addresses: BTreeSet<String>,
	/// Set of used internal (change) addresses
	used_internal_addresses: BTreeSet<String>,
	/// Path to the file storing used addresses
	address_file_path: String,
}

impl<Context: ScriptContext, Scheme: DerivationPathScheme> BitcoinWallet<Context, Scheme> {
	/// Create a new AddressManager from a mnemonic
	///
	/// # Arguments
	/// * `mnemonic` - The BIP39 mnemonic
	/// * `coin_type` - The coin type (0 for Bitcoin, 1 for Bitcoin Testnet)
	/// * `account` - The account index
	/// * `network` - The Bitcoin network
	/// * `address_file_path` - Path to the file storing used addresses
	///
	/// # Returns
	/// * `WalletResult<Self>` - The AddressManager or an error
	pub fn new(
		mnemonic: &Mnemonic,
		coin_type: u32,
		account: u32,
		network: Network,
		address_file_path: &str,
	) -> WalletResult<Self> {
		// Create the HD wallet
		let mut account = HDWallet::from_mnemonic(mnemonic, coin_type, account, network)?;

		// Initialize the used address sets
		let mut used_external_addresses = BTreeSet::new();
		let mut used_internal_addresses = BTreeSet::new();

		// Load used addresses from file if it exists
		if Path::new(address_file_path).exists() {
			Self::load_addresses_from_file(
				address_file_path,
				&mut used_external_addresses,
				&mut used_internal_addresses,
			)?;

			// Set the address indices based on the loaded addresses
			if !used_external_addresses.is_empty() {
				account.set_external_index(used_external_addresses.len() as u32);
			}

			if !used_internal_addresses.is_empty() {
				account.set_internal_index(used_internal_addresses.len() as u32);
			}
		}

		Ok(Self {
			account,
			used_external_addresses,
			used_internal_addresses,
			address_file_path: address_file_path.to_string(),
		})
	}

	/// Get a new unused receiving address
	///
	/// # Returns
	/// * `WalletResult<Address>` - A new unused receiving address
	pub fn get_new_address(&mut self) -> WalletResult<Address> {
		// Generate a new address
		let (address, _) = self
			.account
			.next_external_address()?;

		// Add to used addresses
		self.used_external_addresses
			.insert(address.to_string());

		// Save the updated address list
		self.save_addresses_to_file()?;

		Ok(address)
	}

	/// Get a new unused change address
	///
	/// # Returns
	/// * `WalletResult<Address>` - A new unused change address
	pub fn get_new_change_address(&mut self) -> WalletResult<Address> {
		// Generate a new change address
		let (address, _) = self
			.account
			.next_internal_address()?;

		// Add to used addresses
		self.used_internal_addresses
			.insert(address.to_string());

		// Save the updated address list
		self.save_addresses_to_file()?;

		Ok(address)
	}

	/// Check if an address has been used before
	///
	/// # Arguments
	/// * `address` - The address to check
	///
	/// # Returns
	/// * `bool` - True if the address has been used before
	pub fn is_address_used(&self, address: &str) -> bool {
		self.used_external_addresses
			.contains(address)
			|| self
				.used_internal_addresses
				.contains(address)
	}

	/// Get the current external (receiving) address index
	///
	/// # Returns
	/// * `u32` - The current external address index
	pub fn external_index(&self) -> u32 {
		self.account
			.external_index()
	}

	/// Get the current internal (change) address index
	///
	/// # Returns
	/// * `u32` - The current internal address index
	pub fn internal_index(&self) -> u32 {
		self.account
			.internal_index()
	}

	/// Get the account extended public key (xpub)
	///
	/// # Returns
	/// * `WalletResult<String>` - The account xpub or an error
	pub fn account_xpub(&self) -> WalletResult<String> {
		self.account
			.account_xpub()
	}

	/// Get the master key fingerprint
	///
	/// # Returns
	/// * `WalletResult<String>` - The master key fingerprint
	pub fn master_fingerprint(&self) -> WalletResult<String> {
		self.account
			.master_fingerprint()
	}

	/// Load used addresses from a file
	///
	/// # Arguments
	/// * `file_path` - Path to the file storing used addresses
	/// * `external_addresses` - Set to store external addresses
	/// * `internal_addresses` - Set to store internal addresses
	///
	/// # Returns
	/// * `WalletResult<()>` - Success or an error
	fn load_addresses_from_file(
		file_path: &str,
		external_addresses: &mut BTreeSet<String>,
		internal_addresses: &mut BTreeSet<String>,
	) -> WalletResult<()> {
		// Read the file
		let mut file = File::open(file_path)
			.map_err(|e| WalletError::IOError { message: format!("Failed to open address file: {}", e) })?;

		let mut contents = String::new();
		file.read_to_string(&mut contents)
			.map_err(|e| WalletError::IOError { message: format!("Failed to read address file: {}", e) })?;

		// Parse the contents
		for line in contents.lines() {
			let parts: Vec<&str> = line
				.split(',')
				.collect();
			if parts.len() == 2 {
				let address_type = parts[0];
				let address = parts[1];

				match address_type {
					"external" => {
						external_addresses.insert(address.to_string());
					}
					"internal" => {
						internal_addresses.insert(address.to_string());
					}
					_ => {
						// Ignore unknown address types
					}
				}
			}
		}

		Ok(())
	}

	/// Save used addresses to a file
	///
	/// # Returns
	/// * `WalletResult<()>` - Success or an error
	fn save_addresses_to_file(&self) -> WalletResult<()> {
		// Create the directory if it doesn't exist
		if let Some(parent) = Path::new(&self.address_file_path).parent() {
			fs::create_dir_all(parent)
				.map_err(|e| WalletError::IOError { message: format!("Failed to create directory: {}", e) })?;
		}

		// Write to the file
		let mut file = File::create(&self.address_file_path)
			.map_err(|e| WalletError::IOError { message: format!("Failed to create address file: {}", e) })?;

		// Write external addresses
		for address in &self.used_external_addresses {
			writeln!(file, "external,{}", address)
				.map_err(|e| WalletError::IOError { message: format!("Failed to write to address file: {}", e) })?;
		}

		// Write internal addresses
		for address in &self.used_internal_addresses {
			writeln!(file, "internal,{}", address)
				.map_err(|e| WalletError::IOError { message: format!("Failed to write to address file: {}", e) })?;
		}

		Ok(())
	}
}

/// Implementation of utility methods for AddressManager
impl<Context: ScriptContext, Scheme: DerivationPathScheme> BitcoinWallet<Context, Scheme> {
	/// Performs simple XOR encryption/decryption with a key derived from
	/// the passphrase.
	///
	/// This method uses SHA-256 to derive a key from the passphrase, then
	/// XORs each byte of the input data with the corresponding byte of the
	/// key (cycling through the key). The same function can be used for both
	/// encryption and decryption due to XOR properties.
	///
	/// # Parameters
	/// * `data` - The data to encrypt or decrypt
	/// * `passphrase` - The passphrase to derive the encryption key from
	///
	/// # Returns
	/// * `Vec<u8>` - The encrypted or decrypted data
	fn xor_with_key(data: &[u8], passphrase: &str) -> Vec<u8> {
		// Derive a key from the passphrase using SHA-256
		let mut hasher = Sha256::new();
		hasher.update(passphrase.as_bytes());
		let key = hasher.finalize();

		// XOR each byte of data with the corresponding byte of the key (cycling through
		// the key)
		data.iter()
			.enumerate()
			.map(|(i, &byte)| byte ^ key[i % key.len()])
			.collect()
	}
}

/// Implementation of the Wallet trait for AddressManager
impl<Context: ScriptContext, Scheme: DerivationPathScheme> Wallet for BitcoinWallet<Context, Scheme> {
	fn encrypt(&self, mnemonic: String, passphrase: &str) -> WalletResult<String> {
		// Encrypt the mnemonic phrase using XOR with the passphrase-derived key
		let encrypted_data = Self::xor_with_key(mnemonic.as_bytes(), passphrase);
		// Convert to hex for storage
		let encrypted_hex = hex::encode(&encrypted_data);

		Ok(encrypted_hex)
	}

	fn from_encrypted_seed(encrypted_seed: &str, passphrase: &str) -> WalletResult<Self> {
		// This function validates the PIN and creates a wallet if successful
		log::debug!("Validating PIN and creating wallet");

		// Decode the hex-encoded encrypted seed
		let encrypted_data = match hex::decode(encrypted_seed) {
			Ok(data) => data,
			Err(_) => {
				return Err(WalletError::DecryptionError { message: "Failed to decode encrypted seed".to_string() })
			}
		};

		// Decrypt the seed using XOR with the passphrase-derived key
		let decrypted_data = Self::xor_with_key(&encrypted_data, passphrase);

		// Convert the decrypted data to a string (mnemonic)
		let mnemonic_phrase = match String::from_utf8(decrypted_data) {
			Ok(phrase) => phrase,
			Err(_) => {
				return Err(WalletError::DecryptionError { message: "Decrypted data is not valid UTF-8".to_string() })
			}
		};

		// Validate the mnemonic without creating a wallet
		let mnemonic = match Mnemonic::parse(&mnemonic_phrase) {
			Ok(m) => m,
			Err(_) => {
				return Err(WalletError::DecryptionError {
					message: "Invalid mnemonic phrase - incorrect PIN".to_string(),
				});
			}
		};

		// Create a new address manager with a temporary file path
		// The caller should update the file path if needed
		let temp_file_path = "temp_addresses.txt";
		let manager = Self::new(&mnemonic, 0, 0, Network::Bitcoin, temp_file_path)?;

		Ok(manager)
	}

	fn get_xpub(&self) -> WalletResult<String> {
		self.account_xpub()
	}

	fn get_fingerprint(&self) -> WalletResult<String> {
		self.master_fingerprint()
	}

	fn get_external_descriptor(&self) -> Option<String> {
		// For the external descriptor, we need to use the account_xpub method
		// and construct the descriptor manually
		self.account_xpub()
			.ok()
			.map(|xpub| {
				let prefix = Scheme::descriptor_prefix();
				format!("{prefix}({xpub}/0/*)")
			})
	}

	fn get_internal_descriptor(&self) -> Option<String> {
		// Use the account's methods to get the descriptors
		self.account
			.internal_descriptor()
			.ok()
	}
}

/// Type alias for a Legacy (P2PKH) address manager
pub type LegacyAddressManager = BitcoinWallet<Legacy, LegacyDerivationPathScheme>;

/// Type alias for a SegWit v0 (P2WPKH) address manager
pub type SegWitAddressManager = BitcoinWallet<Segwitv0, SegWitDerivationPathScheme>;

/// Type alias for a Taproot (P2TR) address manager
pub type TaprootAddressManager = BitcoinWallet<Tap, TaprootDerivationPathScheme>;

/// Implementation of From<&str> for LegacyAddressManager
impl From<&str> for LegacyAddressManager {
	fn from(mnemonic_phrase: &str) -> Self {
		// Parse the mnemonic
		let mnemonic = match Mnemonic::parse(mnemonic_phrase) {
			Ok(m) => m,
			Err(e) => {
				log::error!("Failed to parse mnemonic: {}", e);
				panic!("Failed to parse mnemonic: {}", e);
			}
		};

		// Create the address manager with a temporary file path
		// The caller should update the file path if needed
		let temp_file_path = "temp_addresses.txt";
		let manager = match Self::new(&mnemonic, 0, 0, Network::Bitcoin, temp_file_path) {
			Ok(m) => m,
			Err(e) => {
				log::error!("Failed to create address manager: {}", e);
				panic!("Failed to create address manager: {}", e);
			}
		};

		manager
	}
}

/// Implementation of From<&str> for SegWitAddressManager
impl From<&str> for SegWitAddressManager {
	fn from(mnemonic_phrase: &str) -> Self {
		// Parse the mnemonic
		let mnemonic = match Mnemonic::parse(mnemonic_phrase) {
			Ok(m) => m,
			Err(e) => {
				log::error!("Failed to parse mnemonic: {}", e);
				panic!("Failed to parse mnemonic: {}", e);
			}
		};

		// Create the address manager with a temporary file path
		// The caller should update the file path if needed
		let temp_file_path = "temp_addresses.txt";
		let manager = match Self::new(&mnemonic, 0, 0, Network::Bitcoin, temp_file_path) {
			Ok(m) => m,
			Err(e) => {
				log::error!("Failed to create address manager: {}", e);
				panic!("Failed to create address manager: {}", e);
			}
		};

		manager
	}
}

/// Implementation of From<&str> for TaprootAddressManager
impl From<&str> for TaprootAddressManager {
	fn from(mnemonic_phrase: &str) -> Self {
		// Parse the mnemonic
		let mnemonic = match Mnemonic::parse(mnemonic_phrase) {
			Ok(m) => m,
			Err(e) => {
				log::error!("Failed to parse mnemonic: {}", e);
				panic!("Failed to parse mnemonic: {}", e);
			}
		};

		// Create the address manager with a temporary file path
		// The caller should update the file path if needed
		let temp_file_path = "temp_addresses.txt";
		let manager = match Self::new(&mnemonic, 0, 0, Network::Bitcoin, temp_file_path) {
			Ok(m) => m,
			Err(e) => {
				log::error!("Failed to create address manager: {}", e);
				panic!("Failed to create address manager: {}", e);
			}
		};

		manager
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	use std::fs;
	use std::path::Path;

	use bip39::Mnemonic;

	#[test]
	fn test_legacy_address_manager() {
		// Create a temporary file for testing
		let temp_file = "test_legacy_addresses.txt";

		// Clean up any existing test file
		if Path::new(temp_file).exists() {
			fs::remove_file(temp_file).unwrap();
		}

		// Create a mnemonic
		let mnemonic_str =
			"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
		let mnemonic = Mnemonic::parse(mnemonic_str).unwrap();

		// Create an address manager
		let mut manager = LegacyAddressManager::new(
			&mnemonic,
			0, // Bitcoin
			0, // First account
			Network::Bitcoin,
			temp_file,
		)
		.unwrap();

		// Get a new address
		let address1 = manager
			.get_new_address()
			.unwrap();

		// Check that the address is marked as used
		assert!(manager.is_address_used(&address1.to_string()));

		// Get another address
		let address2 = manager
			.get_new_address()
			.unwrap();

		// Check that both addresses are different
		assert_ne!(address1.to_string(), address2.to_string());

		// Create a new manager with the same parameters (simulating a restore)
		let manager2 = LegacyAddressManager::new(
			&mnemonic,
			0, // Bitcoin
			0, // First account
			Network::Bitcoin,
			temp_file,
		)
		.unwrap();

		// Check that the addresses are still marked as used
		assert!(manager2.is_address_used(&address1.to_string()));
		assert!(manager2.is_address_used(&address2.to_string()));

		// Check that the indices are correct
		assert_eq!(manager2.external_index(), 2);
		assert_eq!(manager2.internal_index(), 0);

		// Test getting the account xpub
		let xpub = manager2
			.account_xpub()
			.unwrap();
		assert!(!xpub.is_empty());

		// Test getting the master fingerprint
		let fingerprint = manager2
			.master_fingerprint()
			.unwrap();
		assert!(!fingerprint.is_empty());

		// Check that the address starts with '1' (Legacy address format)
		assert!(address1
			.to_string()
			.starts_with('1'));

		// Clean up
		fs::remove_file(temp_file).unwrap();
	}

	#[test]
	fn test_segwit_address_manager() {
		// Create a temporary file for testing
		let temp_file = "test_segwit_addresses.txt";

		// Clean up any existing test file
		if Path::new(temp_file).exists() {
			fs::remove_file(temp_file).unwrap();
		}

		// Create a mnemonic
		let mnemonic_str =
			"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
		let mnemonic = Mnemonic::parse(mnemonic_str).unwrap();

		// Create an address manager
		let mut manager = SegWitAddressManager::new(
			&mnemonic,
			0, // Bitcoin
			0, // First account
			Network::Bitcoin,
			temp_file,
		)
		.unwrap();

		// Get a new address
		let address = manager
			.get_new_address()
			.unwrap();

		// Check that the address starts with 'bc1q' (SegWit v0 address format)
		assert!(address
			.to_string()
			.starts_with("bc1q"));

		// Clean up
		fs::remove_file(temp_file).unwrap();
	}

	#[test]
	fn test_taproot_address_manager() {
		// Create a temporary file for testing
		let temp_file = "test_taproot_addresses.txt";

		// Clean up any existing test file
		if Path::new(temp_file).exists() {
			fs::remove_file(temp_file).unwrap();
		}

		// Create a mnemonic
		let mnemonic_str =
			"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
		let mnemonic = Mnemonic::parse(mnemonic_str).unwrap();

		// Create an address manager
		let mut manager = TaprootAddressManager::new(
			&mnemonic,
			0, // Bitcoin
			0, // First account
			Network::Bitcoin,
			temp_file,
		)
		.unwrap();

		// Get a new address
		let address = manager
			.get_new_address()
			.unwrap();

		// Check that the address starts with 'bc1p' (Taproot address format)
		assert!(address
			.to_string()
			.starts_with("bc1p"));

		// Clean up
		fs::remove_file(temp_file).unwrap();
	}

	#[test]
	fn test_different_address_types() {
		// Create a mnemonic
		let mnemonic_str =
			"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
		let mnemonic = Mnemonic::parse(mnemonic_str).unwrap();

		// Create address managers for each address type
		let mut legacy_manager = LegacyAddressManager::new(
			&mnemonic,
			0, // Bitcoin
			0, // First account
			Network::Bitcoin,
			"test_legacy_compare.txt",
		)
		.unwrap();

		let mut segwit_manager = SegWitAddressManager::new(
			&mnemonic,
			0, // Bitcoin
			0, // First account
			Network::Bitcoin,
			"test_segwit_compare.txt",
		)
		.unwrap();

		let mut taproot_manager = TaprootAddressManager::new(
			&mnemonic,
			0, // Bitcoin
			0, // First account
			Network::Bitcoin,
			"test_taproot_compare.txt",
		)
		.unwrap();

		// Get addresses from each manager
		let legacy_address = legacy_manager
			.get_new_address()
			.unwrap();
		let segwit_address = segwit_manager
			.get_new_address()
			.unwrap();
		let taproot_address = taproot_manager
			.get_new_address()
			.unwrap();

		// Check that the addresses are different
		assert_ne!(legacy_address.to_string(), segwit_address.to_string());
		assert_ne!(legacy_address.to_string(), taproot_address.to_string());
		assert_ne!(segwit_address.to_string(), taproot_address.to_string());

		// Check the address formats
		assert!(legacy_address
			.to_string()
			.starts_with('1')); // Legacy addresses start with '1'
		assert!(segwit_address
			.to_string()
			.starts_with("bc1q")); // SegWit v0 addresses start with 'bc1q'
		assert!(taproot_address
			.to_string()
			.starts_with("bc1p")); // Taproot addresses start with 'bc1p'

		// Clean up
		fs::remove_file("test_legacy_compare.txt").unwrap();
		fs::remove_file("test_segwit_compare.txt").unwrap();
		fs::remove_file("test_taproot_compare.txt").unwrap();
	}
}
