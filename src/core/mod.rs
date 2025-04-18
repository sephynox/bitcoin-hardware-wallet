pub mod btc;
pub mod constants;
pub mod errors;
pub mod export;
pub mod utils;
pub mod wallet;

// Re-exports
pub use wallet::{Wallet, WalletInfo};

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
