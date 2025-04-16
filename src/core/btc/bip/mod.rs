pub mod bip21;
pub mod bip32;
pub mod bip44;
pub mod bip84;
pub mod bip86;

// Re-export common types for convenience
pub use bip44::LegacyDerivationPathScheme;
pub use bip84::SegWitDerivationPathScheme;
pub use bip86::TaprootDerivationPathScheme;

/// Trait for BIP44-like derivation paths.
///
/// This trait defines the common interface for different Bitcoin Improvement
/// Proposals that follow the hierarchical deterministic wallet structure with
/// different derivation paths.
pub trait DerivationPathScheme {
	/// Get the purpose value for this derivation path scheme.
	///
	/// The purpose is the first level in the BIP32 path structure:
	/// m/purpose'/coin_type'/account'/change/address_index
	///
	/// # Returns
	/// * `u32` - The purpose value (e.g., 44 for BIP44, 84 for BIP84, 86 for
	///   BIP86)
	fn purpose() -> u32;

	/// Get the descriptor prefix for this derivation path scheme.
	///
	/// The descriptor prefix identifies the script type used for the addresses.
	///
	/// # Returns
	/// * `&'static str` - The descriptor prefix (e.g., "pkh" for P2PKH, "wpkh"
	///   for P2WPKH, "tr" for P2TR)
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
	/// * `(String, String)` - A tuple of (external_descriptor,
	///   internal_descriptor)
	fn descriptor_format(fingerprint: &str, coin_type: u32, account: u32, xprv: &str) -> (String, String);
}
