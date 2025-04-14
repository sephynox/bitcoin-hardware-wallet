use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

/// Convert a raw QR code buffer to a Slint image
///
/// # Arguments
/// * `buffer` - The QR code buffer
/// * `size` - The size of the QR code image in pixels
///
/// # Returns
/// * `Image` - The Slint image
pub fn slint_buffer_to_image(buffer: &[u8], size: usize) -> Image {
	Image::from_rgba8(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
		buffer,
		size as u32,
		size as u32,
	))
}
