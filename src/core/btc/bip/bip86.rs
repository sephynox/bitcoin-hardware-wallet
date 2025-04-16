use crate::core::btc::{DerivationPathScheme, ScriptContext};

/// BIP86 derivation path scheme (Taproot addresses - P2TR).
///
/// BIP86 defines a logical hierarchy for deterministic wallets using Taproot
/// addresses (P2TR). It builds on the hierarchy described in BIP44 but uses a
/// different purpose value.
///
/// The path structure is: m/86'/coin_type'/account'/change/address_index
///
/// For Bitcoin:
/// - 86': Purpose (BIP86)
/// - 0': Coin type (Bitcoin)
/// - account': Account index
/// - 0: External chain (receiving addresses)
/// - 1: Internal chain (change addresses)
/// - address_index: Address index
///
/// Taproot addresses start with "bc1p" on mainnet and provide enhanced privacy,
/// lower fees, and better smart contract capabilities compared to previous
/// address types.
///
/// See: https://github.com/bitcoin/bips/blob/master/bip-0086.mediawiki
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaprootDerivationPathScheme;

impl DerivationPathScheme for TaprootDerivationPathScheme {
	fn purpose() -> u32 {
		86
	}

	fn descriptor_prefix() -> &'static str {
		"tr"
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
			format!("tr([{}/86h/{}h/{}h]{}/*)", fingerprint, coin_type, account, xprv),
			format!("tr([{}/86h/{}h/{}h]{}/1/*)", fingerprint, coin_type, account, xprv),
		)
	}
}

/// Taproot script context (P2TR addresses).
///
/// Used for addresses that start with 'bc1p' on mainnet.
pub struct Tap;

impl ScriptContext for Tap {}
