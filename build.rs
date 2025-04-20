use slint_build::CompilerConfiguration;

fn main() -> std::io::Result<()> {
	// Set the path to the LVGL configuration file
	println!(
		"cargo:rustc-env=DEP_LV_CONFIG_PATH={}",
		std::env::current_dir()
			.unwrap()
			.join("lv_conf.h")
			.display()
	);

	// Only rerun if Slint UI files change
	println!("cargo:rerun-if-changed=src/ui/*.slint");

	// Set up ESP-IDF environment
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
