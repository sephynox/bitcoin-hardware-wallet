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

/// Mark the setup process as complete or incomplete
pub fn set_setup_complete(complete: bool) {
	if complete {
		// Create the setup file on the SD card
		log::debug!("Marking setup as complete");
		let content = "Setup complete";
		drivers::sd_card::SDCard::write_file(
			"/.setup_completed",
			content.as_bytes(),
		);
	} else {
		// Remove the setup file from the SD card
		log::debug!("Marking setup as incomplete");
		drivers::sd_card::SDCard::remove_file("/.setup_completed");
	}
}
