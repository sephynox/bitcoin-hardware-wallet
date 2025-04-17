use alloc::boxed::Box;
use core::convert::TryFrom;
use core::str::FromStr;

use bip39::Mnemonic;
use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;
use bitcoin::Network;
use secrecy::{ExposeSecret, SecretBox};
use zeroize::Zeroize;

use crate::core::errors::{WalletError, WalletResult};
use crate::core::utils::constant_time::execute_in_constant_time;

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
pub struct ExtendedKey {
	/// The extended private key (xprv) as a Base58-encoded string (zeroized)
	xprv: SecretBox<String>,
	/// The derivation path
	path: String,
	/// The fingerprint of the master key (not sensitive)
	#[zeroize(skip)]
	fingerprint: [u8; 4],
	/// The Bitcoin network (not sensitive)
	#[zeroize(skip)]
	network: Network,
}

impl ExtendedKey {
	/// Create a new BIP32 extended key from a mnemonic and derivation path.
	///
	/// # Arguments
	/// * `mnemonic` - The BIP39 mnemonic
	/// * `path` - The derivation path (e.g., "m/44'/0'/0'/0/0")
	/// * `network` - The Bitcoin network
	///
	/// # Returns
	/// The BIP32 extended key or an error
	pub fn from_mnemonic(
		mnemonic: SecretBox<Mnemonic>,
		path: &str,
		network: Network,
		passphrase: SecretBox<String>,
	) -> WalletResult<Self> {
		// Validate the derivation path
		Self::validate_path(path)?;

		// Get the passphrase
		let passphrase = passphrase.expose_secret();
		// Derive the master key from the mnemonic
		let mnemonic = mnemonic.expose_secret();
		let master_key = execute_in_constant_time(
			|| {
				// Generate the seed from the mnemonic
				let seed = mnemonic.to_seed(passphrase);

				// Create the master key from the seed
				Xpriv::new_master(network, &seed).map_err(|e| {
					WalletError::DerivationError { message: format!("Failed to create master key: {}", e) }
				})
			},
			1000 * 20000, // 20 seconds - This is slow
		)?;

		// If the path is just "m", use the master key directly
		if path == "m" {
			let secp = Secp256k1::new();
			let fingerprint = master_key
				.fingerprint(&secp)
				.to_bytes();

			return Ok(Self {
				xprv: SecretBox::new(Box::new(master_key.to_string())),
				path: path.to_string(),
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
			xprv: SecretBox::new(Box::new(child_key.to_string())),
			path: path.to_string(),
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
	/// The BIP32 extended key or an error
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
	/// The BIP32 extended key or an error
	pub fn from_xprv(xprv: Xpriv, path: &str, network: Network) -> WalletResult<Self> {
		if path.is_empty() {
			return Err(WalletError::DerivationError { message: "Empty derivation path not allowed".to_string() });
		}

		// Validate the path
		Self::validate_path(path)?;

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
			xprv: SecretBox::new(Box::new(child_xprv.to_string())),
			path: path.to_string(),
			fingerprint,
			network,
		})
	}

	/// Get the network.
	///
	/// # Returns
	/// The Bitcoin network
	pub fn network(&self) -> Network {
		self.network
	}

	/// Get the derivation path.
	///
	/// # Returns
	/// The derivation path
	pub fn path(&self) -> &str {
		&self.path
	}

	/// Derive a child key from this key.
	///
	/// # Arguments
	/// * `path` - The derivation path relative to this key (e.g., "0/0" or
	///   "1'/0") or absolute (e.g., "m/0/0")
	///
	/// # Returns
	/// The derived key or an error
	pub fn derive_child(&self, path: &str) -> WalletResult<Self> {
		let normalized_path = path.trim_start_matches("m/");
		if normalized_path.is_empty() {
			return Err(WalletError::DerivationError { message: "Empty derivation path not allowed".to_string() });
		}

		let current_path = &self.path;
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
	/// The master key fingerprint as a hex string
	pub fn get_fingerprint(&self) -> WalletResult<String> {
		Ok(hex::encode(self.fingerprint))
	}

	/// Get the parent key fingerprint.
	///
	/// # Returns
	/// The parent key fingerprint as a byte array
	pub fn get_parent_fingerprint(&self) -> WalletResult<[u8; 4]> {
		let xprv = self.get_xpriv()?;
		Ok(xprv
			.parent_fingerprint
			.to_bytes())
	}

	/// Get the child number.
	///
	/// # Returns
	/// The child number
	pub fn get_child_number(&self) -> WalletResult<u32> {
		let xprv = self.get_xpriv()?;
		Ok(xprv
			.child_number
			.into())
	}

	/// Check if this key is a private key.
	///
	/// # Returns
	/// True if this is a private key, false otherwise
	pub fn is_private(&self) -> bool {
		self.get_xpriv()
			.is_ok()
	}

	/// Get the private key (xprv) if available.
	///
	/// # Returns
	/// The private key or an error
	pub fn get_xpriv(&self) -> WalletResult<Xpriv> {
		Ok(Xpriv::from_str(
			self.xprv
				.expose_secret(),
		)?)
	}

	/// Get the public key (xpub).
	///
	/// # Returns
	/// The public key or an error
	pub fn get_xpub(&self) -> WalletResult<Xpub> {
		let secp = Secp256k1::new();
		let xprv = self.get_xpriv()?;

		Ok(execute_in_constant_time(
			|| Xpub::from_priv(&secp, &xprv),
			1000 * 100, /* 100ms */
		))
	}

	/// Validate a derivation path.6
	///
	/// # Arguments
	/// * `path` - The derivation path to validate
	///
	/// # Returns
	/// Ok if the path is valid, Err otherwise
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

/// Implementation of TryFrom for converting an ExtendedKey to a String
impl TryFrom<ExtendedKey> for String {
	type Error = WalletError;

	/// Try to convert an ExtendedKey to a String
	///
	/// # Arguments
	/// * `key` - The ExtendedKey to convert
	///
	/// # Returns
	/// The string representation or an error
	fn try_from(key: ExtendedKey) -> Result<Self, Self::Error> {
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
