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
    debug_println(2, "Initializing touch screen using LGFX...");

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

    debug_println(2, "Touch screen initialized and calibrated");
}

// Static variables to track touch state are declared above

// Check if touch has signal
bool touch_has_signal()
{
    // Check if the touch screen is currently being touched
    int x, y;
    bool touched = lcd.getTouch(&x, &y);

    if (touched)
    {
        // Update last touch coordinates
        touch_last_x = x;
        touch_last_y = y;
        // Update touch state
        was_touched = true;
        last_touch_time = millis();
    }

    return touched || (was_touched && (millis() - last_touch_time < 100));
}

// Check if screen is touched
bool touch_touched()
{
    // Check if the touch screen is currently being touched
    int x, y;
    bool touched = lcd.getTouch(&x, &y);

    if (touched)
    {
        // Update last touch coordinates
        touch_last_x = x;
        touch_last_y = y;
        // Update touch state
        was_touched = true;
        last_touch_time = millis();
        return true;
    }

    return false;
}

// Check if touch is released
bool touch_released()
{
    // Check if the touch was previously detected but is now released
    int x, y;
    bool currently_touched = lcd.getTouch(&x, &y);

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
    // Draw button background
    lcd.fillRoundRect(x, y, w, h, 10, color);

    // Draw button border
    lcd.drawRoundRect(x, y, w, h, 10, TFT_WHITE);

    // Calculate text position for centering
    int textWidth = strlen(label) * 12; // Approximate width based on font size
    int textX = x + (w - textWidth) / 2;
    int textY = y + (h - 16) / 2; // Assuming 16 is the height of the text

    // Draw button label
    lcd.setTextColor(text_color);
    lcd.setTextSize(2);
    lcd.setCursor(textX, textY);
    lcd.print(label);

    return true;
}

// Check if a button is pressed
extern "C" bool touch_is_button_pressed(int x, int y, int w, int h, int touch_x, int touch_y)
{
    return (touch_x >= x && touch_x <= x + w && touch_y >= y && touch_y <= y + h);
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
    bool touched = lcd.getTouch(x, y);

    if (touched)
    {
        // Update last touch coordinates
        touch_last_x = *x;
        touch_last_y = *y;
        // Update touch state
        was_touched = true;
        last_touch_time = millis();

        // Debug touch coordinates
        char msg[100];
        sprintf(msg, "Touch detected at X: %d, Y: %d", *x, *y);
        debug_println(3, msg);
    }

    return touched;
}

// Get multiple touch points
int touch_get_points(int *x_array, int *y_array, int max_points)
{
    // LGFX doesn't support multi-touch directly
    // We'll just return the single touch point if touched
    int x, y;
    bool touched = lcd.getTouch(&x, &y);

    if (touched)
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

        // Debug touch coordinates
        char msg[100];
        sprintf(msg, "Touch point detected at X: %d, Y: %d", x, y);
        debug_println(3, msg);

        return 1;
    }

    return 0;
}