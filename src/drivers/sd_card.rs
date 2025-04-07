// SD Card driver module
//
// This module provides a safe Rust interface to the SD card hardware.

extern "C" {
    // SD card functions
    fn setup_sd_card() -> bool;
    fn sd_card_open_file(filename: *const u8, len: u8) -> bool;
    fn sd_card_read_bytes(buffer: *mut u8, len: usize) -> bool;
    fn sd_card_close_file();
}

/// Safe wrapper for SD Card functionality
pub struct SDCard;

impl SDCard {
    /// Creates a new SDCard instance and initializes the SD card
    pub fn new() -> Self {
        unsafe {
            setup_sd_card();
        }

        SDCard
    }

    /// Opens a file on the SD card for reading
    pub fn open_file(filename: &str) -> bool {
        unsafe { sd_card_open_file(filename.as_ptr(), filename.len() as u8) }
    }

    /// Reads bytes from the currently opened file into the provided buffer
    pub fn read_bytes(buffer: &mut [u8]) -> bool {
        unsafe { sd_card_read_bytes(buffer.as_mut_ptr(), buffer.len()) }
    }

    /// Closes the currently opened file
    pub fn close_file() {
        unsafe {
            sd_card_close_file();
        }
    }
}
