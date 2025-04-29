use bip39::Mnemonic;
use bitcoin::CompressedPublicKey;
use bitcoin::{secp256k1::Secp256k1, Address as BitcoinAddress, Network};
use secrecy::{ExposeSecret, SecretBox};
use zeroize::Zeroize;

use crate::core::address::Address;
use crate::core::btc::bip::bip32::ExtendedKey;
use crate::core::btc::SegWitDerivationPathScheme;
use crate::core::btc::TaprootDerivationPathScheme;
use crate::core::btc::{DerivationPath, DerivationPathScheme, KeychainKind, ScriptContext};
use crate::core::constants::TEST_NET_MODE;
use crate::core::errors::{WalletError, WalletResult};
use crate::core::wallet::HDWallet;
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LegacyDerivationPathScheme;

impl DerivationPathScheme for LegacyDerivationPathScheme {
	fn purpose() -> u32 {
		44
	}

	fn descriptor_prefix() -> &'static str {
		"pkh"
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
	passphrase: SecretBox<String>,
	/// The account external index (receiving addresses)
	external_index: u32,
	/// The account internal index (change addresses)
	internal_index: u32,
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

impl WalletConfig {
	/// Creates a new wallet configuration.
	///
	/// # Parameters
	/// * mnemonic - The BIP39 mnemonic
	/// * passphrase - The passphrase for the mnemonic
	pub fn new(mnemonic: SecretBox<String>, passphrase: SecretBox<String>) -> WalletResult<Self> {
		let mnemonic = Mnemonic::parse(mnemonic.expose_secret())?;
		let mnemonic = SecretBox::new(Box::new(mnemonic));

		let network: Network;
		let coin_type: CoinType;
		if TEST_NET_MODE {
			network = Network::Testnet;
			coin_type = CoinType::TestNet;
		} else {
			network = Network::Bitcoin;
			coin_type = CoinType::Bitcoin;
		}

		let internal_index = 0;
		let external_index = 0;

		Ok(Self {
			mnemonic,
			passphrase,
			internal_index,
			external_index,
			network,
			coin_type,
			scheme: Default::default(),
		})
	}

	/// Set the external index.
	///
	/// # Parameters
	/// * index - The account index
	pub fn set_external_index<T>(&mut self, index: T)
	where
		T: Into<u32>,
	{
		self.external_index = index.into();
	}

	/// Set the internal index.
	///
	/// # Parameters
	/// * index - The account index
	pub fn set_internal_index<T>(&mut self, index: T)
	where
		T: Into<u32>,
	{
		self.internal_index = index.into();
	}

	/// Set the network.
	///
	/// # Parameters
	/// * network - The network (mainnet, testnet, etc.)
	pub fn set_network(&mut self, network: Network) {
		self.network = network;
	}

	/// Set the coin type.
	///
	/// # Parameters
	/// * coin_type - The coin type
	pub fn set_coin_type(&mut self, coin_type: CoinType) {
		self.coin_type = coin_type;
	}

	/// Set the derivation path scheme.
	///
	/// # Parameters
	/// * scheme - The derivation path scheme
	pub fn set_scheme(&mut self, scheme: DerivationPath) {
		self.scheme = scheme;
	}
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
pub struct BitcoinHDWallet {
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

impl BitcoinHDWallet {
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
		internal_index: u32,
		external_index: u32,
	) -> WalletResult<(String, String)> {
		let secp = Secp256k1::new();
		let coin_type = u32::from(coin_type);
		let xprv = account_key.get_xpriv()?;
		let fingerprint = xprv
			.fingerprint(&secp)
			.to_string();
		let xprv = xprv.to_string();

		let descriptors = match scheme {
			DerivationPath::Legacy(_) => {
				LegacyDerivationPathScheme::descriptor_format(
					&fingerprint,
					coin_type,
					internal_index,
					external_index,
					&xprv,
				)
			}
			DerivationPath::SegWit(_) => {
				SegWitDerivationPathScheme::descriptor_format(
					&fingerprint,
					coin_type,
					internal_index,
					external_index,
					&xprv,
				)
			}
			DerivationPath::Taproot(_) => {
				TaprootDerivationPathScheme::descriptor_format(
					&fingerprint,
					coin_type,
					internal_index,
					external_index,
					&xprv,
				)
			}
		};

		Ok(descriptors)
	}

