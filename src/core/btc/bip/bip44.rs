use bip39::Mnemonic;
use bitcoin::CompressedPublicKey;
use bitcoin::{secp256k1::Secp256k1, Address, Network};
use secrecy::{ExposeSecret, SecretBox};
use zeroize::Zeroize;

use crate::core::btc::bip::bip32::ExtendedKey;
use crate::core::btc::SegWitDerivationPathScheme;
use crate::core::btc::TaprootDerivationPathScheme;
use crate::core::btc::{DerivationPath, DerivationPathScheme, KeychainKind, ScriptContext};
use crate::core::errors::{WalletError, WalletResult};
use crate::core::CoinType;

/// Legacy script context (P2PKH addresses).
///
/// Used for addresses that start with '1' on mainnet.
pub struct Legacy;

impl ScriptContext for Legacy {}

/// BIP44 derivation path scheme (Legacy addresses - P2PKH).
///
/// BIP44 defines a logical hierarchy for deterministic wallets based on an
/// algorithm described in BIP32, which allows handling multiple coins,
/// accounts, and receiving and change addresses.
///
/// The path structure is: m/44'/coin_type'/account'/change/address_index
///
/// For Bitcoin:
/// - 44': Purpose (BIP44)
/// - 0': Coin type (Bitcoin)
/// - account': Account index
/// - 0: External chain (receiving addresses)
/// - 1: Internal chain (change addresses)
/// - address_index: Address index
///
/// See: https://github.com/bitcoin/bips/blob/master/bip-0044.mediawiki
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LegacyDerivationPathScheme;

impl DerivationPathScheme for LegacyDerivationPathScheme {
	fn purpose() -> u32 {
		44
	}

	fn descriptor_prefix() -> &'static str {
		"pkh"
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
			format!("pkh([{}/44h/{}h/{}h]{}/*)", fingerprint, coin_type, account, xprv),
			format!("pkh([{}/44h/{}h/{}h]{}/1/*)", fingerprint, coin_type, account, xprv),
		)
	}
}

/// Wallet configuration parameters.
///
/// This struct holds the configuration parameters for a wallet which provide
/// the context for creating a hierarchical deterministic wallet.
#[derive(Debug, Zeroize)]
pub struct WalletConfig {
	/// The BIP39 mnemonic
	mnemonic: SecretBox<Mnemonic>,
	/// The passphrase for the mnemonic
	passphrase: SecretBox<Option<String>>,
	/// The account index
	account: u32,
	/// The coin type (0 for Bitcoin, 1 for Bitcoin Testnet)
	#[zeroize(skip)]
	coin_type: CoinType,
	/// The network (mainnet, testnet, etc.)
	#[zeroize(skip)]
	network: Network,
	/// Derivation path scheme
	#[zeroize(skip)]
	scheme: DerivationPath,
}

/// Hierarchical Deterministic wallet implementation.
///
/// This implementation supports multiple address types through different
/// derivation path schemes:
/// - BIP44: Legacy addresses (P2PKH) with
///   m/44'/coin_type'/account'/change/index
/// - BIP84: SegWit v0 addresses (P2WPKH) with
///   m/84'/coin_type'/account'/change/index
/// - BIP86: Taproot addresses (P2TR) with
///   m/86'/coin_type'/account'/change/index
///
/// See:
/// - https://github.com/bitcoin/bips/blob/master/bip-0044.mediawiki (Legacy)
/// - https://github.com/bitcoin/bips/blob/master/bip-0084.mediawiki (SegWit v0)
/// - https://github.com/bitcoin/bips/blob/master/bip-0086.mediawiki (Taproot)
#[derive(Debug, Zeroize)]
pub struct HDWallet {
	/// The account index
	account: u32,
	/// The extended key for the account
	account_key: ExtendedKey,
	/// The current external (receiving) address index
	external_index: u32,
	/// The current internal (change) address index
	internal_index: u32,
	/// External descriptor for the wallet
	external_descriptor: Option<String>,
	/// Internal descriptor for the wallet
	internal_descriptor: Option<String>,
	/// The coin type
	#[zeroize(skip)]
	coin_type: CoinType,
	/// The network (mainnet, testnet, etc.)
	#[zeroize(skip)]
	network: Network,
	/// Derivation path scheme
	#[zeroize(skip)]
	scheme: DerivationPath,
}

