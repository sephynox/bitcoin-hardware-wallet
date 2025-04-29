use bitcoin::address::{NetworkUnchecked, ParseError};
use bitcoin::Address;

use crate::core::btc::constants;
use crate::core::{WalletError, WalletResult};

/// Validates a Bitcoin address for current network
///
/// # Arguments
/// * `address` - The Bitcoin address to validate
///
/// # Returns
/// * Ok(()) - If the address is valid for the current network
/// * Err(WalletResult) - If the address is invalid or not
pub fn validate_bitcoin_address<T: AsRef<str> + ?Sized>(address: &T) -> WalletResult<()> {
	let address_ref = address.as_ref();
	let check_address: Address<NetworkUnchecked> = address_ref
		.parse()
		.map_err(|e: ParseError| WalletError::InvalidAddress { message: e.to_string() })?;

	if !check_address.is_valid_for_network(constants::NETWORK) {
		Err(WalletError::InvalidAddress { message: format!("Invalid network for address: {}", address_ref) })
	} else {
		Ok(())
	}
}
