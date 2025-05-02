use snafu::prelude::*;

/// Error type for driver operations
#[derive(Debug, Snafu)]
#[snafu(visibility(pub))]
pub enum DriverError {
	#[snafu(display("IO error: {message}"))]
	IOError { message: String },

	#[snafu(display("Device Unavailable: {message}"))]
	DeviceUnavailable { message: String },

	#[snafu(display("Device Busy: {message}"))]
	DeviceBusy { message: String },
}

/// Result type that uses the DriverError type
pub type DriverResult<T = ()> = Result<T, DriverError>;
