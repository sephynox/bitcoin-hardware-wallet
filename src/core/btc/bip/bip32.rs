use alloc::boxed::Box;
use core::convert::TryFrom;
use core::marker::PhantomData;
use core::str::FromStr;

use bip39::Mnemonic;
use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;
use bitcoin::Network;
use secrecy::{ExposeSecret, SecretBox};
use zeroize::Zeroize;

use crate::core::btc::bip::bip44::Legacy;
use crate::core::btc::bip::bip84::Segwitv0;
use crate::core::btc::bip::bip86::Tap;
use crate::core::btc::ScriptContext;
use crate::core::errors::{WalletError, WalletResult};
use crate::core::utils::constant_time::execute_in_constant_time;

/// Trait defining common functionality for BIP32 extended keys
pub trait BIP32Key {
	/// Get the network.
	///
	/// # Returns
	/// * `Network` - The Bitcoin network
	fn network(&self) -> Network;

	/// Get the derivation path.
	///
	/// # Returns
	/// * `&str` - The derivation path
	fn path(&self) -> &str;

	/// Derive a child key from this key.
	///
	/// # Arguments
	/// * `path` - The derivation path relative to this key (e.g., "0/0" or
	///   "1'/0") or absolute (e.g., "m/0/0")
	///
	/// # Returns
	/// * `WalletResult<Self>` - The derived key or an error
	fn derive_child(&self, path: &str) -> WalletResult<Self>
	where
		Self: Sized;

	/// Get the master key fingerprint.
	///
	/// # Returns
	/// * `WalletResult<String>` - The master key fingerprint as a hex string
	fn get_fingerprint(&self) -> WalletResult<String>;

	/// Get the parent key fingerprint.
	///
	/// # Returns
	/// * `WalletResult<[u8; 4]>` - The parent key fingerprint as a byte array
	fn get_parent_fingerprint(&self) -> WalletResult<[u8; 4]>;

	/// Get the child number.
	///
	/// # Returns
	/// * `WalletResult<u32>` - The child number
	fn get_child_number(&self) -> WalletResult<u32>;

	/// Check if this key is a private key.
	///
	/// # Returns
	/// * `bool` - True if this is a private key, false otherwise
	fn is_private(&self) -> bool;

	/// Get the private key (xprv) if available.
	///
	/// # Returns
	/// * `WalletResult<Xpriv>` - The private key or an error
	fn get_xpriv(&self) -> WalletResult<Xpriv>;

	/// Get the public key (xpub).
	///
	/// # Returns
	/// * `WalletResult<Xpub>` - The public key or an error
	fn get_xpub(&self) -> WalletResult<Xpub>;

	/// Validate a derivation path.
	///
	/// # Arguments
	/// * `path` - The derivation path to validate
	///
	/// # Returns
	/// * `WalletResult<()>` - Ok if the path is valid, Err otherwise
	fn validate_path(path: &str) -> WalletResult<()>;
}

/// BIP32 implementation for Hierarchical Deterministic wallets.
///
/// BIP32 defines a standard for deriving a tree of keys from a single seed.
/// This allows for creating a hierarchical wallet structure where child keys
/// can be derived from parent keys.
///
/// # Security
/// - Sensitive data is protected using `SecretBox` and `Zeroize`
/// - Sensitive operations occur in constant-time
///
/// See: https://github.com/bitcoin/bips/blob/master/bip-0032.mediawiki
#[derive(Debug, Zeroize)]
#[zeroize(drop)]
pub struct ExtendedKey<Context: ScriptContext> {
	_phantom: PhantomData<Context>,
	/// The extended private key (xprv) as a Base58-encoded string (zeroized)
	xprv: Option<SecretBox<String>>,
	/// The derivation path (e.g., "m/44'/0'/0'")
	path: SecretBox<String>,
	/// The fingerprint of the master key (not sensitive)
	#[zeroize(skip)]
	fingerprint: [u8; 4],
	/// The Bitcoin network (not sensitive)
	#[zeroize(skip)]
	network: Network,
}

