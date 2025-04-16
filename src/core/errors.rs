use snafu::prelude::*;

use crate::utils::errors::QrCodeError;

/// Error type for wallet operations
#[derive(Debug, Snafu)]
#[snafu(visibility(pub))]
pub enum WalletError {
	/// Invalid address format
	#[snafu(display("Invalid address: {message}"))]
	InvalidAddress { message: String },

	/// Invalid amount
	#[snafu(display("Invalid amount: {message}"))]
	InvalidAmount { message: String },

	/// Invalid parameter
	#[snafu(display("Invalid parameter: {message}"))]
	InvalidParameter { message: String },

	/// Error during wallet creation
	#[snafu(display("Wallet creation error: {message}"))]
	CreationError { message: String },

	/// Error during descriptor creation
	#[snafu(display("Descriptor creation error: {message}"))]
	DescriptorError { message: String },

	/// Error during wallet encryption
	#[snafu(display("Wallet encryption error: {message}"))]
	EncryptionError { message: String },

	/// Error during wallet decryption
	#[snafu(display("Wallet decryption error: {message}"))]
	DecryptionError { message: String },

	/// Error during wallet address generation
	#[snafu(display("Address generation error: {message}"))]
	AddressGenerationError { message: String },

	/// QR code generation error
	#[snafu(display("QR code generation error: {message}"))]
	QrCodeError { message: String },

	/// Key derivation error
	#[snafu(display("Key derivation error: {message}"))]
	DerivationError { message: String },

	/// IO error
	#[snafu(display("IO error: {message}"))]
	IOError { message: String },

	/// Wallet not initialized
	#[snafu(display("Wallet not initialized: {message}"))]
	WalletNotInitialized { message: String },

	#[snafu(whatever, display("{message}"))]
	Whatever {
		message: String,
		#[snafu(source(from(Box<dyn std::error::Error>, Some)))]
		source: Option<Box<dyn std::error::Error>>,
	},
}

/// Result type that uses the WalletError type
pub type WalletResult<T = ()> = Result<T, WalletError>;

/// Convert QrCodeError to WalletError
impl From<QrCodeError> for WalletError {
	fn from(error: QrCodeError) -> Self {
		WalletError::QrCodeError { message: error.to_string() }
	}
}

impl From<bdk_wallet::bitcoin::bip32::Error> for WalletError {
	fn from(err: bdk_wallet::bitcoin::bip32::Error) -> Self {
		WalletError::Whatever { message: format!("BIP32 error: {}", err), source: Some(Box::new(err)) }
	}
}

impl From<bdk_wallet::keys::bip39::Error> for WalletError {
	fn from(err: bdk_wallet::keys::bip39::Error) -> Self {
		WalletError::Whatever { message: format!("BIP39 error: {}", err), source: Some(Box::new(err)) }
	}
}

impl From<bdk_wallet::keys::KeyError> for WalletError {
	fn from(err: bdk_wallet::keys::KeyError) -> Self {
		WalletError::Whatever { message: format!("Key error: {}", err), source: Some(Box::new(err)) }
	}
}

impl From<bdk_wallet::descriptor::DescriptorError> for WalletError {
	fn from(err: bdk_wallet::descriptor::DescriptorError) -> Self {
		WalletError::Whatever { message: format!("Descriptor error: {}", err), source: Some(Box::new(err)) }
	}
}
