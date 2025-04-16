pub mod btc;
pub mod errors;
pub mod utils;

use errors::{WalletError, WalletResult};

/// Trait for BIP44-like derivation paths.
///
/// This trait defines the common interface for different Bitcoin Improvement
/// Proposals that follow the hierarchical deterministic wallet structure with
/// different derivation paths.
pub trait DerivationPathScheme: Send + Sync {
	/// Get the purpose value for this derivation path scheme.
	///
	/// The purpose is the first level in the BIP32 path structure:
	/// m/purpose'/coin_type'/account'/change/address_index
	///
	/// # Returns
	/// * `u32` - The purpose value (e.g., 44 for BIP44, 84 for BIP84, 86 for
	///   BIP86)
	fn purpose() -> u32;

	/// Get the descriptor prefix for this derivation path scheme.
	///
	/// The descriptor prefix identifies the script type used for the addresses.
	///
	/// # Returns
	/// * `&'static str` - The descriptor prefix (e.g., "pkh" for P2PKH, "wpkh"
	///   for P2WPKH, "tr" for P2TR)
	fn descriptor_prefix() -> &'static str;

	/// Get the descriptor format for this derivation path scheme.
	///
	/// This method generates the external (receiving) and internal (change)
	/// descriptors for the wallet based on the derivation path scheme.
	///
	/// # Arguments
	/// * `fingerprint` - The master key fingerprint
	/// * `coin_type` - The coin type (0 for Bitcoin, 1 for Bitcoin Testnet)
	/// * `account` - The account index
	/// * `xprv` - The extended private key
	///
	/// # Returns
	/// * `(String, String)` - A tuple of (external_descriptor,
	///   internal_descriptor)
	fn descriptor_format(fingerprint: &str, coin_type: u32, account: u32, xprv: &str) -> (String, String);
}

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
pub trait Wallet: Send + Sync + Sized {
	/// Encrypts the wallet's mnemonic phrase using the provided passphrase.
	///
	/// This method uses XOR encryption with a key derived from the passphrase
	/// using SHA-256. The encrypted data is then hex-encoded for storage.
	///
	/// # Parameters
	/// * `mnemonic` - The mnemonic phrase to encrypt
	/// * `passphrase` - The passphrase to encrypt the mnemonic with (typically
	///   a PIN)
	///
	/// # Returns
	/// * `WalletResult<String>` - The hex-encoded encrypted mnemonic or an
	///   error
	fn encrypt(&self, mnemonic: String, passphrase: &str) -> WalletResult<String>;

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