impl HDWallet {
	/// Creates output descriptors for the wallet from a mnemonic.
	///
	/// This method generates the external (receiving) and internal (change)
	/// descriptors using the appropriate derivation path scheme.
	///
	/// # Parameters
	/// * account_key - The extended key for the account
	/// * scheme - The derivation path scheme (BIP44, BIP84, BIP86)
	/// * coin_type - The coin type
	/// * account - The account index
	///
	/// # Returns
	/// A tuple of (external_descriptor, internal_descriptor) or an error

	fn create_descriptors(
		account_key: &ExtendedKey,
		scheme: &DerivationPath,
		coin_type: CoinType,
		account: u32,
	) -> WalletResult<(String, String)> {
		let secp = Secp256k1::new();
		let coin = u32::from(coin_type);
		let xprv = account_key.get_xpriv()?;
		let fingerprint = xprv
			.fingerprint(&secp)
			.to_string();

		let descriptors = match scheme {
			DerivationPath::Legacy(_) => {
				LegacyDerivationPathScheme::descriptor_format(&fingerprint, coin, account, xprv.to_string())
			}
			DerivationPath::SegWit(_) => {
				SegWitDerivationPathScheme::descriptor_format(&fingerprint, coin, account, xprv.to_string())
			}
			DerivationPath::Taproot(_) => {
				TaprootDerivationPathScheme::descriptor_format(&fingerprint, coin, account, xprv.to_string())
			}
		};

		Ok(descriptors)
	}

	/// Get the next external (receiving) address.
	///
	/// # Returns
	/// The address and its index, or an error
	pub fn next_external_address(&mut self) -> WalletResult<(Address, u32)> {
		let address = self.derive_address(false, self.external_index)?;
		let index = self.external_index;

		if index >= 5_000_000 {
			return Err(WalletError::DerivationError { message: "Index too large".to_string() });
		}

		self.external_index += 1;

		Ok((address, index))
	}

	/// Get the next internal (change) address.
	///
	/// # Returns
	/// The address and its index, or an error
	pub fn next_internal_address(&mut self) -> WalletResult<(Address, u32)> {
		let address = self.derive_address(true, self.internal_index)?;
		let index = self.internal_index;

		if index >= 5_000_000 {
			return Err(WalletError::DerivationError { message: "Index too large".to_string() });
		}

		self.internal_index += 1;

		Ok((address, index))
	}

	/// Peek at an address at a specific index without incrementing the counter.
	///
	/// # Arguments
	/// * `keychain_kind` - The keychain kind (external or internal)
	/// * `index` - The address index
	///
	/// # Returns
	/// The address at the specified index
	pub fn peek_address(&self, keychain_kind: KeychainKind, index: u32) -> WalletResult<Address> {
		// Determine the path based on the keychain kind
		let change = u32::from(keychain_kind) as i32;
		// Construct the derivation path
		let path = format!(
			"{}/{}/{}",
			self.account_key
				.path(),
			change,
			index
		);

		// Derive the key at the specified path
		let child_key = self
			.account_key
			.derive_child(&path)?;
		// Get the public key
		let xpub = child_key.get_xpub()?;
		let secp = Secp256k1::new();

		// Create the address based on the derivation path scheme
		let address = match self.scheme {
			DerivationPath::Legacy(_) => {
				// Convert to bitcoin::PublicKey
				let bitcoin_pubkey = bitcoin::PublicKey::new(xpub.public_key);
				Address::p2pkh(&bitcoin_pubkey, self.network) // Legacy (P2PKH)
			}
			DerivationPath::SegWit(_) => {
				// For SegWit v0, we need a compressed public key
				let pubkey = bitcoin::key::PublicKey::new(xpub.public_key);
				let compressed_pubkey = CompressedPublicKey::try_from(pubkey)?;

				Address::p2wpkh(&compressed_pubkey, self.network)
			}
			DerivationPath::Taproot(_) => {
				// For Taproot, we need the x-only public key
				let x_only_pubkey = bitcoin::key::XOnlyPublicKey::from(xpub.public_key);
				Address::p2tr(&secp, x_only_pubkey, None, self.network)
			}
		};

		Ok(address)
	}

