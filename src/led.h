#ifndef LED_H
#define LED_H

#include <Arduino.h>
// Tested Pins 2, 5, 4, 6
//  Define pins
#define FLASH_LED_PIN 44

// Function declarations
void init_flash_led();
void flash_led_on();
void flash_led_off();
void flash_led_pulse(uint32_t duration_ms);
void cleanup_flash_led();

#endif // LED_H
