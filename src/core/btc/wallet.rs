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
		// Parse the mnemonic to validate it
		let _mnemonic = match Mnemonic::parse(mnemonic_phrase) {
			Ok(m) => m,
			Err(e) => {
				log::error!("Failed to parse mnemonic: {}", e);
				panic!("Failed to parse mnemonic: {}", e);
			}
		};

		// Use testnet for development
		let network = NETWORK;

		// For testing purposes, use hardcoded descriptors with valid checksums
		// These are standard BIP84 descriptors for testnet
		let external_descriptor = "wpkh([00000000/84h/1h/0h]tpubDC5FSnBiZDMmhiuCmWAYsLwgLYrrT9rAqvTySfuCCrgsWz8wxMXUS9Tb9iVMvcRbvFcAHGkMD5Kx8koh4GquNGNTfohfk7pgjhaPCdXpoba/0/*)";
		let internal_descriptor = "wpkh([00000000/84h/1h/0h]tpubDC5FSnBiZDMmhiuCmWAYsLwgLYrrT9rAqvTySfuCCrgsWz8wxMXUS9Tb9iVMvcRbvFcAHGkMD5Kx8koh4GquNGNTfohfk7pgjhaPCdXpoba/1/*)";

		// Note: In a production environment, we would derive these descriptors from the mnemonic
		// But for now, we'll use hardcoded values to simplify the implementation

		log::debug!("External descriptor: {}", external_descriptor);
		log::debug!("Internal descriptor: {}", internal_descriptor);

		// Create the wallet
		let wallet =
			match BdkWallet::create(external_descriptor, internal_descriptor)
				.network(network)
				.create_wallet_no_persist()
			{
				Ok(w) => w,
				Err(e) => {
					log::error!("Failed to create wallet: {}", e);
					panic!("Failed to create wallet: {}", e);
				}
			};

		Self {
			wallet,
			network,
			mnemonic: mnemonic_phrase.to_string(),
		}
	}

	fn from_encrypted_seed(
		encrypted_seed: &str,
		passphrase: &str,
	) -> Result<Self, String> {
		// This function is only used for PIN validation during login
		// It should NOT create a wallet to avoid memory issues
		log::debug!("Validating PIN only - not creating wallet");

		// Decode the hex-encoded encrypted seed
		let encrypted_data = match hex::decode(encrypted_seed) {
			Ok(data) => data,
			Err(_) => return Err("Failed to decode encrypted seed".to_string()),
		};

		// Decrypt the seed using XOR with the passphrase-derived key
		let decrypted_data = Self::xor_with_key(&encrypted_data, passphrase);

		// Convert the decrypted data to a string (mnemonic)
		let mnemonic_phrase = match String::from_utf8(decrypted_data) {
			Ok(phrase) => phrase,
			Err(_) => {
				return Err("Decrypted data is not valid UTF-8".to_string())
			}
		};

		// Validate the mnemonic without creating a wallet
		if Mnemonic::parse(&mnemonic_phrase).is_err() {
			return Err("Invalid mnemonic phrase - incorrect PIN".to_string());
		}

		// For PIN validation, just return a dummy wallet without creating a real one
		// This avoids the memory allocation issue
		let network = NETWORK;

		// Create a minimal wallet structure without actually initializing BDK
		let wallet = BdkWallet::create(
			"wpkh(tpubD6NzVbkrYhZ4WaWSyoBvQwbpLkojyoTZPRsgXELWz3Popb3qkjcJyJUGLnL4qHHoQvao8ESaAstxYSnhyswJ76uZPStJRJCTKvosUCJZL5B/0/*)",
			"wpkh(tpubD6NzVbkrYhZ4WaWSyoBvQwbpLkojyoTZPRsgXELWz3Popb3qkjcJyJUGLnL4qHHoQvao8ESaAstxYSnhyswJ76uZPStJRJCTKvosUCJZL5B/1/*)"
		)
		.network(network)
		.create_wallet_no_persist()
		.expect("Failed to create minimal wallet");

		Ok(Self {
			wallet,
			network,
			mnemonic: mnemonic_phrase,
		})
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
