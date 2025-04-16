use alloc::boxed::Box;
use core::convert::TryFrom;
use core::marker::PhantomData;

use bdk_wallet::bitcoin::bip32::{Xpriv, Xpub};
use bdk_wallet::bitcoin::secp256k1::Secp256k1;
use bdk_wallet::bitcoin::Network;
use bdk_wallet::keys::bip39::Mnemonic;
use bdk_wallet::keys::ScriptContext;
use bdk_wallet::keys::{DerivableKey, ExtendedKey as BDKExtendedKey};
use bdk_wallet::miniscript::Legacy;

use secrecy::{ExposeSecret, SecretBox};
use zeroize::Zeroize;

use crate::core::errors::{WalletError, WalletResult};
use crate::core::utils::constant_time::execute_in_constant_time;

/// BIP32 implementation for Hierarchical Deterministic wallets
///
/// BIP32 defines a standard for deriving a tree of keys from a single seed.
/// This allows for creating a hierarchical wallet structure where child keys
/// can be derived from parent keys.
///
/// See: https://github.com/bitcoin/bips/blob/master/bip-0032.mediawiki
#[derive(Zeroize)]
#[zeroize(drop)]
pub struct ExtendedKey<Context: ScriptContext> {
	_phantom: PhantomData<Context>,
	/// The mnemonic used to generate the seed (optional, zeroized)
	mnemonic: Option<SecretBox<String>>,
	/// The extended private key (xprv) as a Base58-encoded string (zeroized)
	xprv: Option<SecretBox<String>>,
	/// The derivation path (e.g., "m/44'/0'/0'")
	path: String,
	/// The Bitcoin network (not sensitive)
	#[zeroize(skip)]
	network: Network,
}

impl ExtendedKey<Legacy> {
	/// Create a new BIP32 extended key from a mnemonic and derivation path
	///
	/// # Arguments
	/// * `mnemonic` - The BIP39 mnemonic
	/// * `path` - The derivation path (e.g., "m/44'/0'/0'/0/0")
	/// * `network` - The Bitcoin network
	///
	/// # Returns
	/// * `WalletResult<Self>` - The BIP32 extended key or an error
	pub fn from_mnemonic(mnemonic: String, path: &str, network: Network) -> WalletResult<Self> {
		// Validate the mnemonic
		let mnemonic_obj = execute_in_constant_time(|| Mnemonic::parse(mnemonic), 1 * 1000 * 500 /* 500ms */)
			.map_err(|e| WalletError::DerivationError { message: format!("Invalid mnemonic: {}", e) })?;

		// Validate the derivation path (basic format check)
		if !path.starts_with("m/") || path.contains("//") || path.contains("'/'") {
			return Err(WalletError::DerivationError { message: format!("Invalid derivation path: {}", path) });
		}

		// Derive the extended private key (xprv)
		let key: BDKExtendedKey<Legacy> = execute_in_constant_time(
			|| {
				mnemonic_obj
					.clone()
					.into_extended_key()
			},
			1 * 1000 * 500, /* 500ms */
		)
		.map_err(|e| WalletError::DerivationError { message: e.to_string() })?;

		let xprv = execute_in_constant_time(|| key.into_xprv(network), 1 * 1000 * 500 /* 500ms */)
			.ok_or_else(|| WalletError::DerivationError { message: "Failed to derive private key".to_string() })?;

		// Serialize xprv to Base58
		let xprv = Some(SecretBox::new(Box::new(xprv.to_string())));
		let mnemonic = Some(SecretBox::new(Box::new(mnemonic_obj.to_string())));
		let path: String = path.to_string();
		let _phantom = PhantomData;

		Ok(Self { mnemonic, network, xprv, path, _phantom })
	}

	/// Get the network
	///
	/// # Returns
	/// * `Network` - The Bitcoin network
	pub fn network(&self) -> Network {
		self.network
	}

	/// Get the derivation path
	///
	/// # Returns
	/// * `&str` - The derivation path
	pub fn path(&self) -> &str {
		&self.path
	}