	/// Derive an address at a specific index.
	///
	/// # Arguments
	/// * `internal` - Whether to derive an internal (change) address
	/// * `index` - The address index
	///
	/// # Returns
	/// The derived address or an error
	pub fn derive_address(&self, internal: bool, index: u32) -> WalletResult<Address> {
		// Determine the keychain kind (external or internal)
		let keychain_kind = if internal {
			KeychainKind::Internal
		} else {
			KeychainKind::External
		};

		// Get the address at the specified index
		self.peek_address(keychain_kind, index)
	}

	/// Helper method to extract a substring from a descriptor based on
	/// delimiters.
	///
	/// # Parameters
	/// * `descriptor` - The descriptor string to extract from
	/// * `start_delimiter` - The character that marks the start of the
	///   substring (exclusive)
	/// * `end_delimiter` - The string that marks the end of the substring
	///   (exclusive)
	///
	/// # Returns
	/// The extracted substring or an error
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

	/// Get the account extended public key (xpub).
	///
	/// # Returns
	/// The account xpub or an error
	pub fn account_xpub(&self) -> WalletResult<String> {
		// Get the external descriptor
		let descriptor = self
			.external_descriptor
			.as_ref()
			.ok_or_else(|| WalletError::DescriptorError { message: "External descriptor not available".to_string() })?;

		// Extract the xpub (between ']' and '/0/*')
		self.extract_from_descriptor(descriptor, ']', "/0/*")
	}

	/// Get the current external (receiving) address index.
	///
	/// # Returns
	/// The current external address index
	pub fn get_external_index(&self) -> u32 {
		self.external_index
	}

	/// Get the current internal (change) address index.
	///
	/// # Returns
	/// The current internal address index
	pub fn get_internal_index(&self) -> u32 {
		self.internal_index
	}

	/// Set the external (receiving) address index.
	///
	/// # Arguments
	/// The new external address index
	pub fn set_external_index(&mut self, index: u32) {
		self.external_index = index;
	}

	/// Set the internal (change) address index.
	///
	/// # Arguments
	/// The new internal address index
	pub fn set_internal_index(&mut self, index: u32) {
		self.internal_index = index;
	}

	/// Get the derivation path for this account.
	///
	/// # Returns
	/// The account derivation path
	pub fn get_path(&self) -> String {
		self.account_key
			.path()
			.to_string()
	}

	/// Get the network.
	///
	/// # Returns
	/// The Bitcoin network
	pub fn get_network(&self) -> Network {
		self.network
	}

	/// Get the derivation scheme.
	///
	/// # Returns
	/// The derivation scheme
	pub fn get_derivation_scheme(&self) -> DerivationPath {
		self.scheme
	}

	/// Get the coin type.
	///
	/// # Returns
	/// The coin type
	pub fn get_coin_type(&self) -> CoinType {
		self.coin_type
	}

	/// Get the account index.
	///
	/// # Returns
	/// The account index
	pub fn get_account(&self) -> u32 {
		self.account
	}

	/// Get the internal descriptor string.
	///
	/// # Returns
	/// The internal descriptor string or an error
	pub fn get_internal_descriptor(&self) -> WalletResult<String> {
		self.internal_descriptor
			.clone()
			.ok_or_else(|| WalletError::DescriptorError { message: "Internal descriptor not available".to_string() })
	}

