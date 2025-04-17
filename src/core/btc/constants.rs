use bitcoin::Network;

use crate::core::constants::TEST_NET_MODE;

/// The network to use for Bitcoin operations
pub const NETWORK: Network = if TEST_NET_MODE {
	Network::Testnet
} else {
	Network::Bitcoin
};
