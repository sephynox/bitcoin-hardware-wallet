use crate::drivers;

/// Determine if the user has completed the setup process
pub fn is_setup_complete() -> bool {
	// First, log that we're checking for the setup file
	log::debug!("Checking if setup is complete...");

	// Check if the .setup_completed file exists
	let setup_complete =
		drivers::sd_card::SDCard::file_exists("/.setup_completed");

	// Log the result
	if setup_complete {
		log::debug!("Setup is complete. Found .setup_completed file.");
	} else {
		log::debug!("Setup is not complete. .setup_completed file not found.");
	}

	setup_complete
}

/// Mark the setup process as complete
pub fn set_setup_complete() -> Result<(), String> {
	// Create the setup file on the SD card
	log::debug!("Marking setup as complete");

	let result = drivers::sd_card::SDCard::write_file(
		crate::constants::SETUP_FILE,
		"1".as_bytes(),
	);

	if result {
		Ok(())
	} else {
		Err("Failed to mark setup as complete".to_string())
	}
}
