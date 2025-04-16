use bdk_wallet::{
	bitcoin::{secp256k1::Secp256k1, Address, Network},
	keys::{bip39::Mnemonic, DerivableKey, ExtendedKey as BDKExtendedKey, ScriptContext},
	miniscript::Legacy,
	KeychainKind, Wallet as BdkWallet,
};

use super::bip32::ExtendedKey;
use crate::core::errors::{WalletError, WalletResult};

/// BIP44 implementation for Hierarchical Deterministic wallets
///
/// BIP44 defines a standard for deriving a tree of keys from a single seed
/// using a specific path structure: m / purpose' / coin_type' / account' /
/// change / address_index
///
/// See: https://github.com/bitcoin/bips/blob/master/bip-0044.mediawiki
pub struct HDAccount<Context: ScriptContext> {
	/// The coin type (0 for Bitcoin, 1 for Bitcoin Testnet)
	coin_type: u32,
	/// The account index
	account: u32,
	/// The network (mainnet, testnet, etc.)
	network: Network,
	/// The extended key for the account
	account_key: ExtendedKey<Context>,
	/// The current external (receiving) address index
	external_index: u32,
	/// The current internal (change) address index
	internal_index: u32,
	/// The BDK wallet instance for address derivation
	wallet: Option<BdkWallet>,
	/// External descriptor for the wallet
	external_descriptor: Option<String>,
	/// Internal descriptor for the wallet
	internal_descriptor: Option<String>,
}

impl HDAccount<Legacy> {
	/// Creates output descriptors for the wallet from a mnemonic.
	///
	/// This method generates the external (receiving) and internal (change)
	/// descriptors using BIP44 derivation paths.
	///
	/// # Parameters
	/// * `mnemonic` - The BIP39 mnemonic to derive keys from
	/// * `network` - The Bitcoin network to use (Mainnet, Testnet, etc.)
	/// * `coin_type` - The coin type (0 for Bitcoin, 1 for Bitcoin Testnet)
	/// * `account` - The account index
	///
	/// # Returns
	/// * `WalletResult<(String, String)>` - A tuple of (external_descriptor,
	///   internal_descriptor) or an error
	fn create_descriptors(
		mnemonic: &Mnemonic,
		network: Network,
		coin_type: u32,
		account: u32,
	) -> WalletResult<(String, String)> {
		log::debug!("Generating extended key from mnemonic");

		// Generate the extended key from the mnemonic
		let xkey: BDKExtendedKey = mnemonic
			.clone()
			.into_extended_key()
			.map_err(|e| WalletError::DerivationError { message: format!("Failed to generate extended key: {}", e) })?;
		// Convert to xprv
		let xprv = xkey
			.into_xprv(network)
			.ok_or_else(|| WalletError::DerivationError { message: "Failed to convert to xprv".to_string() })?;

		log::debug!("Extended key generated successfully");
		log::debug!("Creating xprv fingerprint");

		// Create a secp context
		let secp = Secp256k1::new();
		// Create descriptors using BIP44 derivation paths
		let fingerprint = xprv.fingerprint(&secp);

		log::debug!("Fingerprint created successfully");
		log::debug!("Creating descriptors using BIP44 derivation paths");

		// External descriptor uses path m/44'/coin_type'/account'/0/* (for receiving
		// addresses)
		let external_descriptor = format!("wpkh([{}/44h/{}h/{}h]{}/*)", fingerprint, coin_type, account, xprv);
		// Internal descriptor uses path m/44'/coin_type'/account'/1/* (for change
		// addresses)
		let internal_descriptor = format!("wpkh([{}/44h/{}h/{}h]{}/1/*)", fingerprint, coin_type, account, xprv);

		log::debug!("Descriptors created successfully");

		Ok((external_descriptor, internal_descriptor))
	}

