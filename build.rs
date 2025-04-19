use slint_build::CompilerConfiguration;
use std::env;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

fn convert_bmp(bmp_path: &Path, out_dir: &Path) -> std::io::Result<()> {
	let file_stem = bmp_path
		.file_stem()
		.and_then(|s| s.to_str())
		.ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid file name"))?;
	let dest_path = out_dir.join(format!("{}.rs", file_stem));

	let bmp_data = std::fs::read(bmp_path)?;

	if bmp_data.len() < 54 || &bmp_data[0..2] != b"BM" {
		return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid BMP file format"));
	}

	let data_offset = u32::from_le_bytes(
		bmp_data[10..14]
			.try_into()
			.unwrap(),
	) as usize;
	let width = u32::from_le_bytes(
		bmp_data[18..22]
			.try_into()
			.unwrap(),
	) as u16;
	let height = u32::from_le_bytes(
		bmp_data[22..26]
			.try_into()
			.unwrap(),
	) as u16;
	let bits_per_pixel = u16::from_le_bytes(
		bmp_data[28..30]
			.try_into()
			.unwrap(),
	) as usize;

	if bits_per_pixel != 24 && bits_per_pixel != 32 {
		return Err(std::io::Error::new(
			std::io::ErrorKind::InvalidData,
			format!(
				"Unsupported BMP format: {} bits per pixel. Only 24-bit and 32-bit BMPs are supported",
				bits_per_pixel
			),
		));
	}

	let bytes_per_pixel = bits_per_pixel / 8;
	let row_size = ((width as usize * bits_per_pixel + 31) / 32) * 4;
	let mut pixels = Vec::with_capacity(width as usize * height as usize);

	// Convert to RGB565 format - reading from bottom to top (BMP format)
	for y in (0..height as usize).rev() {
		let row_start = data_offset + (y * row_size);
		for x in 0..width as usize {
			let pixel_offset = row_start + (x * bytes_per_pixel);
			let b = bmp_data[pixel_offset] as u16;
			let g = bmp_data[pixel_offset + 1] as u16;
			let r = bmp_data[pixel_offset + 2] as u16;

			// Convert to RGB565
			let color = ((r & 0xF8) << 8) | ((g & 0xFC) << 3) | (b >> 3);

			// Swap bytes for the display if needed
			#[cfg(feature = "little_endian")]
			let color = ((color & 0xFF) << 8) | ((color >> 8) & 0xFF);

			pixels.push(color);
		}
	}

	let mut file = File::create(&dest_path)?;

	writeln!(file, "#[allow(dead_code)]")?;
	writeln!(file, "use super::Image;")?;
	writeln!(file, "// Auto-generated from {}", bmp_path.display())?;
	writeln!(file, "// Image dimensions: {}x{}", width, height)?;
	writeln!(file, "// Original format: {}-bit BMP", bits_per_pixel)?;

	// Write pixel data
	writeln!(file, "#[link_section = \".progmem.data\"]")?;
	writeln!(file, "static PIXEL_DATA: [u16; {}] = [", pixels.len())?;
	for (i, pixel) in pixels
		.iter()
		.enumerate()
	{
		write!(file, "0x{:04X}", pixel)?;
		if i < pixels.len() - 1 {
			writeln!(file, ",")?;
		}
	}
	writeln!(file, "];")?;

	// Create the Image instance
	writeln!(file, "\npub static {}: Image = Image {{", file_stem.to_uppercase())?;
	writeln!(file, "    width: {},", width)?;
	writeln!(file, "    height: {},", height)?;
	writeln!(file, "    data: &PIXEL_DATA,")?;
	writeln!(file, "}};")?;

	Ok(())
}

fn generate_mod_file(out_dir: &Path, image_names: &[String]) -> std::io::Result<()> {
	let mut file = File::create(out_dir.join("resources_generated.rs"))?;

	writeln!(file, "#[allow(dead_code)]")?;
	writeln!(file, "#[derive(Debug, Clone, Copy)]")?;
	writeln!(file, "pub struct Image {{")?;
	writeln!(file, "    pub width: u16,")?;
	writeln!(file, "    pub height: u16,")?;
	writeln!(file, "    pub data: &'static [u16],")?;
	writeln!(file, "}}")?;

	for name in image_names {
		writeln!(file, "\nmod {} {{", name)?;
		writeln!(file, "    include!(concat!(env!(\"OUT_DIR\"), \"/{}.rs\"));", name)?;
		writeln!(file, "}}")?;
		writeln!(file, "pub use {}::*;", name)?;
	}

	Ok(())
}

fn main() -> std::io::Result<()> {
	// Set the path to the LVGL configuration file
	println!(
		"cargo:rustc-env=DEP_LV_CONFIG_PATH={}",
		std::env::current_dir()
			.unwrap()
			.join("lv_conf.h")
			.display()
	);

	println!("cargo:rerun-if-changed=assets");
	println!("cargo:rerun-if-changed=src/ui/*.slint");

	let out_dir = env::var("OUT_DIR")
		.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, format!("Failed to get OUT_DIR: {}", e)))?;
	let out_dir = Path::new(&out_dir);
	let assets_dir = Path::new("assets/images");

	let mut image_names = Vec::new();

	if !assets_dir.exists() {
		fs::create_dir_all(assets_dir)?;
	}

	if let Ok(entries) = fs::read_dir(assets_dir) {
		for entry in entries.flatten() {
			let path = entry.path();
			if path
				.extension()
				.and_then(|s| s.to_str())
				== Some("bmp")
			{
				println!("cargo:rerun-if-changed={}", path.display());

				if let Some(file_stem) = path
					.file_stem()
					.and_then(|s| s.to_str())
				{
					image_names.push(file_stem.to_string());
					convert_bmp(&path, out_dir)?;
				}
			}
		}
	}

	generate_mod_file(out_dir, &image_names)?;

	embuild::espidf::sysenv::output();

	// Compile Slint UI files
	slint_build::compile_with_config(
		"src/ui/main.slint",
		CompilerConfiguration::new()
			.embed_resources(slint_build::EmbedResourcesKind::EmbedForSoftwareRenderer)
			.with_style("material-dark".into()),
	)
	.unwrap_or_else(|e| {
		panic!("Failed to compile {}: {}", "src/ui/main.slint", e);
	});

	Ok(())
}
