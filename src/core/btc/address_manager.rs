use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use bdk_wallet::bitcoin::{Address, Network};
use bdk_wallet::keys::bip39::Mnemonic;
use bdk_wallet::keys::ScriptContext;
use bdk_wallet::miniscript::Legacy;

use crate::core::btc::bip::bip44::{HDWallet, LegacyDerivationPathScheme};
use crate::core::errors::{WalletError, WalletResult};

/// AddressManager handles address generation and tracking to prevent address
/// reuse
///
/// This implementation follows BIP44 standard for hierarchical deterministic
/// wallets and maintains a record of used addresses to prevent reuse, even when
/// restoring from a seed phrase on a new device.
pub struct AddressManager<Context: ScriptContext> {
	/// The HD wallet for address derivation
	account: HDWallet<Context, LegacyDerivationPathScheme>,
	/// Set of used external (receiving) addresses
	used_external_addresses: BTreeSet<String>,
	/// Set of used internal (change) addresses
	used_internal_addresses: BTreeSet<String>,
	/// Path to the file storing used addresses
	address_file_path: String,
}

impl AddressManager<Legacy> {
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

#[cfg(test)]
mod tests {
	use super::*;
	use bdk_wallet::keys::bip39::Mnemonic;
	use std::fs;
	use std::path::Path;

	#[test]
	fn test_address_manager() {
		// Create a temporary file for testing
		let temp_file = "test_addresses.txt";

		// Clean up any existing test file
		if Path::new(temp_file).exists() {
			fs::remove_file(temp_file).unwrap();
		}

		// Create a mnemonic
		let mnemonic_str =
			"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
		let mnemonic = Mnemonic::parse(mnemonic_str).unwrap();

		// Create an address manager
		let mut manager = AddressManager::new(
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
		let manager2 = AddressManager::new(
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

		// Clean up
		fs::remove_file(temp_file).unwrap();
	}
}
