use snafu::prelude::*;

use crate::drivers::errors::DriverError;

/// Error type for the setup wizard
#[derive(Debug, Snafu)]
#[snafu(visibility(pub))]
pub enum SetupWizardError {
	#[snafu(display("IO error: {message}"))]
	IOError { message: String },
}

/// Result type that uses the SetupWizardError type
pub type SetupWizardResult<T = ()> = Result<T, SetupWizardError>;

impl From<DriverError> for SetupWizardError {
	fn from(error: DriverError) -> Self {
		SetupWizardError::IOError { message: error.to_string() }
	}
}
