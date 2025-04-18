pub mod btc;
pub mod constants;
pub mod errors;
pub mod export;
pub mod utils;

use btc::bip::bip44::HDWallet;
use serde::{Deserialize, Serialize};
use strum::{Display, EnumIter, FromRepr};
use zeroize::Zeroize;

use crate::core::errors::{CoinError, CoinResult, WalletError, WalletResult};
use crate::core::export::ExportFormat;

/// Represents different coin types according to SLIP-0044 standard
///
/// The coin type is the second level in the BIP32 path structure:
/// m/purpose'/coin_type'/account'/change/address_index
///
/// See: https://github.com/satoshilabs/slips/blob/master/slip-0044.md
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, EnumIter, FromRepr, Serialize, Deserialize, Default)]
#[repr(u32)]
pub enum CoinType {
	/// Bitcoin Mainnet (0)
	#[serde(rename = "bitcoin")]
	#[default]
	Bitcoin = 0,

	/// Testnet (1)
	#[serde(rename = "testnet")]
	TestNet = 1,
}

// Implement From<CoinType> for u32
impl From<CoinType> for u32 {
	fn from(coin_type: CoinType) -> Self {
		coin_type as u32
	}
}

// Implement TryFrom<u32> for CoinType
impl TryFrom<u32> for CoinType {
	type Error = CoinError;

	fn try_from(value: u32) -> CoinResult<Self> {
		Self::from_repr(value).ok_or(CoinError::InvalidCoinType { message: "Invalid coin type".to_string() })
	}
}

/// Payment URI trait for cryptocurrency payment URIs
///
/// This trait defines a standard interface for creating payment URIs
/// across different cryptocurrency networks.
pub trait PaymentURI: Send + Sync + Zeroize {
	/// Create a new payment URI with the given address
	fn new(address: &str) -> WalletResult<Self>
	where
		Self: Sized;

	/// Add an amount to the payment URI
	fn with_amount(&mut self, amount: f64) -> WalletResult<&mut Self>;

	/// Add a label to the payment URI
	fn with_label(&mut self, label: &str) -> WalletResult<&mut Self>;

	/// Add a message to the payment URI
	fn with_message(&mut self, message: &str) -> WalletResult<&mut Self>;

	/// Add a custom parameter to the payment URI
	fn with_parameter(&mut self, key: &str, value: &str) -> WalletResult<&mut Self>;

	/// Build the payment URI string
	fn build(&self) -> String;

	/// Generate a QR code for the payment URI
	fn generate_qr_code(&self, size: usize) -> WalletResult<Vec<u8>>;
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
	fn get_hd_wallet(&self) -> &HDWallet;

	/// Get the export format for the wallet
	///
	/// # Returns
	/// The export format for the wallet
	fn get_export_format(&self) -> ExportFormat;

	/// Get a new unused receiving address
	///
	/// # Returns
	/// A new unused receiving address or an error
	fn get_new_address(&mut self) -> WalletResult<String>;

	/// Get the current receiving address without generating a new one
	///
	/// # Returns
	/// The current receiving address or an error
	fn get_current_address(&self) -> WalletResult<String> {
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

		Ok(address.to_string())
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
		Ok(self
			.get_hd_wallet()
			.get_xpub()?
			.to_string())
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
}

/// Simple wallet information structure
#[derive(Debug)]
pub struct WalletInfo {
	pub current_address: String,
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
			.get_derivation_scheme()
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
