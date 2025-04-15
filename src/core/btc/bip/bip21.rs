use alloc::collections::BTreeMap;

use crate::core::btc::utils::validate_bitcoin_address;
use crate::core::errors::{WalletError, WalletResult};
use crate::core::PaymentURI;
use crate::utils::qr::generate_qr_code;

/// BitcoinURI struct for creating BIP-21 compliant Bitcoin payment URIs
///
/// BIP-21 defines a URI scheme for making Bitcoin payments.
/// Format: bitcoin:<address>[?amount=<amount>][&label=<label>][&
/// message=<message>][&<key>=<value>]
///
/// See: https://github.com/bitcoin/bips/blob/master/bip-0021.mediawiki
#[derive(Debug, Clone)]
pub struct BitcoinURI {
	/// The Bitcoin address
	address: String,
	/// Optional parameters (amount, label, message, etc.)
	/// Using BTreeMap to maintain parameters in sorted order for consistent
	/// output
	parameters: BTreeMap<String, String>,
}

impl BitcoinURI {
	/// Validate an amount (must be positive)
	fn validate_amount(amount: f64) -> WalletResult<()> {
		if amount > 0.0 {
			Ok(())
		} else {
			Err(WalletError::InvalidAmount { message: "Invalid amount: must be positive".to_string() })
		}
	}

	/// Escape a parameter value for inclusion in a URI
	fn escape_parameter(value: &str) -> String {
		urlencoding::encode(value).into_owned()
	}
}

impl PaymentURI for BitcoinURI {
	fn new(address: &str) -> WalletResult<Self> {
		if let Err(_) = validate_bitcoin_address(address) {
			// Log a warning but still create the URI
			// This allows for future address formats
			log::warn!("Bitcoin address format validation failed: {}", address);
		}

		Ok(BitcoinURI { address: address.to_string(), parameters: BTreeMap::new() })
	}

	fn with_amount(&mut self, amount: f64) -> WalletResult<&mut Self> {
		Self::validate_amount(amount)?;

		// Format amount with 8 decimal places max
		let amount_str = format!("{:.8}", amount)
			.trim_end_matches('0')
			.trim_end_matches('.')
			.to_string();

		self.parameters
			.insert("amount".to_string(), amount_str);

		Ok(self)
	}

	fn with_label(&mut self, label: &str) -> WalletResult<&mut Self> {
		let escaped_label = Self::escape_parameter(label);

		self.parameters
			.insert("label".to_string(), escaped_label);

		Ok(self)
	}

	fn with_message(&mut self, message: &str) -> WalletResult<&mut Self> {
		let escaped_message = Self::escape_parameter(message);

		self.parameters
			.insert("message".to_string(), escaped_message);

		Ok(self)
	}

	fn with_parameter(&mut self, key: &str, value: &str) -> WalletResult<&mut Self> {
		// Don't allow overriding standard parameters with this method
		if key == "amount" || key == "label" || key == "message" {
			return Err(WalletError::InvalidParameter { message: format!("Invalid parameter key: {}", key) });
		}

		let escaped_value = Self::escape_parameter(value);

		self.parameters
			.insert(key.to_string(), escaped_value);

		Ok(self)
	}

	fn build(&self) -> String {
		let mut uri = format!("bitcoin:{}", self.address);

		if !self
			.parameters
			.is_empty()
		{
			uri.push('?');

			let params: Vec<String> = self
				.parameters
				.iter()
				.map(|(k, v)| format!("{}={}", k, v))
				.collect();

			uri.push_str(&params.join("&"));
		}

		uri
	}

	fn generate_qr_code(&self, size: usize) -> WalletResult<Vec<u8>> {
		let bip21_uri = self.build();
		generate_qr_code(&bip21_uri, size).map_err(|e| WalletError::QrCodeError { message: e.to_string() })
	}
}

impl core::fmt::Display for BitcoinURI {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		write!(f, "{}", self.build())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_bitcoin_uri_basic() {
		let uri = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa")
			.unwrap()
			.build();
		assert_eq!(uri, "bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa");
	}

	#[test]
	fn test_bitcoin_uri_with_amount() {
		let mut uri_builder = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa").unwrap();
		uri_builder
			.with_amount(1.23456789)
			.unwrap();
		assert_eq!(
			uri_builder.build(),
			"bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa?amount=1.23456789"
		);

		// Test amount formatting - trailing zeros should be removed
		let mut uri_builder = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa").unwrap();
		uri_builder
			.with_amount(1.20000000)
			.unwrap();
		assert_eq!(uri_builder.build(), "bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa?amount=1.2");
	}

	#[test]
	fn test_bitcoin_uri_with_label() {
		let mut uri_builder = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa").unwrap();
		uri_builder
			.with_label("Satoshi Nakamoto")
			.unwrap();
		assert_eq!(
			uri_builder.build(),
			"bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa?label=Satoshi%20Nakamoto"
		);
	}

	#[test]
	fn test_bitcoin_uri_with_message() {
		let mut uri_builder = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa").unwrap();
		uri_builder
			.with_message("Donation for project xyz")
			.unwrap();
		assert_eq!(
			uri_builder.build(),
			"bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa?message=Donation%20for%20project%20xyz"
		);
	}

	#[test]
	fn test_bitcoin_uri_with_custom_parameter() {
		let mut uri_builder = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa").unwrap();
		uri_builder
			.with_parameter("req-somethingrequired", "required value")
			.unwrap();
		assert_eq!(
			uri_builder.build(),
			"bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa?req-somethingrequired=required%20value"
		);
	}

	#[test]
	fn test_bitcoin_uri_with_multiple_parameters() {
		let mut uri_builder = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa").unwrap();
		uri_builder
			.with_amount(1.2)
			.unwrap()
			.with_label("Satoshi")
			.unwrap()
			.with_message("Donation")
			.unwrap()
			.with_parameter("req-somethingrequired", "required value")
			.unwrap();

		// Note: The parameters will be in alphabetical order due to BTreeMap
		// This gives us consistent output for testing

		let uri = uri_builder.build();
		assert!(uri.starts_with("bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa?"));
		assert!(uri.contains("amount=1.2"));
		assert!(uri.contains("label=Satoshi"));
		assert!(uri.contains("message=Donation"));
		assert!(uri.contains("req-somethingrequired=required%20value"));
	}

	#[test]
	fn test_display_trait() {
		let uri_builder = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa").unwrap();
		let uri_string = format!("{}", uri_builder);
		assert_eq!(uri_string, "bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa");
	}
}
