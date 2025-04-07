pub fn test_touch(&self) {
    // Disable the watchdog timer
    unsafe {
        disable_watchdog_timer();

        // Also disable the watchdog timer for the current task
        esp_twdt_reset();
        esp_twdt_delete(0 as *mut c_void);

        // Disable debug output to LCD during the touch test
        set_debug_to_lcd(false);
    }

    // Now safe to log since we've disabled debug output to LCD
    log::info!("Testing touch screen...");

    // Reset the LCD state completely
    unsafe {
        // End any ongoing LCD operations
        lcd_end_write();

        // Clear the screen again to ensure a clean state
        lcd_start_write();
        lcd_fill_screen(0x0000);
        lcd_end_write();

        // Reset text settings to default values
        lcd_set_text_color(0xFFFF); // White
        lcd_set_text_size(1);
        lcd_set_cursor(0, 0);

        // Small delay to ensure the display is stable
        delay_ms(50);
    }

    // Draw a button in the center of the screen
    let button_width = 200;
    let button_height = 80;
    
    // Get the actual screen dimensions
    let screen_width;
    let screen_height;
    unsafe {
        // Call the LCD functions to get the screen dimensions
        screen_width = lcd_get_width();
        screen_height = lcd_get_height();
    }
    
    // Calculate button position to center it on the screen
    let button_x = (screen_width as i32 - button_width) / 2;
    let button_y = (screen_height as i32 - button_height) / 2;
    
    // Log the screen dimensions and button position for debugging
    log::debug!("Screen dimensions: {}x{}", screen_width, screen_height);
    log::debug!("Button position: ({}, {})", button_x, button_y);

    // Draw the button
    unsafe {
        // Completely disable touch interrupts before drawing
        lcd_start_write();

        // Clear the entire screen again
        lcd_fill_screen(0x0000);

        // Redraw the instructions
        lcd_set_text_color(0xFFFF); // White
        lcd_set_text_size(2);
        lcd_set_cursor(50, 50);
        lcd_print_text(b"Touch Test\0".as_ptr());
        lcd_set_cursor(50, 80);
        lcd_print_text(b"Please tap the button below:\0".as_ptr());
    }
    
    // Now draw the button
    unsafe {
        lcd_start_write();
    }
    
    self.draw_button(
        button_x,
        button_y,
        button_width,
        button_height,
        "Tap Me!",
        0x001F,
        0xFFFF,
    ); // Blue button with white text
    
    unsafe {
        // Re-enable touch after drawing
        lcd_end_write();
        // Small delay to ensure the display is stable
        delay_ms(50);
    }

    // Variables to track test state
    let mut test_passed = false;
    let mut test_completed = false;
    let start_time = unsafe { millis() };
    let timeout = 10000; // 10 seconds timeout - shorter to avoid watchdog issues

    // Main test loop
    while !test_completed {
        // Check for touch
        if self.has_signal() {
            // The touched() method now includes debounce logic
            if let Some((touch_x, touch_y)) = self.touched() {
                // Check if button is pressed
                let button_pressed = self.is_button_pressed(
                    button_x,
                    button_y,
                    button_width,
                    button_height,
                    touch_x,
                    touch_y,
                );

                log::debug!("RUST Button pressed: {}", button_pressed);

                if button_pressed {
                    // Button is pressed, change its color
                    unsafe {
                        lcd_start_write();

                        // Clear the screen first
                        lcd_fill_screen(0x0000);

                        // Draw a message indicating the button was pressed
                        lcd_set_text_color(0xFFFF); // White
                        lcd_set_text_size(2);
                        lcd_set_cursor(50, 50);
                        lcd_print_text(b"Button Pressed!\0".as_ptr());
                        lcd_set_cursor(50, 80);
                        lcd_print_text(b"Processing...\0".as_ptr());

                        // Re-enable touch after drawing
                        lcd_end_write();

                        // Wait a moment to show the pressed state
                        for _ in 0..2 {
                            delay_ms(100);
                        }
                    }

                    // Test passed and completed
                    test_passed = true;
                    test_completed = true;
                }
            }
        }
        
        // Small delay to prevent CPU hogging
        unsafe {
            delay_ms(10);
        }

        // Check if we've timed out
        if unsafe { millis() } - start_time >= timeout {
            test_completed = true;
        }
    }

    // Display test result
    unsafe {
        // Completely disable touch interrupts before drawing
        lcd_start_write();
        
        lcd_fill_screen(0x0000); // Black
        lcd_set_text_color(0xFFFF); // White
        lcd_set_text_size(2);
        lcd_set_cursor(50, 50);

        if test_passed {
            lcd_print_text(b"Touch Test PASSED!\0".as_ptr());
            lcd_set_cursor(50, 80);
            lcd_print_text(b"Touch screen is working correctly.\0".as_ptr());
            log::info!("Touch test passed successfully");
        } else {
            lcd_print_text(b"Touch Test FAILED!\0".as_ptr());
            lcd_set_cursor(50, 80);
            lcd_print_text(b"No touch detected within timeout period.\0".as_ptr());
            log::warn!("Touch test failed - no touch detected");
        }
        
        // Re-enable touch after drawing
        lcd_end_write();
    }

    // Wait for a moment before returning
    unsafe {
        for _ in 0..10 {
            delay_ms(100);
        }
    }
}
