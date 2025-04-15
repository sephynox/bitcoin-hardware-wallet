use snafu::prelude::*;

/// Error type for QR code operations
#[derive(Debug, Snafu)]
#[snafu(visibility(pub))]
pub enum QrCodeError {
	/// Error during QR code generation
	#[snafu(display("QR code generation error: {message}"))]
	GenerationError { message: String },

	/// Error during image processing
	#[snafu(display("QR code image error: {message}"))]
	ImageError { message: String },
}
