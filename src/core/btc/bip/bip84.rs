use crate::core::btc::{DerivationPathScheme, ScriptContext};

/// BIP84 derivation path scheme (SegWit v0 addresses - P2WPKH).
///
/// BIP84 defines a logical hierarchy for deterministic wallets using SegWit
/// version 0 native addresses (P2WPKH). It builds on the hierarchy described in
/// BIP44 but uses a different purpose value.
///
/// The path structure is: m/84'/coin_type'/account'/change/address_index
///
/// For Bitcoin:
/// - 84': Purpose (BIP84)
/// - 0': Coin type (Bitcoin)
/// - account': Account index
/// - 0: External chain (receiving addresses)
/// - 1: Internal chain (change addresses)
/// - address_index: Address index
///
/// SegWit v0 addresses start with "bc1q" on mainnet and provide lower
/// transaction fees and better security compared to legacy addresses.
///
/// See: https://github.com/bitcoin/bips/blob/master/bip-0084.mediawiki
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegWitDerivationPathScheme;

impl DerivationPathScheme for SegWitDerivationPathScheme {
	fn purpose() -> u32 {
		84
	}

	fn descriptor_prefix() -> &'static str {
		"wpkh"
	}

	fn descriptor_format<F, C, A, X>(fingerprint: F, coin_type: C, account: A, xprv: X) -> (String, String)
	where
		F: AsRef<str>,
		C: Into<u32>,
		A: Into<u32>,
		X: AsRef<str>,
	{
		let fingerprint = fingerprint.as_ref();
		let xprv = xprv.as_ref();
		let coin_type: u32 = coin_type.into();
		let account: u32 = account.into();

		(
			format!("wpkh([{}/84h/{}h/{}h]{}/*)", fingerprint, coin_type, account, xprv),
			format!("wpkh([{}/84h/{}h/{}h]{}/1/*)", fingerprint, coin_type, account, xprv),
		)
	}
}

/// SegWit v0 script context (P2WPKH addresses).
///
/// Used for addresses that start with 'bc1q' on mainnet.
pub struct Segwitv0;

// Implement the ScriptContext trait for SegWit v0
impl ScriptContext for Segwitv0 {}