	/// Get the next external (receiving) address.
	///
	/// # Returns
	/// The address and its index, or an error
	pub fn next_external_address(&mut self) -> WalletResult<(BitcoinAddress, u32)> {
		let address = self.derive_next_address(false, self.external_index)?;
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
	pub fn next_internal_address(&mut self) -> WalletResult<(BitcoinAddress, u32)> {
		let address = self.derive_next_address(true, self.internal_index)?;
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
	pub fn peek_address(&self, keychain_kind: KeychainKind, index: u32) -> WalletResult<BitcoinAddress> {
		log::debug!("Peeking at address at index {} for keychain kind {:?}", index, keychain_kind);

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

		log::debug!("Derived path: {}", path);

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
				BitcoinAddress::p2pkh(bitcoin_pubkey, self.network) // Legacy (P2PKH)
			}
			DerivationPath::SegWit(_) => {
				// For SegWit v0, we need a compressed public key
				let pubkey = bitcoin::key::PublicKey::new(xpub.public_key);
				let compressed_pubkey = CompressedPublicKey::try_from(pubkey)?;

				BitcoinAddress::p2wpkh(&compressed_pubkey, self.network)
			}
			DerivationPath::Taproot(_) => {
				// For Taproot, we need the x-only public key
				let x_only_pubkey = bitcoin::key::XOnlyPublicKey::from(xpub.public_key);
				BitcoinAddress::p2tr(&secp, x_only_pubkey, None, self.network)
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
	pub fn derive_next_address(&self, internal: bool, index: u32) -> WalletResult<BitcoinAddress> {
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
}

impl HDWallet for BitcoinHDWallet {
	fn get_external_index(&self) -> u32 {
		self.external_index
	}

	fn get_internal_index(&self) -> u32 {
		self.internal_index
	}

	fn derive_address(&self, internal: bool, index: u32) -> WalletResult<Address> {
		// Use the existing implementation but convert the Address to a String
		let address = self.peek_address(
			if internal {
				KeychainKind::Internal
			} else {
				KeychainKind::External
			},
			index,
		)?;

		let coin_type = self.get_coin_type();
		Ok(Address::new(coin_type, address))
	}

	fn get_xpub(&self) -> WalletResult<String> {
		let xpub = self
			.account_key
			.get_xpub()?;
		Ok(xpub.to_string())
	}

	fn export_xpub(&self) -> WalletResult<String> {
		// Get the external descriptor
		let descriptor = self
			.external_descriptor
			.as_ref()
			.ok_or_else(|| WalletError::DescriptorError { message: "External descriptor not available".to_string() })?;

		// Extract the xpub (between ']' and '/0/*')
		self.extract_from_descriptor(descriptor, ']', "/0/*")
	}

	fn get_master_fingerprint(&self) -> WalletResult<String> {
		// Get the external descriptor
		let descriptor = self
			.external_descriptor
			.as_ref()
			.ok_or_else(|| WalletError::DescriptorError { message: "External descriptor not available".to_string() })?;

		// Extract the fingerprint (between '[' and '/')
		self.extract_from_descriptor(descriptor, '[', "/")
	}

	fn get_coin_type(&self) -> CoinType {
		self.coin_type
	}

	fn get_purpose(&self) -> u32 {
		self.scheme
			.get_purpose()
	}
}

impl TryFrom<WalletConfig> for BitcoinHDWallet {
	type Error = WalletError;

	/// Create a new HD wallet from a config.
	///
	/// # Arguments
	/// * `config` - The wallet configuration
	///
	/// # Returns
	/// The HD wallet or an error
	fn try_from(config: WalletConfig) -> Result<Self, Self::Error> {
		let WalletConfig { mnemonic, coin_type, internal_index, external_index, network, passphrase, scheme } = config;

		// Get the scheme index
		let purpose = scheme.get_purpose();
		// We need the int value for the coin type in the derivation path
		let coin_int = u32::from(coin_type);
		// Construct the path for the account using the scheme's purpose
		let path = format!("m/{}'/{}'/{}'", purpose, coin_int, external_index);
		// Derive the account key
		let account_key = ExtendedKey::from_mnemonic(mnemonic, &path, network, passphrase)?;
		// Create descriptors
		let (external_descriptor, internal_descriptor) =
			Self::create_descriptors(&account_key, &scheme, coin_type, internal_index, external_index)?;

		Ok(Self {
			coin_type,
			network,
			scheme,
			account_key,
			external_index,
			internal_index,
			external_descriptor: Some(external_descriptor),
			internal_descriptor: Some(internal_descriptor),
		})
	}
}
