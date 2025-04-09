use bdk_wallet::{
	bitcoin::{Address, Network},
	keys::bip39::Mnemonic,
	KeychainKind, Wallet as BdkWallet,
};

use hex;

pub struct BitcoinWallet {
	wallet: BdkWallet,
	network: Network,
}

impl BitcoinWallet {
	/// Get a new receiving address
	pub fn get_new_address(&mut self) -> Result<Address, String> {
		let address_info =
			self.wallet.reveal_next_address(KeychainKind::External);
		Ok(address_info.address)
	}

	/// Get the current balance
	pub fn get_balance(&self) -> u64 {
		self.wallet.balance().confirmed.to_sat()
	}

	/// Get the wallet's network
	pub fn get_network(&self) -> Network {
		self.network
	}
}

impl super::super::Wallet for BitcoinWallet {
	fn from_mnemonic(mnemonic_phrase: &str) -> Self {
		// Parse the mnemonic
		let mnemonic =
			Mnemonic::parse(mnemonic_phrase).expect("Failed to parse mnemonic");

		// Generate the seed from the mnemonic (empty passphrase)
		let seed = mnemonic.to_seed("");

		// Use testnet for development
		let network = Network::Testnet;

		// We don't need a secp256k1 context for this approach

		// Create descriptors for external and internal chains
		// For BIP84 (native segwit), we use the derivation path m/84'/1'/0'/0/* for external
		// and m/84'/1'/0'/1/* for internal (change) addresses
		let external_descriptor = format!(
			"wpkh([{}/84h/1h/0h]xpub/0/*)#checksum",
			hex::encode(&seed[..32])
		);
		let internal_descriptor = format!(
			"wpkh([{}/84h/1h/0h]xpub/1/*)#checksum",
			hex::encode(&seed[..32])
		);

		// Create the wallet
		let wallet =
			BdkWallet::create(external_descriptor, internal_descriptor)
				.network(network)
				.create_wallet_no_persist()
				.expect("Failed to create wallet");

		Self { wallet, network }
	}

	fn encrypt(&self, passphrase: &str) {
		// Implementation for encrypting the wallet
	}
}
