use alloc::fmt::Debug;
use serde::{Deserialize, Serialize};

use crate::core::address::Address;
use crate::core::amount::Amount;
use crate::core::CoinType;
use crate::services::qr::ToQrCode;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransactionMetadata {
	Bitcoin {
		utxos: Vec<Utxo>,     // UTXOs to spend
		input_amount: Amount, // Total input amount for fee validation
	},
}

impl Default for TransactionMetadata {
	fn default() -> Self {
		TransactionMetadata::Bitcoin { utxos: vec![], input_amount: Amount::new(0.into()) }
	}
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Utxo {
	pub txid: String,
	pub vout: u32,
	pub amount: Amount,
	pub script_pubkey: String, // Hex-encoded scriptPubKey
}

/// Represents a generic transaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
	/// The coin type of the transaction
	pub coin_type: CoinType,
	/// The sender of the transaction
	pub from: Option<Address>,
	/// The recipient of the transaction
	pub to: Address,
	/// The amount of the transaction
	pub amount: Amount,
	/// The fee of the transaction
	pub fee: Option<Amount>,
	/// The script data of the transaction
	pub data: Option<Vec<u8>>,
}

impl Transaction {
	pub fn new(
		coin_type: CoinType,
		from: Option<Address>,
		to: Address,
		amount: Amount,
		fee: Option<Amount>,
		data: Option<Vec<u8>>,
	) -> Self {
		Transaction { coin_type, from, to, amount, fee, data }
	}
}

/// Trait for building and signing transactions
pub trait TransactionBuilder {
	type UnsignedTransaction: Serialize;
	type SignedTransaction: Serialize + ToQrCode;

	// Build a transaction (returns network-specific transaction)
	fn build(&self, metadata: &TransactionMetadata) -> Result<Self::UnsignedTransaction, String>;

	// Sign the transaction
	fn sign(&self, tx: &Self::UnsignedTransaction, private_key: &[u8]) -> Result<Self::SignedTransaction, String>;
}