impl<Context: ScriptContext> ExtendedKey<Context> {
	/// Create a new BIP32 extended key from a mnemonic and derivation path.
	///
	/// # Arguments
	/// * `mnemonic` - The BIP39 mnemonic
	/// * `path` - The derivation path (e.g., "m/44'/0'/0'/0/0")
	/// * `network` - The Bitcoin network
	///
	/// # Returns
	/// * `WalletResult<Self>` - The BIP32 extended key or an error
	pub fn from_mnemonic(
		mnemonic: &Mnemonic,
		path: &str,
		network: Network,
		passphrase: Option<String>,
	) -> WalletResult<Self> {
		// Validate the derivation path
		Self::validate_path(path)?;

		// Derive the master key from the mnemonic
		let master_key = execute_in_constant_time(
			|| {
				let passphrase = passphrase.unwrap_or("".to_string());
				// Generate the seed from the mnemonic
				let seed = mnemonic.to_seed(passphrase);

				// Create the master key from the seed
				Xpriv::new_master(network, &seed).map_err(|e| {
					WalletError::DerivationError { message: format!("Failed to create master key: {}", e) }
				})
			},
			1000 * 500, // 500ms
		)?;

		// If the path is just "m", use the master key directly
		if path == "m" {
			let secp = Secp256k1::new();
			let fingerprint = master_key
				.fingerprint(&secp)
				.to_bytes();

			return Ok(Self {
				_phantom: PhantomData,
				xprv: Some(SecretBox::new(Box::new(master_key.to_string()))),
				path: SecretBox::new(Box::new(path.to_string())),
				fingerprint,
				network,
			});
		}

		// Derive the child key at the specified path
		let secp = Secp256k1::new();
		let deriv_path = DerivationPath::from_str(path)?;
		let child_key = execute_in_constant_time(
			|| master_key.derive_priv(&secp, &deriv_path),
			1000 * 500, // 500ms
		)?;

		// Get the fingerprint
		let fingerprint = child_key
			.fingerprint(&secp)
			.to_bytes();

		Ok(Self {
			_phantom: PhantomData,
			xprv: Some(SecretBox::new(Box::new(child_key.to_string()))),
			path: SecretBox::new(Box::new(path.to_string())),
			fingerprint,
			network,
		})
	}

	/// Create a new BIP32 extended key from an xprv string and derivation path.
	///
	/// # Arguments
	/// * `xprv_str` - The extended private key (xprv) as a string
	/// * `path` - The derivation path (e.g., "m/44'/0'/0'/0/0")
	/// * `network` - The Bitcoin network
	///
	/// # Returns
	/// * `WalletResult<Self>` - The BIP32 extended key or an error
	pub fn from_xprv_str(xprv_str: &str, path: &str, network: Network) -> WalletResult<Self> {
		let xprv = execute_in_constant_time(|| Xpriv::from_str(xprv_str), 1000 * 500 /* 500ms */)?;
		Self::from_xprv(xprv, path, network)
	}

	/// Create a new BIP32 extended key from an Xpriv and derivation path.
	///
	/// # Arguments
	/// * `xprv` - The extended private key (xprv)
	/// * `path` - The derivation path (e.g., "m/44'/0'/0'/0/0")
	/// * `network` - The Bitcoin network
	///
	/// # Returns
	/// * `WalletResult<Self>` - The BIP32 extended key or an error
	pub fn from_xprv(xprv: Xpriv, path: &str, network: Network) -> WalletResult<Self> {
		if path.is_empty() {
			return Err(WalletError::DerivationError { message: "Empty derivation path not allowed".to_string() });
		}

		// Validate the path
		<Self as BIP32Key>::validate_path(path)?;

		let secp = Secp256k1::new();
		let child_xprv = if path == "m" {
			xprv
		} else {
			let deriv_path = DerivationPath::from_str(path)?;
			execute_in_constant_time(|| xprv.derive_priv(&secp, &deriv_path), 1000 * 500)?
		};
		let fingerprint = child_xprv
			.fingerprint(&secp)
			.to_bytes();

		Ok(Self {
			_phantom: PhantomData,
			xprv: Some(SecretBox::new(Box::new(child_xprv.to_string()))),
			path: SecretBox::new(Box::new(path.to_string())),
			fingerprint,
			network,
		})
	}

	/// Get the network.
	///
	/// # Returns
	/// * `Network` - The Bitcoin network
	pub fn network(&self) -> Network {
		self.network
	}

	/// Get the derivation path.
	///
	/// # Returns
	/// * `&str` - The derivation path
	pub fn path(&self) -> &str {
		&self
			.path
			.expose_secret()
	}

	/// Derive a child key from this key.
	///
	/// # Arguments
	/// * `path` - The derivation path relative to this key (e.g., "0/0" or
	///   "1'/0") or absolute (e.g., "m/0/0")
	///
	/// # Returns
	/// * `WalletResult<Self>` - The derived key or an error
	pub fn derive_child(&self, path: &str) -> WalletResult<Self> {
		let normalized_path = path.trim_start_matches("m/");
		if normalized_path.is_empty() {
			return Err(WalletError::DerivationError { message: "Empty derivation path not allowed".to_string() });
		}

		let current_path = self
			.path
			.expose_secret();
		let full_path = if path == "m" {
			current_path.clone()
		} else if current_path == "m" || current_path.is_empty() {
			format!("m/{}", normalized_path)
		} else {
			format!("{}/{}", current_path, normalized_path)
		};

		let xprv = self.get_xpriv()?;
		Self::from_xprv(xprv, &full_path, self.network)
	}

