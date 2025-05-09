use zeroize::Zeroize;

use crate::core::address::Address;
use crate::core::amount::Amount;
use crate::core::errors::WalletResult;
use crate::core::{CoinType, ExportFormat, WalletError};

/// Trait for hierarchical deterministic wallets
pub trait HDWallet: Send + Sync + Zeroize {
	/// Get the current external (receiving) address index
	///
	/// # Returns
	/// The current external address index
	fn get_external_index(&self) -> u32;

	/// Get the current internal (change) address index
	///
	/// # Returns
	/// The current internal address index
	fn get_internal_index(&self) -> u32;

	/// Derive an address at a specific index
	///
	/// # Arguments
	/// * `internal` - Whether to derive an internal (change) address
	/// * `index` - The address index
	///
	/// # Returns
	/// The derived address or an error
	fn derive_address(&self, internal: bool, index: u32) -> WalletResult<Address>;

	/// Get the extended public key (xpub)
	///
	/// # Returns
	/// The xpub or an error
	fn get_xpub(&self) -> WalletResult<String>;

	/// Export the extended public key as a string
	///
	/// # Returns
	/// The xpub as a string or an error
	fn export_xpub(&self) -> WalletResult<String>;

	/// Get the master key fingerprint
	///
	/// # Returns
	/// The master key fingerprint as a hex string or an error
	fn get_master_fingerprint(&self) -> WalletResult<String>;

	/// Get the coin type
	///
	/// # Returns
	/// The coin type
	fn get_coin_type(&self) -> CoinType;

	/// Get the purpose value for this derivation path scheme.
	///
	/// # Returns
	/// The purpose value
	fn get_purpose(&self) -> u32;
}

/// Wallet trait
pub trait Wallet: Send + Sync + Zeroize {
	/// Set the export format for the wallet
	///
	/// # Parameters
	/// * `format` - The export format to set
	///
	/// # Returns
	/// Ok if the format was set successfully, or an error
	fn set_export_format(&mut self, format: ExportFormat) -> WalletResult<()>;

	/// Get the HD wallet for the wallet
	///
	/// # Returns
	/// The HD wallet for the wallet
	fn get_hd_wallet(&self) -> &dyn HDWallet;

	/// Get the export format for the wallet
	///
	/// # Returns
	/// The export format for the wallet
	fn get_export_format(&self) -> ExportFormat;

	/// Get a new unused receiving address
	///
	/// # Returns
	/// A new unused receiving address or an error
	fn get_new_address(&mut self) -> WalletResult<Address>;

	/// Get the current receiving address without generating a new one
	///
	/// # Returns
	/// The current receiving address or an error
	fn get_current_address(&self) -> WalletResult<Address> {
		// Get the current external index
		let index = self.get_external_index();
		if index == 0 {
			// If no addresses have been generated yet, return an error
			return Err(WalletError::AddressGenerationError { message: "No addresses generated yet".to_string() });
		}

		// Derive the address at the current index - 1 (the last used index)
		let address = self
			.get_hd_wallet()
			.derive_address(false, index - 1)?;

		Ok(address)
	}

	/// Get the current external (receiving) address index
	///
	/// # Returns
	/// The current external address index
	fn get_external_index(&self) -> u32 {
		self.get_hd_wallet()
			.get_external_index()
	}

	/// Get the current internal (change) address index
	///
	/// # Returns
	/// The current internal address index
	fn get_internal_index(&self) -> u32 {
		self.get_hd_wallet()
			.get_internal_index()
	}

	/// Get the coin type for the wallet
	///
	/// # Returns
	/// The coin type for the wallet
	fn get_coin_type(&self) -> CoinType {
		self.get_hd_wallet()
			.get_coin_type()
	}

	/// Get the xpub for the wallet
	///
	/// Returns the extended public key (xpub) for the wallet, which can be used
	/// to generate addresses without exposing private keys.
	///
	/// # Returns
	/// The wallet's xpub or an error
	fn get_xpub(&self) -> WalletResult<String> {
		self.get_hd_wallet()
			.get_xpub()
	}

	/// Get the fingerprint for the master key.
	///
	/// The fingerprint is a short identifier for the master key,
	/// used in descriptors and for key identification.
	///
	/// # Returns
	/// The master key fingerprint as a hex string or an error
	fn get_master_fingerprint(&self) -> WalletResult<String> {
		self.get_hd_wallet()
			.get_master_fingerprint()
	}

	/// Get the external descriptor (for receiving addresses)
	///
	/// # Returns
	/// The external descriptor as a string or None if not available
	fn get_external_descriptor(&self) -> Option<String> {
		None
	}

	/// Get the internal descriptor (for change addresses)
	///
	/// # Returns
	/// The internal descriptor as a string or None if not available
	fn get_internal_descriptor(&self) -> Option<String> {
		None
	}

	/// Ensure that the amount is valid.
	///
	/// # Arguments
	/// * `amount` - The amount to validate
	///
	/// # Returns
	/// Ok if the amount is valid, or an error
	fn assert_valid_amount(&self, amount: &Amount) -> WalletResult<()>;

	/// Check if the amount is valid
	///
	/// # Arguments
	/// * `amount` - The amount to validate
	///
	/// # Returns
	/// True if the amount is valid, false otherwise
	fn is_valid_amount(&self, amount: &Amount) -> bool {
		self.assert_valid_amount(amount)
			.is_ok()
	}
}

/// Simple wallet information structure
#[derive(Debug)]
pub struct WalletInfo {
	pub current_address: Address,
	pub external_address_index: u32,
	pub change_address_index: u32,
	pub master_fingerprint: String,
	pub coin_type: CoinType,
	pub purpose: u32,
	pub path: String,
}

impl From<&dyn Wallet> for WalletInfo {
	fn from(wallet: &dyn Wallet) -> Self {
		let path = wallet
			.get_external_descriptor()
			.unwrap_or_default();
		let current_address = wallet
			.get_current_address()
			.unwrap_or_default();
		let external_address_index = wallet.get_external_index();
		let change_address_index = wallet.get_internal_index();
		let coin_type = wallet.get_coin_type();
		let purpose = wallet
			.get_hd_wallet()
			.get_purpose();
		let master_fingerprint = wallet
			.get_master_fingerprint()
			.unwrap_or_default();

		Self {
			current_address,
			external_address_index,
			change_address_index,
			master_fingerprint,
			coin_type,
			purpose,
			path,
		}
	}
}

impl From<&Box<dyn Wallet>> for WalletInfo {
	fn from(wallet: &Box<dyn Wallet>) -> Self {
		Self::from(&**wallet)
	}
}
