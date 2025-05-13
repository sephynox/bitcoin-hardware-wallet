use core::str::FromStr;

use bitcoin::absolute::LockTime;
use bitcoin::address::Address as BitcoinAddress;
use bitcoin::blockdata::script::Script;
use bitcoin::blockdata::transaction::{OutPoint, Transaction as BitcoinTx, TxIn, TxOut};
use bitcoin::key::PrivateKey;
use bitcoin::psbt::Psbt as BitcoinPSBT;
use bitcoin::secp256k1::Secp256k1;
use bitcoin::sighash::{EcdsaSighashType, SighashCache};
use bitcoin::transaction::Version;
use bitcoin::{Amount, Network as BitcoinNetwork, ScriptBuf, Sequence, Witness};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

use crate::core::transaction::{Transaction, TransactionBuilder, TransactionMetadata};
use crate::services::qr::{QrCode, QrCodeResult, ToQrCode};

impl ToQrCode for BitcoinPSBT {
	fn to_qr_code(&self, size: usize) -> QrCodeResult<QrCode> {
		let psbt_data = self.serialize();
		let psbt_string = hex::encode(&psbt_data);

		Ok(QrCode::new(&psbt_string)?.with_size(size))
	}
}

pub struct BitcoinTransactionBuilder {
	tx: Transaction,
	metadata: TransactionMetadata,
}

impl BitcoinTransactionBuilder {
	pub fn new(tx: Transaction) -> Self {
		let metadata = TransactionMetadata::default();
		BitcoinTransactionBuilder { tx, metadata }
	}
}

impl TransactionBuilder for BitcoinTransactionBuilder {
	type UnsignedTransaction = BitcoinPSBT;
	type SignedTransaction = BitcoinPSBT;

	fn build(&self, metadata: &TransactionMetadata) -> Result<Self::UnsignedTransaction, String> {
		// Validate coin type and address
		if self
			.tx
			.to
			.coin_type
			!= self
				.tx
				.coin_type
		{
			return Err("Address coin type mismatch".to_string());
		}

		let to_address = BitcoinAddress::from_str(
			&self
				.tx
				.to
				.address,
		)
		.map_err(|e| format!("Invalid Bitcoin address: {}", e))?;

		// Verify the address is for the correct network and get a network-checked
		// address
		let to_address = if to_address.is_valid_for_network(BitcoinNetwork::Bitcoin) {
			to_address
				.require_network(BitcoinNetwork::Bitcoin)
				.map_err(|_| "Address for wrong network".to_string())?
		} else {
			return Err("Address is not valid for Bitcoin network".to_string());
		};

		// Extract UTXOs from metadata
		#[allow(irrefutable_let_patterns)]
		let TransactionMetadata::Bitcoin { utxos, input_amount } = metadata
		else {
			return Err("Invalid metadata for Bitcoin".to_string());
		};

		// Convert amounts to satoshis
		let amount_sat = (self
			.tx
			.amount
			.as_decimal()
			* Decimal::from(100_000_000))
		.to_u64()
		.ok_or("Invalid amount")?;
		let amount_sat = Amount::from_sat(amount_sat);

		let input_amount_sat = (input_amount.as_decimal() * Decimal::from(100_000_000))
			.to_u64()
			.ok_or("Invalid input amount")?;

		// Calculate fee
		let fee_rate = self
			.tx
			.fee
			.map(|f| {
				f.as_decimal()
					.to_f64()
					.unwrap_or(10.0) as u64
			})
			.unwrap_or(10); // Default 10 sat/vByte

		let tx_size_vbytes = 148; // Estimated size
		let fee = fee_rate * tx_size_vbytes;

		// Validate fee
		if fee >= input_amount_sat {
			return Err("Fee exceeds input amount".to_string());
		}

		// Create inputs from UTXOs
		let mut inputs = Vec::with_capacity(utxos.len());
		for utxo in utxos {
			let txid = utxo
				.txid
				.parse()
				.map_err(|e| format!("Invalid txid: {}", e))?;

			inputs.push(TxIn {
				previous_output: OutPoint { txid, vout: utxo.vout },
				script_sig: ScriptBuf::new(),
				sequence: Sequence::from_consensus(0xfffffffe), // Enable RBF
				witness: Witness::new(),
			});
		}

		// Create transaction
		let bitcoin_tx = BitcoinTx {
			version: Version::TWO,
			lock_time: LockTime::from_consensus(0),
			input: inputs,
			output: vec![TxOut { value: amount_sat, script_pubkey: to_address.script_pubkey() }],
		};

		// Create PSBT
		Ok(BitcoinPSBT {
			unsigned_tx: bitcoin_tx,
			version: 0,
			xpub: Default::default(),
			proprietary: Default::default(),
			unknown: Default::default(),
			inputs: vec![Default::default(); utxos.len()],
			outputs: vec![Default::default()],
		})
	}

	fn sign(&self, tx: &Self::UnsignedTransaction, private_key: &[u8]) -> Result<Self::SignedTransaction, String> {
		let mut psbt = tx.clone();
		let secp = Secp256k1::new();
		let private_key = PrivateKey::from_slice(private_key, BitcoinNetwork::Bitcoin)
			.map_err(|e| format!("Invalid private key: {}", e))?;

		// Get scriptPubKey from metadata
		// Note: This can be removed if the variants are expanded
		#[allow(irrefutable_let_patterns)]
		let TransactionMetadata::Bitcoin { utxos, .. } = &self.metadata
		else {
			return Err("Invalid metadata for Bitcoin transaction".to_string());
		};

		let sighash_cache = SighashCache::new(&psbt.unsigned_tx);
		for (i, utxo) in utxos
			.iter()
			.enumerate()
		{
			let script_bytes =
				hex::decode(&utxo.script_pubkey).map_err(|e| format!("Invalid hex in scriptPubKey: {}", e))?;
			let prev_output_script = Script::from_bytes(&script_bytes);
			let sighash = sighash_cache
				.legacy_signature_hash(i, prev_output_script, EcdsaSighashType::All as u32)
				.map_err(|e| format!("Sighash error: {}", e))?;
			let message = bitcoin::secp256k1::Message::from_digest_slice(&sighash[..])
				.map_err(|_| "Failed to create message from sighash".to_string())?;
			let signature = secp.sign_ecdsa(&message, &private_key.inner);
			let sig_with_hashtype = {
				let mut sig = signature
					.serialize_der()
					.to_vec();
				sig.push(EcdsaSighashType::All as u8);
				sig
			};
			let pubkey = private_key
				.public_key(&secp)
				.to_bytes();

			// Create the script_sig manually
			let mut script_data = Vec::new();

			// Push signature length and signature
			script_data.push(sig_with_hashtype.len() as u8);
			script_data.extend_from_slice(&sig_with_hashtype);

			// Push pubkey length and pubkey
			script_data.push(pubkey.len() as u8);
			script_data.extend_from_slice(&pubkey);

			// Use the Script constructor that takes a vector
			let script_sig = Script::from_bytes(&script_data);
			psbt.inputs[i].final_script_sig = Some(script_sig.into());
		}

		Ok(psbt)
	}
}
