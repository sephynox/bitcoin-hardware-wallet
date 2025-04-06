#include "led.h"

// External function declarations
extern "C" {
    void debug_println(uint8_t level, const char *msg);
}

// Function to initialize the flash LED
void init_flash_led()
{
    // Configure the pin as output
    pinMode(FLASH_LED_PIN, OUTPUT);

    // Initialize with LED off
    digitalWrite(FLASH_LED_PIN, LOW);

    debug_println(2, "Flash LED initialized");
}

// Function to turn the flash LED on
void flash_led_on()
{
    digitalWrite(FLASH_LED_PIN, HIGH);
}

// Function to turn the flash LED off
void flash_led_off()
{
    digitalWrite(FLASH_LED_PIN, LOW);
}

// Function to pulse the flash LED
void flash_led_pulse(uint32_t duration_ms)
{
    flash_led_on();
    delay(duration_ms);
    flash_led_off();
}
