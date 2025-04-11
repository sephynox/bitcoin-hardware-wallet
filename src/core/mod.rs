pub mod btc;
pub mod utils;

/// Wallet trait
pub trait Wallet {
	/// Create a new wallet from an existing mnemonic phrase
	fn from_mnemonic(seed: &str) -> Self;
	/// Create a new wallet from an existing encrypted mnemonic phrase
	fn from_encrypted_seed(
		seed: &str,
		passphrase: &str,
	) -> Result<Self, String>
	where
		Self: Sized;
	/// Encrypt the wallet using a BIP38 passphrase
	fn encrypt(&self, passphrase: &str) -> String;
}
