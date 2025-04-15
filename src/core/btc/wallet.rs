use bdk_wallet::{
	bitcoin::{secp256k1::Secp256k1, Address, Network},
	keys::{bip39::Mnemonic, DerivableKey, ExtendedKey},
	KeychainKind, Wallet as BdkWallet,
};
use hex;
use sha2::{Digest, Sha256};

use super::constants::NETWORK;
use crate::core::{Wallet, WalletError, WalletResult};

/// Bitcoin wallet implementation using BDK (Bitcoin Development Kit)
///
/// This struct provides a high-level interface for Bitcoin wallet operations,
/// including address generation, balance checking, and secure storage.
/// It uses BIP84 derivation paths for SegWit addresses (P2WPKH).
#[derive(Debug)]
pub struct BitcoinWallet {
	/// The underlying BDK wallet instance
	wallet: BdkWallet,
	/// The Bitcoin network (Mainnet, Testnet, etc.)
	network: Network,
	/// The wallet's mnemonic phrase (BIP39)
	mnemonic: String,
	/// Descriptor for external addresses (receiving addresses)
	external_descriptor: Option<String>,
	/// Descriptor for internal addresses (change addresses)
	internal_descriptor: Option<String>,
}

impl BitcoinWallet {
	/// Generates a new Bitcoin receiving address from the wallet.
	///
	/// This method derives a new unused address from the external keychain
	/// (for receiving funds). Each call will return a different address
	/// following the BIP84 derivation path.
	///
	/// # Returns
	/// * `Result<Address, String>` - The new Bitcoin address or an error
	///   message
	pub fn get_new_address(&mut self) -> Result<Address, String> {
		let address_info = self
			.wallet
			.reveal_next_address(KeychainKind::External);
		Ok(address_info.address)
	}

	/// Gets the Bitcoin network this wallet is configured for
	///
	/// # Returns
	/// * `Network` - The Bitcoin network (e.g., Mainnet, Testnet, Regtest)
	pub fn get_network(&self) -> Network {
		self.network
	}

	/// Performs simple XOR encryption/decryption with a key derived from
	/// the passphrase.
	///
	/// This method uses SHA-256 to derive a key from the passphrase, then
	/// XORs each byte of the input data with the corresponding byte of the
	/// key (cycling through the key). The same function can be used for both
	/// encryption and decryption due to XOR properties.
	///
	/// # Parameters
	/// * `data` - The data to encrypt or decrypt
	/// * `passphrase` - The passphrase to derive the encryption key from
	///
	/// # Returns
	/// * `Vec<u8>` - The encrypted or decrypted data
	fn xor_with_key(data: &[u8], passphrase: &str) -> Vec<u8> {
		// Derive a key from the passphrase using SHA-256
		let mut hasher = Sha256::new();
		hasher.update(passphrase.as_bytes());
		let key = hasher.finalize();

		// XOR each byte of data with the corresponding byte of the key (cycling through
		// the key)
		data.iter()
			.enumerate()
			.map(|(i, &byte)| byte ^ key[i % key.len()])
			.collect()
	}

	/// Creates output descriptors for the wallet from a mnemonic.
	///
	/// This method generates the external (receiving) and internal (change)
	/// descriptors using BIP84 derivation paths for SegWit addresses (P2WPKH).
	///
	/// # Parameters
	/// * `mnemonic` - The BIP39 mnemonic to derive keys from
	/// * `network` - The Bitcoin network to use (Mainnet, Testnet, etc.)
	///
	/// # Returns
	/// * `Result<(String, String), String>` - A tuple of (external_descriptor,
	///   internal_descriptor) or an error
	fn create_descriptors(mnemonic: &Mnemonic, network: Network) -> Result<(String, String), String> {
		// Generate the extended key from the mnemonic
		log::debug!("Generating extended key from mnemonic");
		let xkey: ExtendedKey = match mnemonic
			.clone()
			.into_extended_key()
		{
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
		let external_descriptor = format!("wpkh([{}/84h/1h/0h]{}/*)", fingerprint, xprv);

		// Internal descriptor uses path m/84'/1'/0'/1/* (for change addresses)
		let internal_descriptor = format!("wpkh([{}/84h/1h/0h]{}/1/*)", fingerprint, xprv);

		Ok((external_descriptor, internal_descriptor))
	}

	/// Helper method to extract a substring from a descriptor based on
	/// delimiters
	///
	/// # Parameters
	/// * `descriptor` - The descriptor string to extract from
	/// * `start_delimiter` - The character that marks the start of the
	///   substring (exclusive)
	/// * `end_delimiter` - The string that marks the end of the substring
	///   (exclusive)
	/// * `error_context` - Context for error messages (e.g., "xpub" or
	///   "fingerprint")
	///
	/// # Returns
	/// * `WalletResult<String>` - The extracted substring or an error
	fn extract_from_descriptor(
		&self,
		descriptor: &str,
		start_delimiter: char,
		end_delimiter: &str,
	) -> WalletResult<String> {
		// Find the start index (after the delimiter)
		let start_idx = descriptor
			.find(start_delimiter)
			.ok_or_else(|| {
				WalletError::DescriptorError {
					message: format!("Failed to find {} delimiter in descriptor", start_delimiter),
				}
			})? + 1; // Move past the delimiter

		// Find the end index
		let end_idx = descriptor
			.find(end_delimiter)
			.ok_or_else(|| {
				WalletError::DescriptorError { message: format!("Failed to find {} in descriptor", end_delimiter) }
			})?;

		// Extract and return the substring
		Ok(descriptor[start_idx..end_idx].to_string())
	}
}

/// Implementation of the generic Wallet trait for Bitcoin
impl Wallet for BitcoinWallet {
	fn encrypt(&self, passphrase: &str) -> WalletResult<String> {
		// Encrypt the mnemonic phrase using XOR with the passphrase-derived key
		let encrypted_data = Self::xor_with_key(
			self.mnemonic
				.as_bytes(),
			passphrase,
		);
		// Convert to hex for storage
		let encrypted_hex = hex::encode(&encrypted_data);

		Ok(encrypted_hex)
	}