	/// Get the extended key
	///
	/// # Returns
	/// * `WalletResult<BDKExtendedKey>` - The extended key or an error
	fn get_extended_key(&self) -> WalletResult<BDKExtendedKey<Legacy>> {
		if let Some(mnemonic) = &self.mnemonic {
			let mnemonic = mnemonic.expose_secret();
			let mnemonic = Self::mnemonic_from_str(mnemonic)?;

			execute_in_constant_time(
				|| <Mnemonic as DerivableKey<Legacy>>::into_extended_key(mnemonic),
				1 * 1000 * 500, /* 500ms */
			)
			.map_err(|e| WalletError::DerivationError { message: format!("Failed to generate extended key: {}", e) })
		} else {
			Err(WalletError::DerivationError { message: "No mnemonic available to generate extended key".to_string() })
		}
	}
	/// Get the master key fingerprint
	///
	/// # Returns
	/// * `WalletResult<String>` - The master key fingerprint as a hex string
	pub fn get_fingerprint(&self) -> WalletResult<String> {
		// Try to get the private key first
		match self.get_xpriv() {
			Ok(xprv) => {
				let secp = Secp256k1::new();
				let fingerprint = xprv.fingerprint(&secp);
				Ok(fingerprint.to_string())
			}
			Err(_) => {
				// If no private key, get the public key
				let xpub = self.get_xpub()?;
				let fingerprint = xpub.fingerprint();
				Ok(fingerprint.to_string())
			}
		}
	}

	/// Derive a child key from this key
	///
	/// # Arguments
	/// * `path` - The derivation path relative to this key (e.g., "0/0" or
	///   "1'/0")
	///
	/// # Returns
	/// * `WalletResult<Self>` - The derived key or an error
	pub fn derive_child(&self, path: &str) -> WalletResult<Self> {
		// Normalize the path to ensure it doesn't start with 'm/'
		let normalized_path = path.trim_start_matches("m/");

		// Construct the full path by combining the current path with the new path
		let full_path = if self
			.path
			.ends_with("/")
		{
			format!("{}{}", self.path, normalized_path)
		} else if normalized_path.is_empty() {
			self.path
				.clone()
		} else {
			format!("{}/{}", self.path, normalized_path)
		};

		// If we have a mnemonic, we can derive the child key directly
		if let Some(mnemonic) = &self.mnemonic {
			let mnemonic = mnemonic.expose_secret();
			let mnemonic = Self::mnemonic_from_str(mnemonic)?;

			execute_in_constant_time(
				|| ExtendedKey::from_mnemonic(mnemonic.to_string(), &full_path, self.network),
				1 * 1000 * 500, /* 500ms */
			)
		} else {
			// If we don't have a mnemonic, we can't derive the child key
			Err(WalletError::DerivationError { message: "Cannot derive child key without mnemonic".to_string() })
		}
	}

	/// Check if this key is a private key
	///
	/// # Returns
	/// * `bool` - True if this is a private key, false otherwise
	pub fn is_private(&self) -> bool {
		self.get_xpriv()
			.is_ok()
	}

	/// Get the private key (xprv) if available
	///
	/// # Returns
	/// * `WalletResult<Xpriv>` - The private key or an error
	fn get_xpriv(&self) -> WalletResult<Xpriv> {
		let xkey = self.get_extended_key()?;
		xkey.into_xprv(self.network)
			.ok_or_else(|| WalletError::DerivationError { message: "Failed to get private key".to_string() })
	}

	/// Get the public key (xpub)
	///
	/// # Returns
	/// * `WalletResult<Xpub>` - The public key or an error
	fn get_xpub(&self) -> WalletResult<Xpub> {
		let secp = Secp256k1::new();
		let xkey = self.get_extended_key()?;

		// Try to get the public key directly
		Ok(xkey.into_xpub(self.network, &secp))
	}

	/// Parse a mnemonic from a string
	///
	/// # Arguments
	/// * `mnemonic` - The mnemonic as a string
	///
	/// # Returns
	/// * `WalletResult<Mnemonic>` - The mnemonic or an error
	fn mnemonic_from_str(mnemonic: &str) -> WalletResult<Mnemonic> {
		execute_in_constant_time(|| Mnemonic::parse(mnemonic), 1 * 1000 * 500 /* 500ms */)
			.map_err(|e| WalletError::DerivationError { message: format!("Invalid mnemonic: {}", e) })
	}
}

/// Implementation of TryFrom for converting an ExtendedKey to a String
impl TryFrom<ExtendedKey<Legacy>> for String {
	type Error = WalletError;

