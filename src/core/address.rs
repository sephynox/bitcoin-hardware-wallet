use crate::core::btc::bip::bip21::BitcoinURI;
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
