use alloc::collections::BTreeMap;

use crate::core::PaymentURI;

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
	/// Validate a Bitcoin address (basic format check)
	///
	/// This is a simple validation that checks if the address starts with
	/// a valid prefix. For more comprehensive validation, use a dedicated
	/// Bitcoin library.
	fn validate_address(address: &str) -> bool {
		// Basic validation - check if address starts with valid prefixes
		// 1, 3, or bc1 for mainnet
		// m, n, or tb1 for testnet
		address.starts_with('1')
			|| address.starts_with('3')
			|| address.starts_with("bc1")
			|| address.starts_with('m')
			|| address.starts_with('n')
			|| address.starts_with("tb1")
	}

	/// Validate an amount (must be positive)
	fn validate_amount(amount: f64) -> bool {
		amount > 0.0
	}

	/// Escape a parameter value for inclusion in a URI
	fn escape_parameter(value: &str) -> String {
		urlencoding::encode(value).into_owned()
	}
}

impl PaymentURI for BitcoinURI {
	fn new(address: &str) -> Self {
		if !Self::validate_address(address) {
			// Log a warning but still create the URI
			// This allows for future address formats
			log::warn!("Bitcoin address format validation failed: {}", address);
		}

		BitcoinURI { address: address.to_string(), parameters: BTreeMap::new() }
	}

	fn with_amount(&mut self, amount: f64) -> &mut Self {
		if !Self::validate_amount(amount) {
			log::warn!("Invalid amount: {}", amount);
			return self;
		}

		// Format amount with 8 decimal places max
		let amount_str = format!("{:.8}", amount)
			.trim_end_matches('0')
			.trim_end_matches('.')
			.to_string();

		self.parameters
			.insert("amount".to_string(), amount_str);
		self
	}

	fn with_label(&mut self, label: &str) -> &mut Self {
		let escaped_label = Self::escape_parameter(label);
		self.parameters
			.insert("label".to_string(), escaped_label);
		self
	}

	fn with_message(&mut self, message: &str) -> &mut Self {
		let escaped_message = Self::escape_parameter(message);
		self.parameters
			.insert("message".to_string(), escaped_message);
		self
	}

	fn with_parameter(&mut self, key: &str, value: &str) -> &mut Self {
		// Don't allow overriding standard parameters with this method
		if key == "amount" || key == "label" || key == "message" {
			log::warn!("Cannot override standard parameter '{}' with with_parameter()", key);
			return self;
		}

		let escaped_value = Self::escape_parameter(value);
		self.parameters
			.insert(key.to_string(), escaped_value);
		self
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
		let uri = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa").build();
		assert_eq!(uri, "bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa");
	}

	#[test]
	fn test_bitcoin_uri_with_amount() {
		let mut uri_builder = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa");
		uri_builder.with_amount(1.23456789);
		assert_eq!(
			uri_builder.build(),
			"bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa?amount=1.23456789"
		);

		// Test amount formatting - trailing zeros should be removed
		let mut uri_builder = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa");
		uri_builder.with_amount(1.20000000);
		assert_eq!(uri_builder.build(), "bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa?amount=1.2");
	}

	#[test]
	fn test_bitcoin_uri_with_label() {
		let mut uri_builder = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa");
		uri_builder.with_label("Satoshi Nakamoto");
		assert_eq!(
			uri_builder.build(),
			"bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa?label=Satoshi%20Nakamoto"
		);
	}

	#[test]
	fn test_bitcoin_uri_with_message() {
		let mut uri_builder = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa");
		uri_builder.with_message("Donation for project xyz");
		assert_eq!(
			uri_builder.build(),
			"bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa?message=Donation%20for%20project%20xyz"
		);
	}

	#[test]
	fn test_bitcoin_uri_with_custom_parameter() {
		let mut uri_builder = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa");
		uri_builder.with_parameter("req-somethingrequired", "required value");
		assert_eq!(
			uri_builder.build(),
			"bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa?req-somethingrequired=required%20value"
		);
	}

	#[test]
	fn test_bitcoin_uri_with_multiple_parameters() {
		let mut uri_builder = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa");
		uri_builder
			.with_amount(1.2)
			.with_label("Satoshi")
			.with_message("Donation")
			.with_parameter("req-somethingrequired", "required value");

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
		let uri_builder = BitcoinURI::new("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa");
		let uri_string = format!("{}", uri_builder);
		assert_eq!(uri_string, "bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa");
	}
}
