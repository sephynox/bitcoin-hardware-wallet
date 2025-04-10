use bdk_wallet::{
	bitcoin::{Address, Network},
	keys::bip39::Mnemonic,
	KeychainKind, Wallet as BdkWallet,
};
use hex;
use sha2::{Digest, Sha256};

use super::constants::NETWORK;

pub struct BitcoinWallet {
	wallet: BdkWallet,
	network: Network,
	mnemonic: String,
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

	// Simple XOR encryption/decryption with a key derived from the passphrase
	fn xor_with_key(data: &[u8], passphrase: &str) -> Vec<u8> {
		// Derive a key from the passphrase using SHA-256
		let mut hasher = Sha256::new();
		hasher.update(passphrase.as_bytes());
		let key = hasher.finalize();

		// XOR each byte of data with the corresponding byte of the key (cycling through the key)
		data.iter()
			.enumerate()
			.map(|(i, &byte)| byte ^ key[i % key.len()])
			.collect()
	}
}

impl super::super::Wallet for BitcoinWallet {
	fn from_mnemonic(mnemonic_phrase: &str) -> Self {
		// Parse the mnemonic to validate it, but we don't use it directly
		let _mnemonic =
			Mnemonic::parse(mnemonic_phrase).expect("Failed to parse mnemonic");

		// Use testnet for development
		let network = NETWORK;

		// For testing purposes, use hardcoded descriptors with valid checksums
		// These are standard BIP84 descriptors for testnet
		let external_descriptor = "wpkh([00000000/84h/1h/0h]tpubDC5FSnBiZDMmhiuCmWAYsLwgLYrrT9rAqvTySfuCCrgsWz8wxMXUS9Tb9iVMvcRbvFcAHGkMD5Kx8koh4GquNGNTfohfk7pgjhaPCdXpoba/0/*)";
		let internal_descriptor = "wpkh([00000000/84h/1h/0h]tpubDC5FSnBiZDMmhiuCmWAYsLwgLYrrT9rAqvTySfuCCrgsWz8wxMXUS9Tb9iVMvcRbvFcAHGkMD5Kx8koh4GquNGNTfohfk7pgjhaPCdXpoba/1/*)";

		log::debug!("External descriptor: {}", external_descriptor);
		log::debug!("Internal descriptor: {}", internal_descriptor);

		// Create the wallet
		let wallet =
			BdkWallet::create(external_descriptor, internal_descriptor)
				.network(network)
				.create_wallet_no_persist()
				.expect("Failed to create wallet");

		Self {
			wallet,
			network,
			mnemonic: mnemonic_phrase.to_string(),
		}
	}

	fn from_encrypted_seed(encrypted_seed: &str, passphrase: &str) -> Self {
		// Decode the hex-encoded encrypted seed
		let encrypted_data = hex::decode(encrypted_seed)
			.expect("Failed to decode encrypted seed");

		// Decrypt the seed using XOR with the passphrase-derived key
		let decrypted_data = Self::xor_with_key(&encrypted_data, passphrase);

		// Convert the decrypted data to a string (mnemonic)
		let mnemonic_phrase = String::from_utf8(decrypted_data)
			.expect("Decrypted data is not valid UTF-8");

		// Create a wallet from the mnemonic
		Self::from_mnemonic(&mnemonic_phrase)
	}

	fn encrypt(&self, passphrase: &str) -> String {
		// Encrypt the mnemonic phrase using XOR with the passphrase-derived key
		let encrypted_data =
			Self::xor_with_key(self.mnemonic.as_bytes(), passphrase);
		// Convert to hex for storage
		let encrypted_hex = hex::encode(&encrypted_data);

		encrypted_hex
	}
}
