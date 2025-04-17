use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use bitcoin::Address;
use zeroize::Zeroize;

use crate::core::btc::bip::bip44::{HDWallet, WalletConfig};
use crate::core::errors::{WalletError, WalletResult};
use crate::core::export::ExportFormat;
use crate::core::Wallet;
use crate::FS;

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
#[derive(Debug, Zeroize)]
pub struct BitcoinWallet {
	/// The HD wallet for address derivation
	account: HDWallet,
	/// Set of used external (receiving) addresses
	#[zeroize(skip)]
	used_external_addresses: BTreeSet<String>,
	/// Set of used internal (change) addresses
	#[zeroize(skip)]
	used_internal_addresses: BTreeSet<String>,
	/// Path to the file storing used addresses
	#[zeroize(skip)]
	address_file_path: String,
	/// Export format for the wallet
	#[zeroize(skip)]
	export_format: ExportFormat,
}

impl BitcoinWallet {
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
			.get_external_index()
	}

	/// Get the current internal (change) address index
	///
	/// # Returns
	/// * `u32` - The current internal address index
	pub fn internal_index(&self) -> u32 {
		self.account
			.get_internal_index()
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
		// Check if the file exists
		let file_contents = {
			let fs = FS
				.lock()
				.expect("Failed to lock FS driver");

			// Check if the file exists
			if !fs.file_exists(file_path) {
				log::debug!("Address file does not exist: {}", file_path);
				return Ok(());
			}

			// Read the file
			fs.read_file_string(file_path)
				.map_err(|e| WalletError::IOError { message: format!("Failed to read address file: {}", e) })
		}?;

		// Parse the contents
		for line in file_contents.lines() {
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
						log::warn!("Unknown address type: {}", address_type);
					}
				}
			}
		}

		log::debug!(
			"Loaded {} external and {} internal addresses from {}",
			external_addresses.len(),
			internal_addresses.len(),
			file_path
		);

		Ok(())
	}

	/// Save used addresses to a file
	///
	/// # Returns
	/// * `WalletResult<()>` - Success or an error
	fn save_addresses_to_file(&self) -> WalletResult<()> {
		// Build the file content
		let mut content = String::new();

		// Add external addresses
		for address in &self.used_external_addresses {
			content.push_str(&format!("external,{}\n", address));
		}

		// Add internal addresses
		for address in &self.used_internal_addresses {
			content.push_str(&format!("internal,{}\n", address));
		}

		// Write to the file using the FS driver
		{
			let fs = FS
				.lock()
				.expect("Failed to lock FS driver");

			Ok(fs.write_file(&self.address_file_path, content.as_bytes())?)
		}
	}
}

/// Implementation of the Wallet trait for BitcoinWallet
impl Wallet for BitcoinWallet {
	fn set_export_format(&mut self, format: ExportFormat) -> WalletResult<()> {
		self.export_format = format;
		Ok(())
	}

	fn get_export_format(&self) -> ExportFormat {
		self.export_format
	}

	fn get_xpub(&self) -> WalletResult<String> {
		Ok(self
			.account
			.get_xpub()?
			.to_string())
	}

	fn get_master_fingerprint(&self) -> WalletResult<String> {
		self.account
			.get_master_fingerprint()
	}

	fn get_external_descriptor(&self) -> Option<String> {
		// Get the derivation scheme
		let scheme = self
			.account
			.get_derivation_scheme();
		// For the external descriptor, we need to use the account_xpub method
		// and construct the descriptor manually
		self.get_xpub()
			.ok()
			.map(|xpub| {
				let prefix = scheme.get_descriptor_prefix();
				format!("{prefix}({xpub}/0/*)")
			})
	}

	fn get_internal_descriptor(&self) -> Option<String> {
		// Use the account's methods to get the descriptors
		self.account
			.get_internal_descriptor()
			.ok()
	}
}

impl TryFrom<WalletConfig> for BitcoinWallet {
	type Error = WalletError;

	/// Create a new BitcoinWallet from a config
	///
	/// # Arguments
	/// * `config` - The wallet configuration
	///
	/// # Returns
	/// The BitcoinWallet or an error
	fn try_from(config: WalletConfig) -> Result<Self, Self::Error> {
		// Create the HD wallet
		let mut account = HDWallet::try_from(config)?;
		let export_format = ExportFormat::default();
		let fingerprint: String = account.get_master_fingerprint()?;
		let address_file_path = format!(
			"{}_{}_{}_addresses.txt",
			fingerprint,
			u32::from(account.get_coin_type()), // Convert to u32 explicitly
			account.get_account()
		);

		// Initialize the used address sets
		let mut used_external_addresses = BTreeSet::new();
		let mut used_internal_addresses = BTreeSet::new();

		// Check if the file exists
		let file_exists = {
			let fs = FS
				.lock()
				.expect("Failed to lock FS driver");
			let exists = fs.file_exists(&address_file_path);

			exists
		};

		// Load used addresses from file if it exists
		if file_exists {
			log::debug!("Loading used addresses from {}", address_file_path);

			Self::load_addresses_from_file(
				&address_file_path,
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
		} else {
			log::debug!("Address file does not yet exist: {}", address_file_path);
		}

		Ok(Self {
			account,
			used_external_addresses,
			used_internal_addresses,
			address_file_path: address_file_path.to_string(),
			export_format,
		})
	}
}
