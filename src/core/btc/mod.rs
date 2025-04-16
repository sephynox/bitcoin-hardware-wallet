pub mod bip;
pub mod constants;
pub mod utils;
pub mod wallet;

use bip::bip44::LegacyDerivationPathScheme;
use bip::bip84::SegWitDerivationPathScheme;
use bip::bip86::TaprootDerivationPathScheme;

/// Enumeration of keychain kinds for address derivation.
///
/// This enumeration is used to specify whether an address is derived from the
/// external or internal keychain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeychainKind {
	/// External keychain (used for receiving addresses)
	External,
	/// Internal keychain (used for change addresses)
	Internal,
}

/// Enumeration of different Bitcoin derivation paths.
///
/// This enumeration represents different Bitcoin derivation paths, each
/// corresponding to a specific BIP (Bitcoin Improvement Proposal) for address
/// generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DerivationPath {
	/// Legacy derivation path (BIP44)
	Legacy(LegacyDerivationPathScheme),
	/// SegWit v0 derivation path (BIP84)
	SegWit(SegWitDerivationPathScheme),
	/// Taproot derivation path (BIP86)
	Taproot(TaprootDerivationPathScheme),
}

impl DerivationPath {
	pub fn purpose(&self) -> u32 {
		match self {
			DerivationPath::Legacy(_) => LegacyDerivationPathScheme::purpose(),
			DerivationPath::SegWit(_) => SegWitDerivationPathScheme::purpose(),
			DerivationPath::Taproot(_) => TaprootDerivationPathScheme::purpose(),
		}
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
	/// * `account` - The account index
	/// * `xprv` - The extended private key
	///
	/// # Returns
	/// * A tuple of (external_descriptor, internal_descriptor)
	fn descriptor_format<F, C, A, X>(fingerprint: F, coin_type: C, account: A, xprv: X) -> (String, String)
	where
		F: AsRef<str>,
		C: Into<u32>,
		A: Into<u32>,
		X: AsRef<str>;
}
