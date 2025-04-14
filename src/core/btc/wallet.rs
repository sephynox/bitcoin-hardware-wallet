use bdk_wallet::{
	bitcoin::{secp256k1::Secp256k1, Address, Network},
	keys::{bip39::Mnemonic, DerivableKey, ExtendedKey},
	KeychainKind, Wallet as BdkWallet,
};
use hex;
use sha2::{Digest, Sha256};

use super::constants::NETWORK;
use crate::core::{Wallet, WalletError, WalletResult};

#[derive(Debug)]
pub struct BitcoinWallet {
	wallet: BdkWallet,
	network: Network,
	mnemonic: String,
	external_descriptor: Option<String>,
	internal_descriptor: Option<String>,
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

	/// Create descriptors for wallet
	fn create_descriptors(
		mnemonic: &Mnemonic,
		network: Network,
	) -> Result<(String, String), String> {
		// Generate the extended key from the mnemonic
		log::debug!("Generating extended key from mnemonic");
		let xkey: ExtendedKey = match mnemonic.clone().into_extended_key() {
			Ok(xk) => xk,
			Err(e) => {
				return Err(format!("Failed to generate extended key: {}", e));
			}
		};

		// Convert to xprv
		let xprv = match xkey.into_xprv(network) {
			Some(xp) => xp,
			None => {
				return Err("Failed to convert to xprv".to_string());
			}
		};

		// Create a secp context
		let secp = Secp256k1::new();

		// Create descriptors using BIP84 derivation paths
		log::debug!("Creating descriptors using BIP84 derivation paths");
		let fingerprint = xprv.fingerprint(&secp);

		// External descriptor uses path m/84'/1'/0'/0/* (for receiving addresses)
		let external_descriptor =
			format!("wpkh([{}/84h/1h/0h]{}/*)", fingerprint, xprv);

		// Internal descriptor uses path m/84'/1'/0'/1/* (for change addresses)
		let internal_descriptor =
			format!("wpkh([{}/84h/1h/0h]{}/1/*)", fingerprint, xprv);

		Ok((external_descriptor, internal_descriptor))
	}
}

impl Wallet for BitcoinWallet {
	fn encrypt(&self, passphrase: &str) -> WalletResult<String> {
		// Encrypt the mnemonic phrase using XOR with the passphrase-derived key
		let encrypted_data =
			Self::xor_with_key(self.mnemonic.as_bytes(), passphrase);
		// Convert to hex for storage
		let encrypted_hex = hex::encode(&encrypted_data);

		Ok(encrypted_hex)
	}

	/// Create a wallet from an encrypted seed and passphrase
	fn from_encrypted_seed(
		encrypted_seed: &str,
		passphrase: &str,
	) -> WalletResult<Self> {
		// This function validates the PIN and creates a wallet if successful
		log::debug!("Validating PIN and creating wallet");

		// Decode the hex-encoded encrypted seed
		let encrypted_data = match hex::decode(encrypted_seed) {
			Ok(data) => data,
			Err(_) => {
				return Err(WalletError::DecryptionError(
					"Failed to decode encrypted seed".to_string(),
				))
			}
		};

		// Decrypt the seed using XOR with the passphrase-derived key
		let decrypted_data = Self::xor_with_key(&encrypted_data, passphrase);

		// Convert the decrypted data to a string (mnemonic)
		let mnemonic_phrase = match String::from_utf8(decrypted_data) {
			Ok(phrase) => phrase,
			Err(_) => {
				return Err(WalletError::DecryptionError(
					"Decrypted data is not valid UTF-8".to_string(),
				))
			}
		};

		// Validate the mnemonic without creating a wallet
		if Mnemonic::parse(&mnemonic_phrase).is_err() {
			return Err(WalletError::DecryptionError(
				"Invalid mnemonic phrase - incorrect PIN".to_string(),
			));
		}

		// Now create a real wallet from the mnemonic
		let network = NETWORK;

		// Parse the mnemonic
		let mnemonic = match Mnemonic::parse(&mnemonic_phrase) {
			Ok(m) => m,
			Err(e) => {
				return Err(WalletError::DecryptionError(format!(
					"Failed to parse mnemonic: {}",
					e
				)));
			}
		};

		// Create descriptors
		let (external_descriptor, internal_descriptor) =
			match Self::create_descriptors(&mnemonic, network) {
				Ok(descriptors) => descriptors,
				Err(e) => return Err(WalletError::DescriptorError(e)),
			};

		// Create the wallet
		let wallet = match BdkWallet::create(
			external_descriptor.clone(),
			internal_descriptor.clone(),
		)
		.network(network)
		.create_wallet_no_persist()
		{
			Ok(w) => w,
			Err(e) => {
				return Err(WalletError::CreationError(format!(
					"Failed to create wallet: {}",
					e
				)));
			}
		};

		Ok(Self {
			wallet,
			network,
			mnemonic: mnemonic_phrase,
			external_descriptor: Some(external_descriptor),
			internal_descriptor: Some(internal_descriptor),
		})
	}

	fn get_external_descriptor(&self) -> Option<String> {
		// Return the stored external descriptor
		self.external_descriptor.clone()
	}

	fn get_internal_descriptor(&self) -> Option<String> {
		// Return the stored internal descriptor
		self.internal_descriptor.clone()
	}
}

impl From<&str> for BitcoinWallet {
	fn from(mnemonic_phrase: &str) -> Self {
		// Use testnet for development
		let network = NETWORK;

		// Parse the mnemonic
		let mnemonic = match Mnemonic::parse(mnemonic_phrase) {
			Ok(m) => m,
			Err(e) => {
				log::error!("Failed to parse mnemonic: {}", e);
				panic!("Failed to parse mnemonic: {}", e);
			}
		};

		// Create descriptors
		let (external_descriptor, internal_descriptor) =
			match Self::create_descriptors(&mnemonic, network) {
				Ok(descriptors) => descriptors,
				Err(e) => {
					log::error!("Failed to create descriptors: {}", e);
					panic!("Failed to create descriptors: {}", e);
				}
			};

		log::debug!("External descriptor: {}", external_descriptor);
		log::debug!("Internal descriptor: {}", internal_descriptor);

		// Create the wallet
		let wallet = match BdkWallet::create(
			external_descriptor.clone(),
			internal_descriptor.clone(),
		)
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
			external_descriptor: Some(external_descriptor),
			internal_descriptor: Some(internal_descriptor),
		}
	}
}

unsafe impl Send for BitcoinWallet {}
unsafe impl Sync for BitcoinWallet {}