	/// Get the master key fingerprint.
	///
	/// # Returns
	/// * `WalletResult<String>` - The master key fingerprint as a hex string
	pub fn get_fingerprint(&self) -> WalletResult<String> {
		Ok(hex::encode(self.fingerprint))
	}

	/// Get the parent key fingerprint.
	///
	/// # Returns
	/// * `WalletResult<[u8; 4]>` - The parent key fingerprint as a byte array
	pub fn get_parent_fingerprint(&self) -> WalletResult<[u8; 4]> {
		let xprv = self.get_xpriv()?;
		Ok(xprv
			.parent_fingerprint
			.to_bytes())
	}

	/// Get the child number.
	///
	/// # Returns
	/// * `WalletResult<u32>` - The child number
	pub fn get_child_number(&self) -> WalletResult<u32> {
		let xprv = self.get_xpriv()?;
		Ok(xprv
			.child_number
			.into())
	}

	/// Check if this key is a private key.
	///
	/// # Returns
	/// * `bool` - True if this is a private key, false otherwise
	pub fn is_private(&self) -> bool {
		self.get_xpriv()
			.is_ok()
	}

	/// Get the private key (xprv) if available.
	///
	/// # Returns
	/// * `WalletResult<Xpriv>` - The private key or an error
	fn get_xpriv(&self) -> WalletResult<Xpriv> {
		let path = self
			.path
			.expose_secret();
		let xprv_str = self
			.xprv
			.as_ref()
			.ok_or_else(|| {
				WalletError::DerivationError { message: format!("No private key available at path {}", path) }
			})?;

		Ok(Xpriv::from_str(xprv_str.expose_secret())?)
	}

	/// Get the public key (xpub).
	///
	/// # Returns
	/// * `WalletResult<Xpub>` - The public key or an error
	fn get_xpub(&self) -> WalletResult<Xpub> {
		let secp = Secp256k1::new();
		let xprv = self.get_xpriv()?;

		Ok(Xpub::from_priv(&secp, &xprv))
	}
}

impl<Context: ScriptContext> BIP32Key for ExtendedKey<Context> {
	fn network(&self) -> Network {
		self.network
	}

	fn path(&self) -> &str {
		&self
			.path
			.expose_secret()
	}

	fn derive_child(&self, path: &str) -> WalletResult<Self> {
		let normalized_path = path.trim_start_matches("m/");
		if normalized_path.is_empty() {
			return Err(WalletError::DerivationError { message: "Empty derivation path not allowed".to_string() });
		}

		let current_path = self
			.path
			.expose_secret();
		let full_path = if path == "m" {
			current_path.clone()
		} else if current_path == "m" || current_path.is_empty() {
			format!("m/{}", normalized_path)
		} else {
			format!("{}/{}", current_path, normalized_path)
		};

		let xprv = self.get_xpriv()?;
		Self::from_xprv(xprv, &full_path, self.network)
	}

	fn get_fingerprint(&self) -> WalletResult<String> {
		Ok(hex::encode(self.fingerprint))
	}

	fn get_parent_fingerprint(&self) -> WalletResult<[u8; 4]> {
		let xprv = self.get_xpriv()?;
		Ok(xprv
			.parent_fingerprint
			.to_bytes())
	}

	fn get_child_number(&self) -> WalletResult<u32> {
		let xprv = self.get_xpriv()?;
		Ok(xprv
			.child_number
			.into())
	}

	fn is_private(&self) -> bool {
		self.get_xpriv()
			.is_ok()
	}

	fn get_xpriv(&self) -> WalletResult<Xpriv> {
		let current_path = self
			.path
			.expose_secret();
		let xprv_str = self
			.xprv
			.as_ref()
			.ok_or_else(|| {
				WalletError::DerivationError { message: format!("No private key available at path {}", current_path) }
			})?;

		Ok(Xpriv::from_str(xprv_str.expose_secret())?)
	}

	fn get_xpub(&self) -> WalletResult<Xpub> {
		let secp = Secp256k1::new();
		let xprv = self.get_xpriv()?;
		Ok(Xpub::from_priv(&secp, &xprv))
	}

	fn validate_path(path: &str) -> WalletResult<()> {
		let deriv_path = DerivationPath::from_str(path)?;
		let indices: Vec<_> = deriv_path
			.into_iter()
			.collect();

		// Enforce hardened indices for top levels (e.g., purpose, coin_type, account)
		for (i, index) in indices
			.iter()
			.enumerate()
			.take(3)
		{
			if !index.is_hardened() {
				log::error!("Invalid derivation path: index {} at level {} is not hardened", index, i);
				return Err(WalletError::DerivationError {
					message: format!(
						"Index {} at level {} (purpose, coin_type, or account) must be hardened",
						index, i
					),
				});
			}
		}

		Ok(())
	}
}

// Legacy address implementation (P2PKH)
impl ExtendedKey<Legacy> {}

