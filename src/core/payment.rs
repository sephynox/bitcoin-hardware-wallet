use zeroize::Zeroize;

use crate::core::errors::WalletResult;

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