	/// Create a new BIP44 account from a mnemonic
	///
	/// # Arguments
	/// * `mnemonic` - The BIP39 mnemonic
	/// * `coin_type` - The coin type (0 for Bitcoin, 1 for Bitcoin Testnet)
	/// * `account` - The account index
	/// * `network` - The Bitcoin network
	///
	/// # Returns
	/// * `WalletResult<Self>` - The BIP44 account or an error
	pub fn from_mnemonic(mnemonic: &Mnemonic, coin_type: u32, account: u32, network: Network) -> WalletResult<Self> {
		log::debug!("Creating BIP44 account from mnemonic");

		// Construct the BIP44 path for the account
		let path = format!("m/44'/{}'/{}'", coin_type, account);
		// Derive the account key
		let account_key = ExtendedKey::from_mnemonic(mnemonic.to_string(), &path, network)?;

		log::debug!("Account key derived successfully");
		log::debug!("Creating descriptors for BDK wallet");

		// Create descriptors for the BDK wallet
		let (external_descriptor, internal_descriptor) =
			Self::create_descriptors(mnemonic, network, coin_type, account)?;

		log::debug!("Descriptors created successfully");
		log::debug!("Creating wallet");

		// Create the BDK wallet
		let wallet = BdkWallet::create(external_descriptor.clone(), internal_descriptor.clone())
			.network(network)
			.create_wallet_no_persist()
			.map_err(|e| WalletError::CreationError { message: format!("Failed to create wallet: {}", e) })?;

		log::debug!("Wallet created successfully");

		Ok(Self {
			coin_type,
			account,
			network,
			account_key,
			external_index: 0,
			internal_index: 0,
			wallet: Some(wallet),
			external_descriptor: Some(external_descriptor),
			internal_descriptor: Some(internal_descriptor),
		})
	}

	/// Get the next external (receiving) address
	///
	/// # Returns
	/// * `WalletResult<(Address, u32)>` - The address and its index, or an
	///   error
	pub fn next_external_address(&mut self) -> WalletResult<(Address, u32)> {
		let address = self.derive_address(false, self.external_index)?;
		let index = self.external_index;

		self.external_index += 1;

		Ok((address, index))
	}

	/// Get the next internal (change) address
	///
	/// # Returns
	/// * `WalletResult<(Address, u32)>` - The address and its index, or an
	///   error
	pub fn next_internal_address(&mut self) -> WalletResult<(Address, u32)> {
		let address = self.derive_address(true, self.internal_index)?;
		let index = self.internal_index;

		self.internal_index += 1;

		Ok((address, index))
	}

