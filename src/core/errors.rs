use snafu::prelude::*;

use crate::drivers::errors::DriverError;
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

	/// Public key error
	#[snafu(display("Public key error: {message}"))]
	PublicKeyError { message: String },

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

	#[snafu(display("Coin error: {message}"))]
	CoinError { message: String, source: CoinError },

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

impl From<bitcoin::bip32::Error> for WalletError {
	fn from(error: bitcoin::bip32::Error) -> Self {
		WalletError::DerivationError { message: error.to_string() }
	}
}

impl From<bip39::Error> for WalletError {
	fn from(error: bip39::Error) -> Self {
		WalletError::CreationError { message: error.to_string() }
	}
}

impl From<bitcoin::key::UncompressedPublicKeyError> for WalletError {
	fn from(error: bitcoin::key::UncompressedPublicKeyError) -> Self {
		WalletError::PublicKeyError { message: error.to_string() }
	}
}

impl From<DriverError> for WalletError {
	fn from(error: DriverError) -> Self {
		WalletError::IOError { message: error.to_string() }
	}
}

/// Error type for coin operations
#[derive(Debug, PartialEq, Snafu)]
#[snafu(visibility(pub))]
pub enum CoinError {
	/// Invalid coin type
	#[snafu(display("Invalid coin type: {message}"))]
	InvalidCoinType { message: String },
}

pub type CoinResult<T = ()> = Result<T, CoinError>;

/// Convert CoinError to WalletError
impl From<CoinError> for WalletError {
	fn from(error: CoinError) -> Self {
		WalletError::CoinError { message: error.to_string(), source: error }
	}
}
