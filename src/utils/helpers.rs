/// Reset the device by deleting setup files
pub fn reset_device() -> Result<(), String> {
	// Get a reference to the global FS instance
	let fs = crate::FS
		.lock()
		.expect("Failed to lock FS driver");

	// Delete the setup_completed file
	if let Err(e) = fs.delete_file(crate::constants::SETUP_FILE) {
		return Err(format!("Failed to delete setup file: {}", e));
	} else {
		log::info!("Deleted setup file.");
	}

	// Delete the .mnemonic file
	if let Err(e) = fs.delete_file(crate::constants::ENCRYPTED_SEED_FILE) {
		return Err(format!("Failed to delete encrypted key file: {}", e));
	} else {
		log::info!("Deleted encrypted key file.");
	}

	Ok(())
}