	/// Get the change path from the internal descriptor.
	///
	/// # Returns
	/// The change path or an error
	pub fn get_change_path(&self) -> WalletResult<String> {
		// Get the internal descriptor
		let descriptor = self.get_internal_descriptor()?;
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

	/// Get the master key fingerprint.
	///
	/// # Returns
	/// The master key fingerprint
	pub fn get_master_fingerprint(&self) -> WalletResult<String> {
		// Get the external descriptor
		let descriptor = self
			.external_descriptor
			.as_ref()
			.ok_or_else(|| WalletError::DescriptorError { message: "External descriptor not available".to_string() })?;

		// Extract the fingerprint (between '[' and '/')
		self.extract_from_descriptor(descriptor, '[', "/")
	}
}

impl TryFrom<WalletConfig> for HDWallet {
	type Error = WalletError;

	/// Create a new HD wallet from a config.
	///
	/// # Arguments
	/// * `config` - The wallet configuration
	///
	/// # Returns
	/// The HD wallet or an error
	fn try_from(config: WalletConfig) -> Result<Self, Self::Error> {
		let WalletConfig { mnemonic, coin_type, account, network, passphrase, scheme } = config;

		// Get the scheme index
		let purpose = scheme.get_purpose();
		// Get the raw passphrase
		let passphrase = passphrase
			.expose_secret()
			.clone();
		// Construct the path for the account using the scheme's purpose
		let path = format!("m/{}'/{}'/{}'", purpose, coin_type, account);
		// Derive the account key
		let account_key = ExtendedKey::from_mnemonic(mnemonic, &path, network, passphrase)?;
		// Create descriptors for the BDK wallet
		let (external_descriptor, internal_descriptor) =
			Self::create_descriptors(&account_key, &scheme, coin_type, account)?;

		Ok(Self {
			coin_type,
			account,
			network,
			scheme,
			account_key,
			external_index: 0,
			internal_index: 0,
			external_descriptor: Some(external_descriptor),
			internal_descriptor: Some(internal_descriptor),
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use bip39::Mnemonic;
	use bitcoin::Network;

	const TEST_MNEMONIC: &str =
		"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
	const TEST_PASSWORD: &str = "test";

	#[test]
	fn test_legacy_wallet_creation() {
		let mnemonic = Mnemonic::parse(TEST_MNEMONIC).unwrap();
		let coin_type = 0; // Bitcoin mainnet
		let account = 0;
		let network = Network::Bitcoin;
		let passphrase = Some(TEST_PASSWORD.to_string());

		let wallet = LegacyWallet::from_mnemonic(&mnemonic, coin_type, account, network, passphrase).unwrap();

		assert_eq!(wallet.coin_type(), coin_type);
		assert_eq!(wallet.account(), account);
		assert_eq!(wallet.network(), network);
		assert_eq!(wallet.path(), "m/44'/0'/0'");
		assert_eq!(wallet.external_index(), 0);
		assert_eq!(wallet.internal_index(), 0);
	}

	#[test]
	fn test_segwit_wallet_creation() {
		let mnemonic = Mnemonic::parse(TEST_MNEMONIC).unwrap();
		let coin_type = 0; // Bitcoin mainnet
		let account = 0;
		let network = Network::Bitcoin;
		let passphrase = Some(TEST_PASSWORD.to_string());

		let wallet = SegWitWallet::from_mnemonic(&mnemonic, coin_type, account, network, passphrase).unwrap();

		assert_eq!(wallet.coin_type(), coin_type);
		assert_eq!(wallet.account(), account);
		assert_eq!(wallet.network(), network);
		assert_eq!(wallet.path(), "m/84'/0'/0'");
		assert_eq!(wallet.external_index(), 0);
		assert_eq!(wallet.internal_index(), 0);
	}

	#[test]
	fn test_taproot_wallet_creation() {
		let mnemonic = Mnemonic::parse(TEST_MNEMONIC).unwrap();
		let coin_type = 0; // Bitcoin mainnet
		let account = 0;
		let network = Network::Bitcoin;
		let passphrase = Some(TEST_PASSWORD.to_string());

		let wallet = TaprootWallet::from_mnemonic(&mnemonic, coin_type, account, network, passphrase).unwrap();

		assert_eq!(wallet.coin_type(), coin_type);
		assert_eq!(wallet.account(), account);
		assert_eq!(wallet.network(), network);
		assert_eq!(wallet.path(), "m/86'/0'/0'");
		assert_eq!(wallet.external_index(), 0);
		assert_eq!(wallet.internal_index(), 0);
	}

	#[test]
	fn test_address_derivation() {
		let mnemonic = Mnemonic::parse(TEST_MNEMONIC).unwrap();
		let coin_type = 0; // Bitcoin mainnet
		let account = 0;
		let network = Network::Bitcoin;
		let passphrase = Some(TEST_PASSWORD.to_string());

		// Create wallets for each address type
		let mut legacy_wallet =
			LegacyWallet::from_mnemonic(&mnemonic, coin_type, account, network, passphrase).unwrap();
		let mut segwit_wallet =
			SegWitWallet::from_mnemonic(&mnemonic, coin_type, account, network, passphrase).unwrap();
		let mut taproot_wallet =
			TaprootWallet::from_mnemonic(&mnemonic, coin_type, account, network, passphrase).unwrap();

		// Derive addresses
		let (legacy_address, legacy_index) = legacy_wallet
			.next_external_address()
			.unwrap();
		let (segwit_address, segwit_index) = segwit_wallet
			.next_external_address()
			.unwrap();
		let (taproot_address, taproot_index) = taproot_wallet
			.next_external_address()
			.unwrap();

		// Check indices
		assert_eq!(legacy_index, 0);
		assert_eq!(segwit_index, 0);
		assert_eq!(taproot_index, 0);

		// Check that the addresses are different
		assert_ne!(legacy_address.to_string(), segwit_address.to_string());
		assert_ne!(legacy_address.to_string(), taproot_address.to_string());
		assert_ne!(segwit_address.to_string(), taproot_address.to_string());

		// Check address formats
		assert!(legacy_address
			.to_string()
			.starts_with('1')); // Legacy addresses start with '1'
		assert!(segwit_address
			.to_string()
			.starts_with("bc1q")); // SegWit v0 addresses start with 'bc1q'
		assert!(taproot_address
			.to_string()
			.starts_with("bc1p")); // Taproot addresses start with 'bc1p'
	}

	#[test]
	fn test_descriptor_extraction() {
		let mnemonic = Mnemonic::parse(TEST_MNEMONIC).unwrap();
		let coin_type = 0; // Bitcoin mainnet
		let account = 0;
		let network = Network::Bitcoin;
		let passphrase = Some(TEST_PASSWORD.to_string());

		// Create wallets for each address type
		let legacy_wallet = LegacyWallet::from_mnemonic(&mnemonic, coin_type, account, network, passphrase).unwrap();
		let segwit_wallet = SegWitWallet::from_mnemonic(&mnemonic, coin_type, account, network, passphrase).unwrap();
		let taproot_wallet = TaprootWallet::from_mnemonic(&mnemonic, coin_type, account, network, passphrase).unwrap();

		// Get fingerprints
		let legacy_fingerprint = legacy_wallet
			.master_fingerprint()
			.master_fingerprint()
			.unwrap();
		let segwit_fingerprint = segwit_wallet
			.master_fingerprint()
			.unwrap();
		let taproot_fingerprint = taproot_wallet
			.master_fingerprint()
			.unwrap();

		// All fingerprints should be the same since they come from the same mnemonic
		assert_eq!(legacy_fingerprint, segwit_fingerprint);
		assert_eq!(legacy_fingerprint, taproot_fingerprint);

		// Get change paths
		let legacy_change_path = legacy_wallet
			.change_path()
			.unwrap();
		let segwit_change_path = segwit_wallet
			.change_path()
			.unwrap();
		let taproot_change_path = taproot_wallet
			.change_path()
			.unwrap();

		// Change paths should follow the correct BIP format
		assert_eq!(legacy_change_path, "m/44h/0h/0h/1");
		assert_eq!(segwit_change_path, "m/84h/0h/0h/1");
		assert_eq!(taproot_change_path, "m/86h/0h/0h/1");
	}
}
