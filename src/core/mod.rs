pub mod btc;
pub mod utils;

use core::fmt::Debug;

/// Wallet trait
pub trait Wallet: Debug + Send + Sync + Sized {
	/// Encrypt the wallet seed using the provided passphrase
	fn encrypt(&self, passphrase: &str) -> String;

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
