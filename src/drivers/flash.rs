/// Flash LED driver module
/// 
/// This module provides a safe Rust interface to the flash LED hardware.

extern "C" {
    // Flash LED functions
    fn setup_flash();
    fn flash_on();
    fn flash_off();
    fn flash_pulse(duration_ms: u32);
    
    // Utilities
    fn delay_ms(ms: u32);
}

/// Safe wrapper for Flash LED functionality
pub struct FlashLED;

impl FlashLED {
    /// Creates a new FlashLED instance and initializes the flash LED
    pub fn new() -> Self {
        unsafe {
            setup_flash();
        }

        FlashLED
    }

    /// Turns on the flash LED
    pub fn turn_on(&self) {
        unsafe {
            flash_on();
        }
    }

    /// Turns off the flash LED
    pub fn turn_off(&self) {
        unsafe {
            flash_off();
        }
    }

    /// Pulses the flash LED for the specified duration
    pub fn pulse(&self, duration_ms: u32) {
        unsafe {
            flash_pulse(duration_ms);
        }
    }

    /// Runs a test of the flash LED functionality
    pub fn test_flash(&self) {
        log::info!("Testing flash LED...");
        log::debug!("Turning on LED...");

        // Turn on the LED
        self.turn_on();

        log::debug!("LED turned on");

        // Wait for a moment
        unsafe {
            delay_ms(1000);
        }

        log::debug!("Turning off LED...");

        // Turn off the LED
        self.turn_off();

        // Wait for a moment
        unsafe {
            delay_ms(1000);
        }

        log::debug!("LED turned off");
        log::debug!("Pulsing LED...");

        // Pulse the LED
        self.pulse(1000);

        log::debug!("LED pulse complete");
        log::info!("Flash LED test complete");
    }
}
