pub mod bip;
pub mod constants;
pub mod utils;
pub mod wallet;

/// Enumeration of keychain kinds for address derivation.
///
/// This enumeration is used to specify whether an address is derived from the
/// external or internal keychain.
pub enum KeychainKind {
	/// External keychain (used for receiving addresses)
	External,
	/// Internal keychain (used for change addresses)
	Internal,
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
