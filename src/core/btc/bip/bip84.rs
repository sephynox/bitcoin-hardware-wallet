use super::DerivationPathScheme;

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
pub struct SegWitDerivationPathScheme;

impl DerivationPathScheme for SegWitDerivationPathScheme {
	fn purpose() -> u32 {
		84
	}

	fn descriptor_prefix() -> &'static str {
		"wpkh"
	}

	fn descriptor_format(fingerprint: &str, coin_type: u32, account: u32, xprv: &str) -> (String, String) {
		(
			format!("wpkh([{}/84h/{}h/{}h]{}/*)", fingerprint, coin_type, account, xprv),
			format!("wpkh([{}/84h/{}h/{}h]{}/1/*)", fingerprint, coin_type, account, xprv),
		)
	}
}
