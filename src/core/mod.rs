pub mod btc;
pub mod utils;

use std::fmt::Debug;

/// Wallet trait
pub trait Wallet: Debug + Send + Sync + Sized {
	/// Encrypt the wallet seed using the provided passphrase
	fn encrypt(&self, passphrase: &str) -> String;
}