	fn from_encrypted_seed(encrypted_seed: &str, passphrase: &str) -> WalletResult<Self> {
		// This function validates the PIN and creates a wallet if successful
		log::debug!("Validating PIN and creating wallet");

		// Decode the hex-encoded encrypted seed
		let encrypted_data = match hex::decode(encrypted_seed) {
			Ok(data) => data,
			Err(_) => {
				return Err(WalletError::DecryptionError { message: "Failed to decode encrypted seed".to_string() })
			}
		};

		// Decrypt the seed using XOR with the passphrase-derived key
		let decrypted_data = Self::xor_with_key(&encrypted_data, passphrase);

		// Convert the decrypted data to a string (mnemonic)
		let mnemonic_phrase = match String::from_utf8(decrypted_data) {
			Ok(phrase) => phrase,
			Err(_) => {
				return Err(WalletError::DecryptionError { message: "Decrypted data is not valid UTF-8".to_string() })
			}
		};

		// Validate the mnemonic without creating a wallet
		if Mnemonic::parse(&mnemonic_phrase).is_err() {
			return Err(WalletError::DecryptionError {
				message: "Invalid mnemonic phrase - incorrect PIN".to_string(),
			});
		}

		// Now create a real wallet from the mnemonic
		let network = NETWORK;

		// Parse the mnemonic
		let mnemonic = match Mnemonic::parse(&mnemonic_phrase) {
			Ok(m) => m,
			Err(e) => {
				return Err(WalletError::DecryptionError { message: format!("Failed to parse mnemonic: {}", e) });
			}
		};

		// Create descriptors
		let (external_descriptor, internal_descriptor) = match Self::create_descriptors(&mnemonic, network) {
			Ok(descriptors) => descriptors,
			Err(e) => return Err(WalletError::DescriptorError { message: e }),
		};

		// Create the wallet
		let wallet = match BdkWallet::create(external_descriptor.clone(), internal_descriptor.clone())
			.network(network)
			.create_wallet_no_persist()
		{
			Ok(w) => w,
			Err(e) => {
				return Err(WalletError::CreationError { message: format!("Failed to create wallet: {}", e) });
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

	fn get_xpub(&self) -> WalletResult<String> {
		// Get the descriptor
		let descriptor = self
			.external_descriptor
			.as_ref()
			.ok_or_else(|| WalletError::DescriptorError { message: "No external descriptor available".to_string() })?;

		// Extract the xpub (between ']' and '/0/*')
		self.extract_from_descriptor(descriptor, ']', "/0/*")
	}

	fn get_fingerprint(&self) -> WalletResult<String> {
		// Get the descriptor
		let descriptor = self
			.external_descriptor
			.as_ref()
			.ok_or_else(|| WalletError::DescriptorError { message: "No external descriptor available".to_string() })?;

		// Extract the fingerprint (between '[' and '/')
		self.extract_from_descriptor(descriptor, '[', "/")
	}

	fn get_external_descriptor(&self) -> Option<String> {
		// Return the stored external descriptor
		self.external_descriptor
			.clone()
	}

	fn get_internal_descriptor(&self) -> Option<String> {
		// Return the stored internal descriptor
		self.internal_descriptor
			.clone()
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
		let (external_descriptor, internal_descriptor) = match Self::create_descriptors(&mnemonic, network) {
			Ok(descriptors) => descriptors,
			Err(e) => {
				log::error!("Failed to create descriptors: {}", e);
				panic!("Failed to create descriptors: {}", e);
			}
		};

		log::debug!("External descriptor: {}", external_descriptor);
		log::debug!("Internal descriptor: {}", internal_descriptor);

		// Create the wallet
		let wallet = match BdkWallet::create(external_descriptor.clone(), internal_descriptor.clone())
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
