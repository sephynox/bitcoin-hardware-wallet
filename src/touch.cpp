#include "touch.h"
#include "lcd.h"
#include <Arduino.h>
#include <LovyanGFX.hpp>

// Screen dimensions from lcd.h
#ifndef screenWidth
#define screenWidth 800
#endif

#ifndef screenHeight
#define screenHeight 480
#endif

// External function declarations
extern "C"
{
    void debug_println(uint8_t level, const char *msg);
}

// Global variables
int touch_last_x = 0, touch_last_y = 0;

// Static variables to track touch state
static bool was_touched = false;
static uint32_t last_touch_time = 0;

// Static flag to track if touch detection is in progress
static bool touch_in_progress = false;

// Initialize touch screen
void touch_init()
{
    debug_println(2, "Initializing touch screen...");

    // Reset touch state
    touch_last_x = 0;
    touch_last_y = 0;
    was_touched = false;
    last_touch_time = 0;

    // Clear any pending touch events and initialize the touch controller
    int x, y;

    // First, read a few times to make sure the touch controller is initialized
    for (int i = 0; i < 5; i++)
    {
        lcd.getTouch(&x, &y);
        delay(10);
    }

    // Then clear any pending touch events
    while (lcd.getTouch(&x, &y))
    {
        delay(10); // Small delay to allow touch controller to update
    }

    // Finally, wait a moment to ensure the touch controller is ready
    delay(100);

    debug_println(2, "Touch screen initialized successfully");
}

// Static variables to track touch state are declared above

// Check if touch has signal
bool touch_has_signal()
{
    // Set the touch in progress flag to prevent drawing operations
    touch_in_progress = true;

    // Check if the touch screen is currently being touched
    int x = 0, y = 0;
    bool touched = false;

    // Disable interrupts during touch reading to prevent display corruption
    noInterrupts();
    touched = lcd.getTouch(&x, &y);
    interrupts();

    if (touched && x >= 0 && y >= 0 && x < lcd.width() && y < lcd.height())
    {
        // Update last touch coordinates only if they're within screen bounds
        touch_last_x = x;
        touch_last_y = y;
        // Update touch state
        was_touched = true;
        last_touch_time = millis();
    }
    else if (touched)
    {
        // Touch detected but coordinates are out of bounds
        touched = false;
    }

    // Clear the touch in progress flag
    touch_in_progress = false;

    // Return true if we have a valid touch or if we had a recent touch
    return touched || (was_touched && (millis() - last_touch_time < 100));
}

// Check if screen is touched
bool touch_touched()
{
    // Check if the touch screen is currently being touched
    int x, y;
    bool touched = false;

    // Disable interrupts during touch reading to prevent display corruption
    noInterrupts();
    touched = lcd.getTouch(&x, &y);
    interrupts();

    // Only consider touches that are well within the screen bounds
    if (touched && x >= 10 && y >= 10 && x < lcd.width() - 10 && y < lcd.height() - 10)
    {
        // Update last touch coordinates only if they're within screen bounds
        touch_last_x = x;
        touch_last_y = y;
        // Update touch state
        was_touched = true;
        last_touch_time = millis();

        // No debug output to avoid text appearing on screen

        return true;
    }
    else if (touched)
    {
        // Touch detected but coordinates are out of bounds
        return false;
    }

    return false;
}

// Check if touch is released
bool touch_released()
{
    // Check if the touch was previously detected but is now released
    int x = 0, y = 0;
    bool currently_touched = false;

    // Disable interrupts during touch reading to prevent display corruption
    noInterrupts();
    currently_touched = lcd.getTouch(&x, &y);
    interrupts();

    // Only consider valid touch coordinates
    if (currently_touched && (x < 0 || y < 0 || x >= lcd.width() || y >= lcd.height()))
    {
        currently_touched = false;
    }

    if (was_touched && !currently_touched)
    {
        // Touch was released
        was_touched = false;
        return true;
    }

    if (currently_touched)
    {
        // Update last touch coordinates
        touch_last_x = x;
        touch_last_y = y;
        // Update touch state
        was_touched = true;
        last_touch_time = millis();
    }

    return false;
}