	/// Derive an address at a specific index
	///
	/// # Arguments
	/// * `internal` - Whether to derive an internal (change) address
	/// * `index` - The address index
	///
	/// # Returns
	/// * `WalletResult<Address>` - The derived address or an error
	pub fn derive_address(&self, internal: bool, index: u32) -> WalletResult<Address> {
		// Get the wallet instance
		let wallet = self
			.wallet
			.as_ref()
			.ok_or_else(|| {
				WalletError::WalletNotInitialized {
					message: "BDK wallet not initialized. Cannot derive address.".to_string(),
				}
			})?;

		// Determine the keychain kind (external or internal)
		let keychain_kind = if internal {
			KeychainKind::Internal
		} else {
			KeychainKind::External
		};

		// Get the address at the specified index
		let address_info = wallet.peek_address(keychain_kind, index);
		Ok(address_info.address)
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

	/// Get the account extended public key (xpub)
	///
	/// # Returns
	/// * `WalletResult<String>` - The account xpub or an error
	pub fn account_xpub(&self) -> WalletResult<String> {
		// Get the external descriptor
		let descriptor = self
			.external_descriptor
			.as_ref()
			.ok_or_else(|| WalletError::DescriptorError { message: "External descriptor not available".to_string() })?;

		// Extract the xpub (between ']' and '/0/*')
		self.extract_from_descriptor(descriptor, ']', "/0/*")
	}

	/// Get the master key fingerprint
	///
	/// # Returns
	/// * `WalletResult<String>` - The master key fingerprint
	pub fn master_fingerprint(&self) -> WalletResult<String> {
		// Get the external descriptor
		let descriptor = self
			.external_descriptor
			.as_ref()
			.ok_or_else(|| WalletError::DescriptorError { message: "External descriptor not available".to_string() })?;

		// Extract the fingerprint (between '[' and '/')
		self.extract_from_descriptor(descriptor, '[', "/")
	}

	/// Get the current external (receiving) address index
	///
	/// # Returns
	/// * `u32` - The current external address index
	pub fn external_index(&self) -> u32 {
		self.external_index
	}

	/// Get the current internal (change) address index
	///
	/// # Returns
	/// * `u32` - The current internal address index
	pub fn internal_index(&self) -> u32 {
		self.internal_index
	}

	/// Set the external (receiving) address index
	///
	/// # Arguments
	/// * `index` - The new external address index
	pub fn set_external_index(&mut self, index: u32) {
		self.external_index = index;
	}

	/// Set the internal (change) address index
	///
	/// # Arguments
	/// * `index` - The new internal address index
	pub fn set_internal_index(&mut self, index: u32) {
		self.internal_index = index;
	}

	/// Get the derivation path for this account
	///
	/// # Returns
	/// * `String` - The account derivation path
	pub fn path(&self) -> String {
		self.account_key
			.path()
			.to_string()
	}

	/// Get the network
	///
	/// # Returns
	/// * `Network` - The Bitcoin network
	pub fn network(&self) -> Network {
		self.network
	}

	/// Get the coin type
	///
	/// # Returns
	/// * `u32` - The coin type
	pub fn coin_type(&self) -> u32 {
		self.coin_type
	}

	/// Get the account index
	///
	/// # Returns
	/// * `u32` - The account index
	pub fn account(&self) -> u32 {
		self.account
	}

	/// Get the internal descriptor string
	///
	/// # Returns
	/// * `WalletResult<String>` - The internal descriptor string or an error
	pub fn internal_descriptor(&self) -> WalletResult<String> {
		self.internal_descriptor
			.as_ref()
			.map(|s| s.clone())
			.ok_or_else(|| WalletError::DescriptorError { message: "Internal descriptor not available".to_string() })
	}

	/// Get the change path from the internal descriptor
	///
	/// # Returns
	/// * `WalletResult<String>` - The change path or an error
	pub fn change_path(&self) -> WalletResult<String> {
		// Get the internal descriptor
		let descriptor = self.internal_descriptor()?;

		// Extract the path (between '[' and ']')
		let path_with_fingerprint = self.extract_from_descriptor(&descriptor, '[', "]")?;

		// The path includes the fingerprint, so we need to extract just the path part
		let path = path_with_fingerprint
			.split('/')
			.skip(1) // Skip the fingerprint
			.collect::<Vec<&str>>()
			.join("/");

		Ok(format!("m/{}", path))
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use bdk_wallet::keys::bip39::Mnemonic;

	#[test]
	fn test_bip44_from_mnemonic() {
		let mnemonic_str =
			"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
		let mnemonic = Mnemonic::parse(mnemonic_str).unwrap();
		let coin_type = 0; // Bitcoin
		let account = 0;
		let network = Network::Bitcoin;

		let account = HDAccount::from_mnemonic(&mnemonic, coin_type, account, network).unwrap();

		assert_eq!(account.coin_type(), coin_type);
		assert_eq!(account.account(), account.account);
		assert_eq!(account.network(), network);
		assert_eq!(account.external_index(), 0);
		assert_eq!(account.internal_index(), 0);

		// Verify that the wallet was initialized
		assert!(account
			.wallet
			.is_some());

		// Verify that the descriptors were created
		assert!(account
			.external_descriptor
			.is_some());
		assert!(account
			.internal_descriptor
			.is_some());
	}

	#[test]
	fn test_derive_address() {
		let mnemonic_str =
			"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
		let mnemonic = Mnemonic::parse(mnemonic_str).unwrap();
		let coin_type = 0; // Bitcoin
		let account = 0;
		let network = Network::Bitcoin;

		let mut account = HDAccount::from_mnemonic(&mnemonic, coin_type, account, network).unwrap();

		// Get the first external address
		let (address1, index1) = account
			.next_external_address()
			.unwrap();
		assert_eq!(index1, 0);

		// Get the second external address
		let (address2, index2) = account
			.next_external_address()
			.unwrap();
		assert_eq!(index2, 1);

		// Addresses should be different
		assert_ne!(address1.to_string(), address2.to_string());

		// Test getting the account xpub
		let xpub = account
			.account_xpub()
			.unwrap();
		assert!(!xpub.is_empty());

		// Test getting the master fingerprint
		let fingerprint = account
			.master_fingerprint()
			.unwrap();
		assert!(!fingerprint.is_empty());
	}

	#[test]
	fn test_internal_descriptor_and_change_path() {
		let mnemonic_str =
			"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
		let mnemonic = Mnemonic::parse(mnemonic_str).unwrap();
		let coin_type = 0; // Bitcoin
		let account = 0;
		let network = Network::Bitcoin;

		let account = HDAccount::from_mnemonic(&mnemonic, coin_type, account, network).unwrap();

		// Test getting the internal descriptor
		let internal_desc = account
			.internal_descriptor()
			.unwrap();
		assert!(!internal_desc.is_empty());
		assert!(internal_desc.contains("/1/*"));

		// Test getting the change path
		let change_path = account
			.change_path()
			.unwrap();
		assert!(!change_path.is_empty());
		assert!(change_path.contains("44h"));
		assert!(change_path.contains("0h"));
		assert!(change_path.contains("0h"));
	}
}
