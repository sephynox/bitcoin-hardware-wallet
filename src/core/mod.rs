pub mod address;
pub mod amount;
pub mod btc;
pub mod constants;
pub mod errors;
pub mod export;
pub mod payment;
pub mod transaction;
pub mod utils;
pub mod wallet;

use alloc::str::FromStr;
// Re-exports
pub use wallet::{Wallet, WalletInfo};

use serde::{Deserialize, Serialize};
use strum::{Display, EnumIter, FromRepr};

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

impl FromStr for CoinType {
	type Err = CoinError;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		match s {
			"bitcoin" => Ok(CoinType::Bitcoin),
			"testnet" => Ok(CoinType::TestNet),
			_ => Err(CoinError::InvalidCoinType { message: "Invalid coin type".to_string() }),
		}
	}
}

impl AsRef<str> for CoinType {
	fn as_ref(&self) -> &str {
		match self {
			CoinType::Bitcoin => "bitcoin",
			CoinType::TestNet => "testnet",
		}
	}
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
