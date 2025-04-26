//! QR code detection module
//!
//! This module handles QR code detection and processing.
//! Currently disabled to prevent stack overflow.

use crate::drivers::lcd::TFT;

/// QR detection manager for handling QR code functionality
#[derive(Clone)]
pub struct QrManager;

impl QrManager {
    /// Create a new QR detection manager
    pub fn new() -> Self {
        Self
    }

    /// Placeholder for future QR finder patterns detection
    /// This function is currently disabled to prevent stack overflow
    #[allow(dead_code)]
    pub fn has_finder_patterns(_buffer: *mut u8, _size: u32) -> bool {
        log::warn!("QR detection is currently disabled to prevent stack overflow");
        false // Always return false to prevent QR code detection
    }

    /// Placeholder for future QR code processing
    /// This function is currently disabled to prevent stack overflow
    #[allow(dead_code)]
    pub fn process_qr_code(_buffer: *mut u8, _size: u32) -> Option<String> {
        log::warn!("QR code processing is currently disabled to prevent stack overflow");
        None // Always return None to prevent QR code detection
    }

    /// Display QR code data on the screen
    pub fn display_qr_data(lcd: &TFT, qr_content: &str, screen_width: i32, display_y: i32, camera_height: i32) {
        // Create a background rectangle for better visibility
        let bg_width = 400;
        let bg_height = 100;
        let bg_x = (screen_width - bg_width) / 2;
        let bg_y = display_y + camera_height as i32 + 10;

        // Draw a semi-transparent black background
        lcd.fill_rect(bg_x as i16, bg_y as i16, bg_width as i16, bg_height as i16, 0x0000);

        // Determine what type of QR code we have
        let (title, content) = if qr_content.starts_with("bitcoin:") {
            // BIP21 URI
            ("Bitcoin Payment", qr_content)
        } else if qr_content.starts_with("1") || qr_content.starts_with("3") || qr_content.starts_with("bc1") {
            // Bitcoin address
            ("Bitcoin Address", qr_content)
        } else {
            // Generic QR code
            ("QR Code", qr_content)
        };

        // Display the title
        let title_x = (screen_width / 2) as i16;
        let title_y = bg_y as i16 + 20;
        lcd.draw_string_center(
            title,
            title_x,
            title_y,
            2, // Larger font for title
            0xFFFF, // White text
            0x0000, // Black background
        );

        // Display the content (truncate if too long)
        let max_content_length = 30; // Maximum characters to display
        let display_content = if qr_content.len() > max_content_length {
            // Truncate and add ellipsis
            format!("{}...", &qr_content[0..max_content_length])
        } else {
            qr_content.to_string()
        };

        let content_x = (screen_width / 2) as i16;
        let content_y = title_y + 30; // Below the title
        lcd.draw_string_center(
            &display_content,
            content_x,
            content_y,
            1, // Normal font for content
            0xFFFF, // White text
            0x0000, // Black background
        );

        // If it's a BIP21 URI, try to extract and display the amount
        if qr_content.starts_with("bitcoin:") {
            if let Some(amount_start) = qr_content.find("amount=") {
                let amount_str = &qr_content[amount_start + 7..];
                let amount_end = amount_str.find('&').unwrap_or(amount_str.len());
                let amount = &amount_str[..amount_end];

                let amount_text = format!("Amount: {} BTC", amount);
                let amount_y = content_y + 25; // Below the content

                lcd.draw_string_center(
                    &amount_text,
                    content_x,
                    amount_y,
                    1, // Normal font
                    0xFFFF, // White text
                    0x0000, // Black background
                );
            }
        }
    }
}
