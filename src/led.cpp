#include "led.h"
#include <driver/gpio.h>
#include <driver/uart.h>

// External function declarations
extern "C"
{
    void debug_println(uint8_t level, const char *msg);
}

// Function to initialize the flash LED
void init_flash_led()
{
    debug_println(2, "Configuring LED for use with GPIO...");

    // Reset the GPIO pin first
    gpio_reset_pin((gpio_num_t)FLASH_LED_PIN);

    // Configure the pin as output
    gpio_set_direction((gpio_num_t)FLASH_LED_PIN, GPIO_MODE_OUTPUT);

    // Initialize with LED off
    flash_led_off();

    debug_println(2, "Flash LED initialized using GPIO");
}

// Function to turn the flash LED on
void flash_led_on()
{
    // Simply set the GPIO pin high
    gpio_set_level((gpio_num_t)FLASH_LED_PIN, 1);
    debug_println(3, "LED turned ON");
}

// Function to turn the flash LED off
void flash_led_off()
{
    // Simply set the GPIO pin low
    gpio_set_level((gpio_num_t)FLASH_LED_PIN, 0);
    debug_println(3, "LED turned OFF");
}

// Function to pulse the flash LED
void flash_led_pulse(uint32_t duration_ms)
{
    // Turn on the LED
    flash_led_on();

    // Wait for the specified duration
    delay(duration_ms);

    // Turn off the LED
    flash_led_off();
}

// Function to cleanup LED resources
void cleanup_flash_led()
{
    // Turn off the LED
    flash_led_off();

    // Reset the GPIO pin
    gpio_reset_pin((gpio_num_t)FLASH_LED_PIN);

    debug_println(2, "Flash LED resources cleaned up");
}
