/// Reset the device by deleting setup files
pub fn reset_device() -> Result<(), String> {
	// Delete the setup_completed file
	{
		let fs = crate::FS
			.lock()
			.expect("Failed to lock FS driver");
		if let Err(e) = fs.delete_file(crate::constants::SETUP_FILE) {
			return Err(format!("Failed to delete setup file: {}", e));
		} else {
			log::info!("Deleted setup file.");
		}
	}

	// Delete the .mnemonic file
	{
		let fs = crate::FS
			.lock()
			.expect("Failed to lock FS driver");
		if let Err(e) = fs.delete_file(crate::constants::ENCRYPTED_SEED_FILE) {
			return Err(format!("Failed to delete encrypted key file: {}", e));
		} else {
			log::info!("Deleted encrypted key file.");
		}
	}

	Ok(())
}
