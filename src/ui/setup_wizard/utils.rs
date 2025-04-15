use crate::FS;

/// Determine if the user has completed the setup process
pub fn is_setup_complete() -> bool {
	// First, log that we're checking for the setup file
	log::debug!("Checking if setup is complete...");

	// Get a reference to the global FS instance
	let fs = FS
		.lock()
		.expect("Failed to lock FS driver");

	// Check if the .setup_completed file exists
	let setup_complete = fs.file_exists(crate::constants::SETUP_FILE);

	// Log the result
	if setup_complete {
		log::debug!("Setup is complete.");
	} else {
		log::debug!("Setup is not complete. File not found.");
	}

	setup_complete
}

/// Mark the setup process as complete
pub fn set_setup_complete() -> Result<(), String> {
	// Create the setup file using the unified filesystem driver
	log::debug!("Marking setup as complete");

	// Get a reference to the global FS instance
	let fs = FS
		.lock()
		.expect("Failed to lock FS driver");

	// Write the setup file
	fs.write_file(crate::constants::SETUP_FILE, "1".as_bytes())
}

/// Save the encrypted seed to file
pub fn save_encrypted_seed(encrypted_seed: String) -> Result<(), String> {
	// Get a reference to the global FS instance
	let fs = FS
		.lock()
		.expect("Failed to lock FS driver");

	// Write the encrypted seed to file
	fs.write_file(crate::constants::ENCRYPTED_SEED_FILE, encrypted_seed.as_bytes())
}
