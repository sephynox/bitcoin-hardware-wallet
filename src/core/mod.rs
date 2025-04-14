pub mod btc;
pub mod utils;

use core::fmt::Debug;

use crate::define_error_enum;
use crate::define_result_type;

define_error_enum! {
	/// Error type for wallet operations
	pub enum WalletError {
		/// Error during wallet creation
		CreationError(String) => "Wallet creation",
		/// Error during descriptor creation
		DescriptorError(String) => "Descriptor creation",
		/// Error during wallet encryption
		EncryptionError(String) => "Wallet encryption",
		/// Error during wallet decryption
		DecryptionError(String) => "Wallet decryption",
		/// Error during wallet address generation
		AddressGenerationError(String) => "Address generation",
	}
}

define_result_type!(WalletResult, WalletError);

/// Payment URI trait for cryptocurrency payment URIs
///
/// This trait defines a standard interface for creating payment URIs
/// across different cryptocurrency networks.
pub trait PaymentURI {
	/// Create a new payment URI with the given address
	fn new(address: &str) -> Self;

	/// Add an amount to the payment URI
	fn with_amount(&mut self, amount: f64) -> &mut Self;

	/// Add a label to the payment URI
	fn with_label(&mut self, label: &str) -> &mut Self;

	/// Add a message to the payment URI
	fn with_message(&mut self, message: &str) -> &mut Self;

	/// Add a custom parameter to the payment URI
	fn with_parameter(&mut self, key: &str, value: &str) -> &mut Self;

	/// Build the payment URI string
	fn build(&self) -> String;
}

/// Wallet trait
pub trait Wallet: Debug + Send + Sync + Sized {
	/// Encrypt the wallet seed using the provided passphrase
	fn encrypt(&self, passphrase: &str) -> WalletResult<String>;

	/// Create a wallet from an encrypted seed and passphrase
	fn from_encrypted_seed(
		encrypted_seed: &str,
		passphrase: &str,
	) -> WalletResult<Self>;

	// /// Get the xpub for the wallet
	// fn get_xpub(&self);

	// /// Get the fingerprint for the master key.
	// fn get_fingerprint(&self);

	/// Get the external descriptor (for receiving addresses)
	fn get_external_descriptor(&self) -> Option<String> {
		None
	}

	/// Get the internal descriptor (for change addresses)
	fn get_internal_descriptor(&self) -> Option<String> {
		None
	}
}
