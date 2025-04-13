use crate::drivers::sd_card::SDCard;

/// Reset the device by deleting setup files
pub fn reset_device() -> Result<(), String> {
	// Delete the setup_completed file
	if let Err(e) = SDCard::delete_file(crate::constants::SETUP_FILE) {
		return Err(e);
	} else {
		log::info!("Deleted setup file.");
	}

	// Delete the .mnemonic file
	if let Err(e) = SDCard::delete_file(crate::constants::ENCRYPTED_SEED_FILE) {
		return Err(e);
	} else {
		log::info!("Deleted encrypted key file.");
	}

	Ok(())
}
