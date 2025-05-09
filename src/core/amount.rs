use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Amount struct for representing cryptocurrency amounts
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Amount(Decimal);

impl Amount {
	/// Create a new Amount
	pub fn new(amount: Decimal) -> Self {
		Self(amount)
	}

	/// Get the amount as a Decimal
	pub fn as_decimal(&self) -> Decimal {
		self.0
	}
}
