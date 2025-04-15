pub mod btc;
pub mod errors;
pub mod utils;

use core::fmt::Debug;

use errors::{WalletError, WalletResult};

/// Payment URI trait for cryptocurrency payment URIs
///
/// This trait defines a standard interface for creating payment URIs
/// across different cryptocurrency networks.
pub trait PaymentURI: Send + Sync + Sized {
	/// Create a new payment URI with the given address
	fn new(address: &str) -> WalletResult<Self>;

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

/// Wallet trait
pub trait Wallet: Debug + Send + Sync + Sized {
	/// Encrypts the wallet's mnemonic phrase using the provided passphrase.
	///
	/// This method uses XOR encryption with a key derived from the passphrase
	/// using SHA-256. The encrypted data is then hex-encoded for storage.
	///
	/// # Parameters
	/// * `passphrase` - The passphrase to encrypt the mnemonic with (typically
	///   a PIN)
	///
	/// # Returns
	/// * `WalletResult<String>` - The hex-encoded encrypted mnemonic or an
	///   error
	fn encrypt(&self, passphrase: &str) -> WalletResult<String>;

	/// Creates a wallet from an encrypted seed and passphrase
	///
	/// This method decrypts the encrypted seed using the provided passphrase,
	/// validates the resulting mnemonic, and creates a new wallet instance.
	/// It's typically used for wallet restoration or PIN verification.
	///
	/// # Parameters
	/// * `encrypted_seed` - The hex-encoded encrypted mnemonic
	/// * `passphrase` - The passphrase to decrypt the mnemonic (typically a
	///   PIN)
	///
	/// # Returns
	/// * `WalletResult<Self>` - A new wallet instance or an error (e.g.,
	///   incorrect PIN)
	fn from_encrypted_seed(encrypted_seed: &str, passphrase: &str) -> WalletResult<Self>;

	/// Get the xpub for the wallet
	///
	/// Returns the extended public key (xpub) for the wallet, which can be used
	/// to generate addresses without exposing private keys.
	///
	/// # Returns
	/// * `WalletResult<String>` - The wallet's xpub or an error
	fn get_xpub(&self) -> WalletResult<String>;

	/// Get the fingerprint for the master key.
	///
	/// The fingerprint is a short identifier for the master key,
	/// used in descriptors and for key identification.
	///
	/// # Returns
	/// * `WalletResult<String>` - The master key fingerprint as a hex string or
	///   an error
	fn get_fingerprint(&self) -> WalletResult<String>;

	/// Get the external descriptor (for receiving addresses)
	fn get_external_descriptor(&self) -> Option<String> {
		None
	}

	/// Get the internal descriptor (for change addresses)
	fn get_internal_descriptor(&self) -> Option<String> {
		None
	}
}
