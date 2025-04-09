#include "led.h"
#include <driver/gpio.h>
#include <driver/uart.h>

// Function to initialize the flash LED
void init_flash_led()
{
    // Reset the GPIO pin first
    gpio_reset_pin((gpio_num_t)FLASH_LED_PIN);

    // Configure the pin as output
    gpio_set_direction((gpio_num_t)FLASH_LED_PIN, GPIO_MODE_OUTPUT);

    // Initialize with LED off
    flash_led_off();
}

// Function to turn the flash LED on
void flash_led_on()
{
    // Simply set the GPIO pin high
    gpio_set_level((gpio_num_t)FLASH_LED_PIN, 1);
}

// Function to turn the flash LED off
void flash_led_off()
{
    // Simply set the GPIO pin low
    gpio_set_level((gpio_num_t)FLASH_LED_PIN, 0);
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
}