	/// Try to convert an ExtendedKey to a String
	///
	/// # Arguments
	/// * `key` - The ExtendedKey to convert
	///
	/// # Returns
	/// * `Result<String, WalletError>` - The string representation or an error
	fn try_from(key: ExtendedKey<Legacy>) -> Result<Self, Self::Error> {
		// Try to get the private key first
		match key.get_xpriv() {
			Ok(xprv) => Ok(xprv.to_string()),
			Err(_) => {
				// If no private key, get the public key
				let xpub = key.get_xpub()?;
				Ok(xpub.to_string())
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use bdk_wallet::keys::bip39::Mnemonic;

	#[test]
	fn test_bip32_from_mnemonic() {
		let mnemonic_str =
			"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
		let mnemonic = Mnemonic::parse(mnemonic_str).unwrap();
		let path = "m/44'/0'/0'/0/0";
		let network = Network::Bitcoin;

		let key = ExtendedKey::from_mnemonic(&mnemonic, path, network).unwrap();

		assert_eq!(key.path(), path);
		assert_eq!(key.network(), network);
		assert!(key.is_private());
	}

	#[test]
	fn test_bip32_to_string() {
		let mnemonic_str =
			"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
		let mnemonic = Mnemonic::parse(mnemonic_str).unwrap();
		let path = "m/44'/0'/0'/0/0";
		let network = Network::Bitcoin;

		let key = ExtendedKey::from_mnemonic(&mnemonic, path, network).unwrap();

		// Convert to string using TryFrom
		let key_str = String::try_from(&key).unwrap();
		assert!(!key_str.is_empty());
		assert!(key_str.starts_with("xprv"));

		// Also test the deprecated to_string method
		#[allow(deprecated)]
		let key_str2 = key
			.to_string()
			.unwrap();
		assert_eq!(key_str, key_str2);
	}

	#[test]
	fn test_bip32_fingerprint() {
		let mnemonic_str =
			"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
		let mnemonic = Mnemonic::parse(mnemonic_str).unwrap();
		let path = "m/44'/0'/0'/0/0";
		let network = Network::Bitcoin;

		let key = ExtendedKey::from_mnemonic(&mnemonic, path, network).unwrap();

		// Get the fingerprint using TryFrom
		let fingerprint = Fingerprint::try_from(&key).unwrap();
		assert!(!fingerprint
			.0
			.is_empty());

		// Also test the deprecated fingerprint method
		#[allow(deprecated)]
		let fingerprint_str = key
			.fingerprint()
			.unwrap();
		assert_eq!(fingerprint.0, fingerprint_str);
	}

	#[test]
	fn test_bip32_derive_child() {
		let mnemonic_str =
			"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
		let mnemonic = Mnemonic::parse(mnemonic_str).unwrap();
		let path = "m/44'/0'/0'";
		let network = Network::Bitcoin;

		let key = ExtendedKey::from_mnemonic(&mnemonic, path, network).unwrap();

		// Derive a child key with a relative path
		let child_path = "0/0";
		let child_key = key
			.derive_child(child_path)
			.unwrap();

		// Check that the child key has the correct path
		assert_eq!(child_key.path(), "m/44'/0'/0'/0/0");
		assert_eq!(child_key.network(), network);
		assert!(child_key.is_private());

		// Derive a child key with a hardened path
		let hardened_path = "1'/0";
		let hardened_key = key
			.derive_child(hardened_path)
			.unwrap();

		// Check that the hardened key has the correct path
		assert_eq!(hardened_key.path(), "m/44'/0'/0'/1'/0");
		assert_eq!(hardened_key.network(), network);
		assert!(hardened_key.is_private());

		// Derive a child key with an empty path (should return the same key)
		let same_key = key
			.derive_child("")
			.unwrap();
		assert_eq!(same_key.path(), path);
		assert_eq!(same_key.network(), network);
		assert!(same_key.is_private());

		// Derive a child key with a path that includes 'm/' prefix
		let prefixed_path = "m/0/0";
		let prefixed_key = key
			.derive_child(prefixed_path)
			.unwrap();
		assert_eq!(prefixed_key.path(), "m/44'/0'/0'/0/0");
		assert_eq!(prefixed_key.network(), network);
		assert!(prefixed_key.is_private());
	}
}
