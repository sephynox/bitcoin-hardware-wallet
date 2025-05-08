use alloc::string::FromUtf8Error;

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

	/// Error during wallet encryption/decryption
	#[snafu(display("Encryption error: {message}"))]
	CryptoError { message: String, source: CryptoError },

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

	/// Export error
	#[snafu(display("Export error: {message}"))]
	ExportError { message: String },

	#[snafu(display("Coin error: {message}"))]
	CoinError { message: String, source: CoinError },

	#[snafu(whatever, display("{message}"))]
	Whatever {
		message: String,
		#[snafu(source(from(Box<dyn core::error::Error>, Some)))]
		source: Option<Box<dyn core::error::Error>>,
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

impl From<DriverError> for WalletError {
	fn from(error: DriverError) -> Self {
		WalletError::IOError { message: error.to_string() }
	}
}

impl From<CryptoError> for WalletError {
	fn from(error: CryptoError) -> Self {
		WalletError::CryptoError { message: error.to_string(), source: error }
	}
}

impl From<ExportError> for WalletError {
	fn from(error: ExportError) -> Self {
		WalletError::ExportError { message: error.to_string() }
	}
}

impl From<PaymentError> for WalletError {
	fn from(error: PaymentError) -> Self {
		match error {
			PaymentError::InvalidPaymentAmount { message } => WalletError::InvalidAmount { message },
			PaymentError::InvalidPaymentPrameter { message } => WalletError::InvalidParameter { message },
			PaymentError::PaymentUriEncodingError { message } => WalletError::InvalidParameter { message },
			PaymentError::InvalidPaymentURI { message } => WalletError::InvalidParameter { message },
		}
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

/// Error type for crypto operations
#[derive(Debug, PartialEq, Snafu)]
#[snafu(visibility(pub))]
pub enum CryptoError {
	#[snafu(display("Failed to encrypt data: {source}"))]
	AesError { source: aes_gcm::Error },

	#[snafu(display("Decryption error: {message}"))]
	DecryptError { message: String },

	#[snafu(display("Invalid encrypted data format: {message}"))]
	InvalidFormat { message: String },

	#[snafu(display("Invalid length: {message}"))]
	InvalidLength { message: String },

	#[snafu(display("Failed to convert decrypted data to string: {source}"))]
	Utf8Conversion { source: FromUtf8Error },
}

pub type CryptoResult<T = ()> = Result<T, CryptoError>;

impl From<aes_gcm::aead::Error> for CryptoError {
	fn from(error: aes_gcm::aead::Error) -> Self {
		CryptoError::AesError { source: error }
	}
}

impl From<hmac::digest::InvalidLength> for CryptoError {
	fn from(error: hmac::digest::InvalidLength) -> Self {
		CryptoError::InvalidLength { message: error.to_string() }
	}
}

/// Error type for export operations
#[derive(Debug, PartialEq, Snafu)]
#[snafu(visibility(pub))]
pub enum ExportError {
	/// Error during wallet encryption/decryption
	#[snafu(display("Encryption error: {message}"))]
	EncryptionError { message: String, source: CryptoError },

	/// Encoding error
	#[snafu(display("Encoding error: {message}"))]
	EncodingError { message: String },

	/// File error
	#[snafu(display("File error: {message}"))]
	FileError { message: String },
}

pub type ExportResult<T = ()> = Result<T, ExportError>;

impl From<CryptoError> for ExportError {
	fn from(error: CryptoError) -> Self {
		ExportError::EncryptionError { message: error.to_string(), source: error }
	}
}

impl From<base64::DecodeError> for ExportError {
	fn from(error: base64::DecodeError) -> Self {
		ExportError::EncodingError { message: error.to_string() }
	}
}

impl From<alloc::string::FromUtf8Error> for ExportError {
	fn from(error: alloc::string::FromUtf8Error) -> Self {
		ExportError::EncodingError { message: error.to_string() }
	}
}

impl From<serde_json::Error> for ExportError {
	fn from(error: serde_json::Error) -> Self {
		ExportError::EncodingError { message: error.to_string() }
	}
}

impl From<DriverError> for ExportError {
	fn from(error: DriverError) -> Self {
		ExportError::FileError { message: error.to_string() }
	}
}

/// Error type for export operations
#[derive(Debug, PartialEq, Snafu)]
#[snafu(visibility(pub))]
pub enum PaymentError {
	/// Invalid amount
	#[snafu(display("Invalid amount: {message}"))]
	InvalidPaymentAmount { message: String },

	/// Invalid parameter
	#[snafu(display("Invalid parameter: {message}"))]
	InvalidPaymentPrameter { message: String },

	#[snafu(display("URI encoding error: {message}"))]
	PaymentUriEncodingError { message: String },

	#[snafu(display("Invalid payment URI: {message}"))]
	InvalidPaymentURI { message: String },
}

pub type PaymentResult<T = ()> = Result<T, PaymentError>;

impl From<fluent_uri::error::BuildError> for PaymentError {
	fn from(error: fluent_uri::error::BuildError) -> Self {
		PaymentError::PaymentUriEncodingError { message: error.to_string() }
	}
}

/// Error type for address operations
#[derive(Debug, PartialEq, Snafu)]
#[snafu(visibility(pub))]
pub enum AddressError {
	#[snafu(display("Invalid address: {message}"))]
	InvalidAddressFormat { message: String },
}

pub type AddressResult<T = ()> = Result<T, AddressError>;