// Check if a button is pressed
extern "C" bool touch_is_button_pressed(int x, int y, int w, int h, int touch_x, int touch_y)
{
    // Apply calibration offsets to compensate for touch misalignment
    // Adjust these values based on testing
    int offset_x = 25; // Positive value shifts touch detection right
    int offset_y = 25; // Positive value shifts touch detection up

    // Apply the offsets to the touch coordinates
    int adjusted_touch_x = touch_x + offset_x;
    int adjusted_touch_y = touch_y + offset_y;

    // Reduce the touch area to 2/3 the size of the button
    // Calculate the center of the button
    int center_x = x + w / 2;
    int center_y = y + h / 2;

    // Calculate the reduced dimensions (5/6 of original)
    int reduced_w = w * 5 / 6;
    int reduced_h = h * 5 / 6;

    // Calculate the top-left corner of the reduced area
    int reduced_x = center_x - reduced_w / 2;
    int reduced_y = center_y - reduced_h / 2;

    // Check if the adjusted touch point is within the reduced area
    bool is_pressed = (adjusted_touch_x >= reduced_x &&
                       adjusted_touch_x <= reduced_x + reduced_w &&
                       adjusted_touch_y >= reduced_y &&
                       adjusted_touch_y <= reduced_y + reduced_h);

    return is_pressed;
}

// Get last touch X coordinate
extern "C" int touch_get_last_x()
{
    return touch_last_x;
}

// Get last touch Y coordinate
extern "C" int touch_get_last_y()
{
    return touch_last_y;
}

// Check if touch is currently in progress
extern "C" bool touch_is_in_progress()
{
    return touch_in_progress;
}

// Get touch with coordinates
bool touch_get_point(int *x, int *y)
{
    // Set the touch in progress flag to prevent drawing operations
    touch_in_progress = true;

    // Check if the touch screen is currently being touched
    bool touched = false;
    int temp_x = 0, temp_y = 0;

    // Disable interrupts during touch reading to prevent display corruption
    noInterrupts();
    touched = lcd.getTouch(&temp_x, &temp_y);
    interrupts();

    // Only consider touches that are well within the screen bounds
    if (touched && temp_x >= 10 && temp_y >= 10 && temp_x < lcd.width() - 10 && temp_y < lcd.height() - 10)
    {
        // Update output parameters only if coordinates are valid
        *x = temp_x;
        *y = temp_y;

        // Update last touch coordinates
        touch_last_x = temp_x;
        touch_last_y = temp_y;

        // Update touch state
        was_touched = true;
        last_touch_time = millis();

        // No debug output to avoid text appearing on screen

        // Clear the touch in progress flag
        touch_in_progress = false;
        return true;
    }
    else if (touched)
    {
        // Touch detected but coordinates are out of bounds
        touch_in_progress = false;
        return false;
    }

    // Clear the touch in progress flag
    touch_in_progress = false;

    return false;
}

// Get multiple touch points
int touch_get_points(int *x_array, int *y_array, int max_points)
{
    // LGFX doesn't support multi-touch directly
    // We'll just return the single touch point if touched
    int x = 0, y = 0;
    bool touched = false;

    // Disable interrupts during touch reading to prevent display corruption
    noInterrupts();
    touched = lcd.getTouch(&x, &y);
    interrupts();

    // Only consider touches that are well within the screen bounds
    if (touched && x >= 10 && y >= 10 && x < lcd.width() - 10 && y < lcd.height() - 10)
    {
        // Update last touch coordinates
        touch_last_x = x;
        touch_last_y = y;

        // Update touch state
        was_touched = true;
        last_touch_time = millis();

        // Store touch point in arrays
        x_array[0] = x;
        y_array[0] = y;

        // No debug output to avoid text appearing on screen

        return 1;
    }

    return 0;
}