// SegWit v0 address implementation (P2WPKH)
impl ExtendedKey<Segwitv0> {}

// Taproot address implementation (P2TR)
impl ExtendedKey<Tap> {}

/// Implementation of TryFrom for converting an ExtendedKey to a String
impl<Context: ScriptContext> TryFrom<ExtendedKey<Context>> for String {
	type Error = WalletError;

	/// Try to convert an ExtendedKey to a String
	///
	/// # Arguments
	/// * `key` - The ExtendedKey to convert
	///
	/// # Returns
	/// * `Result<String, WalletError>` - The string representation or an error
	fn try_from(key: ExtendedKey<Context>) -> Result<Self, Self::Error> {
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
	use bip39::Mnemonic;

	const TEST_MNEMONIC: &str =
		"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
	const TEST_PASSWORD: &str = "";
	const TEST_NETWORK: Network = Network::Bitcoin;

	#[test]
	fn test_bip32_from_mnemonic() {
		let mnemonic = Mnemonic::parse(TEST_MNEMONIC).unwrap();
		let path = "m/44'/0'/0'/0/0";
		let password = Some(TEST_PASSWORD.to_string());
		let key = ExtendedKey::from_mnemonic(&mnemonic, path, TEST_NETWORK, password).unwrap();

		assert_eq!(key.path(), path);
		assert_eq!(key.network(), network);
		assert!(key.is_private());
	}

	#[test]
	fn test_bip32_to_string() {
		let mnemonic = Mnemonic::parse(TEST_MNEMONIC).unwrap();
		let path = "m/44'/0'/0'/0/0";
		let password = Some(TEST_PASSWORD.to_string());
		let key = ExtendedKey::from_mnemonic(&mnemonic, path, TEST_NETWORK, password).unwrap();

		// Convert to string using TryFrom
		let key_str = String::try_from(&key).unwrap();
		assert!(!key_str.is_empty());
		assert!(key_str.starts_with("xprv"));

		// Also test the to_string method
		let key_str2 = key
			.to_string()
			.unwrap();
		assert_eq!(key_str, key_str2);
	}

	#[test]
	fn test_bip32_fingerprint() {
		let mnemonic = Mnemonic::parse(TEST_MNEMONIC).unwrap();
		let path = "m/44'/0'/0'/0/0";
		let password = Some(TEST_PASSWORD.to_string());
		let key = ExtendedKey::from_mnemonic(&mnemonic, path, TEST_NETWORK, password).unwrap();

		// Get the fingerprint using TryFrom
		let fingerprint = Fingerprint::try_from(&key).unwrap();
		assert!(!fingerprint
			.0
			.is_empty());

		// Also test the fingerprint method
		let fingerprint_str = key
			.fingerprint()
			.unwrap();
		assert_eq!(fingerprint.0, fingerprint_str);
	}

	#[test]
	fn test_bip32_derive_child() {
		let mnemonic = Mnemonic::parse(TEST_MNEMONIC).unwrap();
		let path = "m/44'/0'/0'";
		let password = Some(TEST_PASSWORD.to_string());
		let key = ExtendedKey::from_mnemonic(&mnemonic, path, TEST_NETWORK, password).unwrap();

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

	#[test]
	fn test_bip84_from_mnemonic() {
		let mnemonic = Mnemonic::parse(TEST_MNEMONIC).unwrap();
		let path = "m/84'/0'/0'/0/0";
		let password = Some(TEST_PASSWORD.to_string());
		let key = ExtendedKey::<Segwitv0>::from_mnemonic(&mnemonic, path, TEST_NETWORK, password).unwrap();

		assert_eq!(key.path(), path);
		assert!(key.is_private());
	}

	#[test]
	fn test_bip86_from_mnemonic() {
		let mnemonic = Mnemonic::parse(TEST_MNEMONIC).unwrap();
		let path = "m/86'/0'/0'/0/0";
		let password = Some(TEST_PASSWORD.to_string());
		let key = ExtendedKey::<Tap>::from_mnemonic(&mnemonic, path, TEST_NETWORK, password).unwrap();

		assert_eq!(key.path(), path);
		assert!(key.is_private());
	}

	#[test]
	fn test_bip32_metadata() {
		let mnemonic = Mnemonic::parse(TEST_MNEMONIC).unwrap();
		let path = "m/44'/0'/0'/0/0";
		let password = Some(TEST_PASSWORD.to_string());
		let key = ExtendedKey::<Legacy>::from_mnemonic(&mnemonic, path, TEST_NETWORK, password).unwrap();
		let parent_fp = key
			.get_parent_fingerprint()
			.unwrap();
		let child_num = key
			.get_child_number()
			.unwrap();

		assert_eq!(parent_fp.len(), 4);
		assert_eq!(child_num, 0);
	}
}
