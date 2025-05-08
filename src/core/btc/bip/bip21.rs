use alloc::borrow::Cow;
use rust_decimal::Decimal;

use crate::core::btc::utils::validate_bitcoin_address;
use crate::core::errors::{PaymentError, PaymentResult};
use crate::core::payment::{PaymentFields, PaymentURI};
use crate::core::CoinType;

const PAYMENT_SCHEME: CoinType = CoinType::Bitcoin;

/// BitcoinURI struct for creating BIP-21 compliant Bitcoin payment URIs
///
/// BIP-21 defines a URI scheme for making Bitcoin payments.
/// Format: bitcoin:<address>[?amount=<amount>][&label=<label>][&
/// message=<message>][&<key>=<value>]
///
/// See: https://github.com/bitcoin/bips/blob/master/bip-0021.mediawiki
#[derive(Debug, Clone)]
pub struct BitcoinURI<'a> {
	parameters: PaymentFields<'a>,
}

impl BitcoinURI<'_> {
	/// Validate an amount (must be positive)
	fn validate_amount(amount: Decimal) -> PaymentResult<()> {
		if amount.gt(&Decimal::ZERO) && amount.lt(&Decimal::MAX) && amount.scale() <= 8 {
			Ok(())
		} else {
			Err(PaymentError::InvalidPaymentAmount { message: "Invalid amount: must be positive".to_string() })
		}
	}
}

impl<'a> PaymentURI<'a> for BitcoinURI<'a> {
	fn new<T: AsRef<str> + ?Sized>(address: &'a T) -> PaymentResult<Self> {
		let address_ref = Cow::Borrowed(address.as_ref());

		if validate_bitcoin_address(&address_ref).is_err() {
			// Log a warning but still create the URI
			// This allows for future address formats
			log::warn!("Bitcoin address format validation failed: {}", address_ref);
		}

		let parameters = PaymentFields { scheme: PAYMENT_SCHEME, address: address_ref, ..PaymentFields::default() };
		Ok(BitcoinURI { parameters })
	}

	fn get_scheme(&self) -> CoinType {
		PAYMENT_SCHEME
	}

	fn get_fields(&self) -> &PaymentFields {
		&self.parameters
	}

	fn with_amount(&mut self, amount: Decimal) -> PaymentResult<&mut Self> {
		Self::validate_amount(amount)?;

		self.parameters
			.amount = Some(amount);

		Ok(self)
	}

	fn with_label(&mut self, label: &'a str) -> PaymentResult<&mut Self> {
		self.parameters
			.label = Some(Cow::Borrowed(label));

		Ok(self)
	}

	fn with_message(&mut self, message: &'a str) -> PaymentResult<&mut Self> {
		self.parameters
			.message = Some(Cow::Borrowed(message));

		Ok(self)
	}

	fn with_parameter(&mut self, key: &'a str, value: &'a str) -> PaymentResult<&mut Self> {
		self.parameters
			.parameters
			.insert(Cow::Borrowed(key), Cow::Borrowed(value));

		Ok(self)
	}
}
