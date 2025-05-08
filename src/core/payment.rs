use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::convert::TryFrom;
use alloc::fmt::Debug;
use alloc::str::FromStr;
use alloc::string::String;

use fluent_uri::component::Scheme;
use fluent_uri::encoding::encoder::{Data, Query};
use fluent_uri::encoding::{EStr, EString};
use fluent_uri::UriRef;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::core::address::Address;
use crate::core::errors::{PaymentError, PaymentResult};
use crate::core::CoinType;
use crate::services::qr::{QrCode, QrCodeResult, ToQrCode};
use crate::utils::errors::QrCodeError;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct PaymentFields<'a> {
	/// The scheme of the payment URI (bitcoin)
	pub scheme: CoinType,
	/// The address to send the payment to
	pub address: Cow<'a, str>,
	/// The amount to send
	#[serde(skip_serializing_if = "Option::is_none")]
	pub amount: Option<Decimal>,
	/// The label for the payment
	#[serde(skip_serializing_if = "Option::is_none")]
	pub label: Option<Cow<'a, str>>,
	/// The message for the payment
	#[serde(skip_serializing_if = "Option::is_none")]
	pub message: Option<Cow<'a, str>>,
	/// Custom parameters for the payment
	#[serde(flatten)]
	pub parameters: BTreeMap<Cow<'a, str>, Cow<'a, str>>,
}

impl TryFrom<&PaymentFields<'_>> for UriRef<String> {
	type Error = PaymentError;

	fn try_from(fields: &PaymentFields) -> PaymentResult<Self> {
		// Create a query string
		let mut query_buf = EString::<Query>::new();
		let mut first = true;

		// Add optional parameters
		if let Some(amount) = fields.amount {
			if !first {
				query_buf.push_estr(EStr::new_or_panic("&"));
			} else {
				first = false;
			}
			query_buf.encode::<Data>("amount");
			query_buf.push_estr(EStr::new_or_panic("="));
			query_buf.encode::<Data>(&amount.to_string());
		}

		if let Some(label) = &fields.label {
			if !first {
				query_buf.push_estr(EStr::new_or_panic("&"));
			} else {
				first = false;
			}
			query_buf.encode::<Data>("label");
			query_buf.push_estr(EStr::new_or_panic("="));
			query_buf.encode::<Data>(label.as_ref());
		}

		if let Some(message) = &fields.message {
			if !first {
				query_buf.push_estr(EStr::new_or_panic("&"));
			} else {
				first = false;
			}
			query_buf.encode::<Data>("message");
			query_buf.push_estr(EStr::new_or_panic("="));
			query_buf.encode::<Data>(message.as_ref());
		}

		// Add custom parameters
		for (key, value) in &fields.parameters {
			if !first {
				query_buf.push_estr(EStr::new_or_panic("&"));
			} else {
				first = false;
			}
			query_buf.encode::<Data>(key.as_ref());
			query_buf.push_estr(EStr::new_or_panic("="));
			query_buf.encode::<Data>(value.as_ref());
		}

		// Start with a basic URI with scheme and authority
		let uri = UriRef::builder()
			.scheme(Scheme::new_or_panic(
				fields
					.scheme
					.as_ref(),
			))
			.path(EStr::new_or_panic(&fields.address))
			.query(&query_buf)
			.build();

		Ok(uri?)
	}
}

impl<'a> FromStr for PaymentFields<'a> {
	type Err = PaymentError;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		// First, check if it's a valid address
		if let Ok(addr) = Address::from_str(s) {
			return Ok(PaymentFields {
				scheme: addr.coin_type,
				address: Cow::Owned(addr.address),
				..Default::default()
			});
		}

		// Next, try to parse as JSON
		if s.trim()
			.starts_with('{')
		{
			if let Ok(fields) = serde_json::from_str::<PaymentFields>(s) {
				return Ok(fields);
			}
		}

		// Finally, try to parse as URI
		if let Ok(uri) = fluent_uri::Uri::parse(s) {
			let scheme = uri.scheme();
			let coin_type = CoinType::from_str(scheme.as_str()).unwrap_or(CoinType::Bitcoin);
			let path = uri
				.path()
				.as_str();
			let address = Cow::Owned(path.into());
			let mut fields = PaymentFields { scheme: coin_type, address, ..Default::default() };

			// Parse query parameters
			if let Some(query) = uri.query() {
				let query_str = query.as_str();
				// Manual parsing of query parameters
				for pair in query_str.split('&') {
					if let Some(idx) = pair.find('=') {
						let key = &pair[0..idx];
						let value = &pair[idx + 1..];

						match key {
							"amount" => {
								if let Ok(amount) = Decimal::from_str(value) {
									fields.amount = Some(amount);
								}
							}
							"label" => fields.label = Some(Cow::Owned(value.into())),
							"message" => fields.message = Some(Cow::Owned(value.into())),
							_ => {
								fields
									.parameters
									.insert(Cow::Owned(key.into()), Cow::Owned(value.into()));
							}
						}
					}
				}
			}

			return Ok(fields);
		}

		Err(PaymentError::InvalidPaymentURI { message: "Could not parse as address, JSON, or URI".to_string() })
	}
}

/// Payment URI trait for cryptocurrency payment URIs
///
/// This trait defines a standard interface for creating payment URIs
/// across different cryptocurrency networks.
pub trait PaymentURI<'a>: Send + Sync + ToQrCode {
	/// Create a new payment URI with the given address
	fn new<T: AsRef<str> + ?Sized>(address: &'a T) -> PaymentResult<Self>
	where
		Self: Sized;

	/// Get the scheme of the payment URI
	fn get_scheme(&self) -> CoinType;

	/// Get fields from the payment URI
	fn get_fields(&self) -> &PaymentFields;

	/// Add an amount to the payment URI
	fn with_amount(&mut self, amount: Decimal) -> PaymentResult<&mut Self>
	where
		Self: Sized;

	/// Add a label to the payment URI
	fn with_label(&mut self, label: &'a str) -> PaymentResult<&mut Self>
	where
		Self: Sized;

	/// Add a message to the payment URI
	fn with_message(&mut self, message: &'a str) -> PaymentResult<&mut Self>
	where
		Self: Sized;

	/// Add a custom parameter to the payment URI
	fn with_parameter(&mut self, key: &'a str, value: &'a str) -> PaymentResult<&mut Self>
	where
		Self: Sized;

	/// Build the payment URI string
	fn build(&self) -> PaymentResult<String> {
		let uri = UriRef::try_from(self.get_fields())?;
		Ok(uri.to_string())
	}
}

/// Trait for converting types to PaymentURI
pub trait ToPaymentURI<'a> {
	/// Convert the type to a PaymentURI
	fn to_payment_uri(&'a self) -> PaymentResult<Box<dyn PaymentURI<'a> + 'a>>;
}

// Blanket implementation of ToQrCode for all types that implement PaymentURI
impl<'a, T: PaymentURI<'a>> ToQrCode for T {
	fn to_qr_code(&self, size: usize) -> QrCodeResult<QrCode> {
		let uri_string = self
			.build()
			.map_err(|e| QrCodeError::ParameterError { message: e.to_string() })?;

		let qr_code = QrCode::new(&uri_string)?.with_size(size);
		Ok(qr_code)
	}
}
