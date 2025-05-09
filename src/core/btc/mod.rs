pub mod bip;
pub mod constants;
pub mod transaction;
pub mod utils;
pub mod wallet;

use bip::bip44::LegacyDerivationPathScheme;
use bip::bip84::SegWitDerivationPathScheme;
use bip::bip86::TaprootDerivationPathScheme;
use strum::{Display, EnumIter, EnumString, FromRepr};

use crate::core::errors::WalletError;

/// Enumeration of keychain kinds for address derivation.
///
/// This enumeration is used to specify whether an address is derived from the
/// external or internal keychain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, EnumString, EnumIter, FromRepr)]
#[repr(u32)]
pub enum KeychainKind {
	/// External keychain (used for receiving addresses)
	External = 0,
	/// Internal keychain (used for change addresses)
	Internal = 1,
}

impl From<KeychainKind> for u32 {
	fn from(kind: KeychainKind) -> Self {
		kind as u32
	}
}

impl TryFrom<u32> for KeychainKind {
	type Error = WalletError;

	fn try_from(value: u32) -> Result<Self, Self::Error> {
		Self::from_repr(value).ok_or(WalletError::InvalidParameter { message: "Invalid keychain kind".to_string() })
	}
}

/// Enumeration of different Bitcoin derivation paths.
///
/// This enumeration represents different Bitcoin derivation paths, each
/// corresponding to a specific BIP (Bitcoin Improvement Proposal) for address
/// generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumIter, FromRepr)]
pub enum DerivationPath {
	/// Legacy derivation path (BIP44)
	#[strum(serialize = "Legacy")]
	Legacy(LegacyDerivationPathScheme),
	/// SegWit v0 derivation path (BIP84)
	#[strum(serialize = "SegWit")]
	SegWit(SegWitDerivationPathScheme),
	/// Taproot derivation path (BIP86)
	#[strum(serialize = "Taproot")]
	Taproot(TaprootDerivationPathScheme),
}

impl DerivationPath {
	/// Get the purpose value for this derivation path.
	///
	/// The purpose is the first level in the BIP32 path structure:
	/// m/purpose'/coin_type'/account'/change/address_index
	///
	/// # Returns
	/// The purpose value (e.g., 44 for BIP44, 84 for BIP84, 86 for BIP86)
	pub fn get_purpose(&self) -> u32 {
		match self {
			DerivationPath::Legacy(_) => LegacyDerivationPathScheme::purpose(),
			DerivationPath::SegWit(_) => SegWitDerivationPathScheme::purpose(),
			DerivationPath::Taproot(_) => TaprootDerivationPathScheme::purpose(),
		}
	}

	/// Get the descriptor prefix for this derivation path.
	///
	/// The descriptor prefix identifies the script type used for the addresses.
	///
	/// # Returns
	/// The descriptor prefix (e.g., "pkh" for P2PKH, "wpkh" for P2WPKH, "tr"
	/// for P2TR)
	pub fn get_descriptor_prefix(&self) -> &'static str {
		match self {
			DerivationPath::Legacy(_) => LegacyDerivationPathScheme::descriptor_prefix(),
			DerivationPath::SegWit(_) => SegWitDerivationPathScheme::descriptor_prefix(),
			DerivationPath::Taproot(_) => TaprootDerivationPathScheme::descriptor_prefix(),
		}
	}
}

impl Default for DerivationPath {
	fn default() -> Self {
		Self::Legacy(LegacyDerivationPathScheme)
	}
}

impl TryFrom<&str> for DerivationPath {
	type Error = crate::core::errors::WalletError;

