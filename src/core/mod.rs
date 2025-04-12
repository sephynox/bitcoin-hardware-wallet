pub mod btc;
pub mod utils;

/// Wallet trait
pub trait Wallet {
	/// Encrypt the wallet seed using the provided passphrase
	fn encrypt(&self, passphrase: &str) -> String;
}
