use alloc::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::core::btc::bip::bip21::BitcoinURI;
use crate::core::btc::utils::validate_bitcoin_address;
use crate::core::errors::AddressError;
use crate::core::errors::PaymentResult;
use crate::core::payment::{PaymentURI, ToPaymentURI};
use crate::core::CoinType;

/// Represents a generic address
#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
pub struct Address {
	pub coin_type: CoinType,
	pub address: String,
}

impl Address {
	pub fn new<T: ToString>(coin_type: CoinType, address: T) -> Self {
		Self { coin_type, address: address.to_string() }
	}
}

impl ToPaymentURI<'_> for Address {
	fn to_payment_uri(&self) -> PaymentResult<Box<dyn PaymentURI<'_> + '_>> {
		match self.coin_type {
			CoinType::Bitcoin | CoinType::TestNet => {
				// Create a BitcoinURI from the address string
				let uri = BitcoinURI::new(&self.address)?;
				Ok(Box::new(uri))
			}
		}
	}
}

// Implement custom serialization
impl Serialize for Address {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: serde::Serializer,
	{
		// Just serialize the address string
		serializer.serialize_str(&self.address)
	}
}

// Implement custom deserialization
impl<'de> Deserialize<'de> for Address {
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where
		D: serde::Deserializer<'de>,
	{
		let address_str = String::deserialize(deserializer)?;

		// Try to parse the address string
		Address::from_str(&address_str).map_err(serde::de::Error::custom)
	}
}

impl FromStr for Address {
	type Err = AddressError;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		// Split the string into coin type and address
		let parts: Vec<&str> = s
			.split(':')
			.collect();
		if parts.len() != 2 {
			if validate_bitcoin_address(s).is_ok() {
				Ok(Address::new(CoinType::Bitcoin, s))
			} else {
				Err(AddressError::InvalidAddressFormat { message: "Invalid address format".to_string() })
			}
		} else {
			// Parse the coin type
			let coin_type = CoinType::from_str(parts[0])
				.map_err(|e| AddressError::InvalidAddressFormat { message: format!("Invalid coin type: {}", e) })?;

			// Create the address
			Ok(Address::new(coin_type, parts[1]))
		}
	}
}

impl AsRef<str> for Address {
	fn as_ref(&self) -> &str {
		&self.address
	}
}

impl core::fmt::Display for Address {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		write!(f, "{}", self.address)
	}
}
