pub mod btc;
pub mod errors;
pub mod utils;

use strum::{Display, EnumIter, EnumString, FromRepr};

use errors::{CoinError, CoinResult, WalletError, WalletResult};

/// Represents different coin types according to SLIP-0044 standard
///
/// The coin type is the second level in the BIP32 path structure:
/// m/purpose'/coin_type'/account'/change/address_index
///
/// See: https://github.com/satoshilabs/slips/blob/master/slip-0044.md
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, EnumString, EnumIter, FromRepr)]
#[repr(u32)]
pub enum CoinType {
	/// Bitcoin Mainnet (0)
	#[strum(serialize = "Bitcoin")]
	Bitcoin = 0,

	/// Bitcoin Testnet (1)
	#[strum(serialize = "Bitcoin Testnet")]
	TestNet = 1,
}

// Implement From<CoinType> for u32
impl From<CoinType> for u32 {
	fn from(coin_type: CoinType) -> Self {
		coin_type as u32
	}
}

// Implement TryFrom<u32> for CoinType
impl TryFrom<u32> for CoinType {
	type Error = CoinError;

	fn try_from(value: u32) -> CoinResult<Self> {
		Self::from_repr(value).ok_or(CoinError::InvalidCoinType { message: "Invalid coin type".to_string() })
	}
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
	fn get_master_fingerprint(&self) -> WalletResult<String>;

	/// Get the external descriptor (for receiving addresses)
	fn get_external_descriptor(&self) -> Option<String> {
		None
	}

	/// Get the internal descriptor (for change addresses)
	fn get_internal_descriptor(&self) -> Option<String> {
		None
	}
}
