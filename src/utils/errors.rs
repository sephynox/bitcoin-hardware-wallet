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

	#[snafu(display("QR parameter error: {message}"))]
	ParameterError { message: String },

	#[snafu(display("QR code watermark error: {message}"))]
	WatermarkError { message: String },
}

impl From<resvg::usvg::Error> for QrCodeError {
	fn from(error: resvg::usvg::Error) -> Self {
		QrCodeError::ImageError { message: error.to_string() }
	}
}
