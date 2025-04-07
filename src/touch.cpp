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

// Draw a button on the screen
extern "C" bool touch_draw_button(int x, int y, int w, int h, const char *label, unsigned long color, unsigned long text_color)
{
    lcd.beginTransaction();

    // Draw button background
    lcd.fillRoundRect(x, y, w, h, 10, color);
    // Draw button border
    lcd.drawRoundRect(x, y, w, h, 10, TFT_WHITE);

    // Calculate text position for centering
    int textWidth = strlen(label) * 12; // Approximate width based on font size
    int textX = x + (w - textWidth) / 2;
    int textY = y + (h - 16) / 2; // Assuming 16 is the height of the text

    // Draw button label with explicit settings
    lcd.setTextColor(text_color);
    lcd.setTextSize(2);
    lcd.setCursor(textX, textY);
    lcd.print(label);

    lcd.setTextColor(TFT_WHITE);
    lcd.setTextSize(1);
    lcd.setCursor(0, 0);

    lcd.endTransaction();

    return true;
}

// Check if a button is pressed
extern "C" bool touch_is_button_pressed(int x, int y, int w, int h, int touch_x, int touch_y)
{
    // Check if touch coordinates are within button bounds
    // Add a small margin to make it more strict
    bool is_pressed = (touch_x >= x + 5 && touch_x <= x + w - 5 && touch_y >= y + 5 && touch_y <= y + h - 5);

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

// Get touch with coordinates
bool touch_get_point(int *x, int *y)
{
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

        return true;
    }
    else if (touched)
    {
        // Touch detected but coordinates are out of bounds
        return false;
    }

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