	/// Try to create a DerivationPath from a descriptor string
	///
	/// # Arguments
	/// * `descriptor` - A descriptor string like
	///   "wpkh([1a2b3c4d/44h/0h/0h]xpub6.../{0,1}/*)"
	///
	/// # Returns
	/// The DerivationPath or an error
	fn try_from(descriptor: &str) -> Result<Self, Self::Error> {
		// Check for different descriptor prefixes to determine the type
		if descriptor.starts_with("wpkh(") {
			// Check if it's a SegWit (BIP84) descriptor
			// Look for the path pattern in the descriptor
			if descriptor.contains("/84h/") || descriptor.contains("/84'/") {
				return Ok(DerivationPath::SegWit(SegWitDerivationPathScheme));
			}
		} else if descriptor.starts_with("tr(") || descriptor.contains("/86h/") || descriptor.contains("/86'/") {
			// It's a Taproot (BIP86) descriptor
			return Ok(DerivationPath::Taproot(TaprootDerivationPathScheme));
		} else if descriptor.starts_with("pkh(") || descriptor.contains("/44h/") || descriptor.contains("/44'/") {
			// It's a Legacy (BIP44) descriptor
			return Ok(DerivationPath::Legacy(LegacyDerivationPathScheme));
		}

		// If we can't determine the type from the descriptor, try to infer from the
		// address type
		if descriptor.starts_with("wpkh(") {
			// Default to SegWit if it's a wpkh descriptor but we couldn't determine the
			// exact path
			return Ok(DerivationPath::SegWit(SegWitDerivationPathScheme));
		} else if descriptor.starts_with("tr(") {
			// Default to Taproot if it's a tr descriptor
			return Ok(DerivationPath::Taproot(TaprootDerivationPathScheme));
		} else if descriptor.starts_with("pkh(") {
			// Default to Legacy if it's a pkh descriptor
			return Ok(DerivationPath::Legacy(LegacyDerivationPathScheme));
		}

		// If we still can't determine the type, return an error
		Err(crate::core::errors::WalletError::DescriptorError {
			message: format!("Could not determine derivation path from descriptor: {}", descriptor),
		})
	}
}

/// Trait for script context types used in Bitcoin address generation.
///
/// This trait is a marker trait that represents different types of Bitcoin
/// script contexts (Legacy, SegWit, Taproot) and is used for type-level
/// programming to ensure type safety when working with different address types.
///
/// Unlike the bdk_wallet version, this trait is Send and Sync, allowing it to
/// be used safely across thread boundaries.
pub trait ScriptContext: Send + Sync {}

/// Trait for BIP44-like derivation paths.
///
/// This trait defines the common interface for different Bitcoin Improvement
/// Proposals that follow the hierarchical deterministic wallet structure with
/// different derivation paths.
pub trait DerivationPathScheme: Send + Sync + Sized {
	/// Get the purpose value for this derivation path scheme.
	///
	/// The purpose is the first level in the BIP32 path structure:
	/// m/purpose'/coin_type'/account'/change/address_index
	///
	/// # Returns
	/// The purpose value (e.g., 44 for BIP44, 84 for BIP84, 86 for BIP86)
	fn purpose() -> u32;

	/// Get the descriptor prefix for this derivation path scheme.
	///
	/// The descriptor prefix identifies the script type used for the addresses.
	///
	/// # Returns
	/// The descriptor prefix (e.g., "pkh" for P2PKH, "wpkh" for P2WPKH, "tr"
	/// for P2TR)
	fn descriptor_prefix() -> &'static str;

	/// Get the descriptor format for this derivation path scheme.
	///
	/// This method generates the external (receiving) and internal (change)
	/// descriptors for the wallet based on the derivation path scheme.
	///
	/// # Arguments
	/// * `fingerprint` - The master key fingerprint
	/// * `coin_type` - The coin type (0 for Bitcoin, 1 for Bitcoin Testnet)
	/// * `internal_index` - The internal (change) index
	/// * `external_index` - The external (receiving) index
	/// * `xprv` - The extended private key
	///
	/// # Returns
	/// * A tuple of (external_descriptor, internal_descriptor)
	fn descriptor_format<S, U>(
		fingerprint: S,
		coin_type: U,
		internal_index: U,
		external_index: U,
		xprv: S,
	) -> (String, String)
	where
		S: AsRef<str>,
		U: Into<u32>,
	{
		let fingerprint = fingerprint.as_ref();
		let xprv = xprv.as_ref();
		let coin_type: u32 = coin_type.into();
		let internal_index: u32 = internal_index.into();
		let external_index: u32 = external_index.into();
		let purpose = Self::purpose();
		let prefix = Self::descriptor_prefix();

		(
			format!(
				"{}([{}/{}h/{}h/{}h]{}/*)",
				prefix, fingerprint, purpose, coin_type, external_index, xprv
			),
			format!(
				"{}([{}/{}h/{}h/{}h]{}/1/*)",
				prefix, fingerprint, purpose, coin_type, internal_index, xprv
			),
		)
	}
}
