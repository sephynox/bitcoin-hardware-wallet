use image::DynamicImage;

/// Colorize an image with a specific color
///
/// # Arguments
/// * `image` - The image to colorize
/// * `color` - The RGB color to apply (r, g, b)
///
/// # Returns
/// * `DynamicImage` - The colorized image
pub fn colorize_image(
	image: &DynamicImage,
	color: (u8, u8, u8),
) -> DynamicImage {
	let mut colored_img = image.to_rgba8();

	// Apply the color to non-transparent pixels
	for pixel in colored_img.pixels_mut() {
		if pixel[3] > 0 {
			pixel[0] = color.0; // R
			pixel[1] = color.1; // G
			pixel[2] = color.2; // B
			pixel[3] = 255; // Full opacity
		}
	}

	DynamicImage::ImageRgba8(colored_img)
}
