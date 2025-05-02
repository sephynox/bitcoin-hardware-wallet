#include "libtropic_hal.h"
#include "spi.h"
#include "delay.h"
#include <Arduino.h>

// Local variables
static bool lt_hal_initialized = false;
static int lt_hal_cs_pin = -1;
static int lt_hal_gpo_pin = -1;

// Current state of the GPO pin for diagnostic purposes only
static bool lt_hal_gpo_state = false;

extern "C"
{
	void debug_println(uint8_t level, const char *msg);
}

bool lt_hal_init(int cs_pin, int gpo_pin)
{
	if (lt_hal_initialized)
	{
		lt_hal_log(0, "HAL already initialized");
		return true;
	}

	// Store pin assignments
	lt_hal_cs_pin = cs_pin;
	lt_hal_gpo_pin = gpo_pin;

	// Configure CS pin as output
	pinMode(lt_hal_cs_pin, OUTPUT);
	digitalWrite(lt_hal_cs_pin, HIGH);

	// Configure GPO pin as input if provided, but make it optional
	// NOTE: Based on STM32 reference implementation, GPO pin is not used
	if (lt_hal_gpo_pin >= 0)
	{
		// Configure GPIO as simple input without interrupts
		gpio_config_t io_conf = {};
		io_conf.intr_type = GPIO_INTR_DISABLE; // No interrupts needed
		io_conf.mode = GPIO_MODE_INPUT;
		io_conf.pin_bit_mask = (1ULL << lt_hal_gpo_pin);
		io_conf.pull_down_en = GPIO_PULLDOWN_DISABLE;
		io_conf.pull_up_en = GPIO_PULLUP_DISABLE;

		gpio_config(&io_conf);

		// Read initial state for diagnostic purposes only
		lt_hal_gpo_state = (gpio_get_level((gpio_num_t)lt_hal_gpo_pin) == 1);
		lt_hal_log(2, lt_hal_gpo_state ? "GPO pin is initially HIGH" : "GPO pin is initially LOW");
		lt_hal_log(2, "GPO pin configured but not used for state management (as per STM32 reference)");
	}
	else
	{
		lt_hal_log(2, "No GPO pin specified, operation will proceed without GPO state checking");
	}

	// Initialize SPI and enable TROPIC mode for DMA transfers
	spiBegin();
	spiSetTropicMode(true);

	lt_hal_initialized = true;
	lt_hal_log(2, "HAL initialized with DMA and GPIO interrupts");
	return true;
}

void lt_hal_cleanup(void)
{
	// No interrupt handlers or semaphores to clean up (following STM32 reference)

	// Disable TROPIC mode
	spiSetTropicMode(false);

	lt_hal_initialized = false;
	lt_hal_cs_pin = -1;
	lt_hal_gpo_pin = -1;
	lt_hal_log(2, "HAL cleaned up");
}

void lt_hal_cs_low(void)
{
	if (lt_hal_cs_pin >= 0)
	{
		digitalWrite(lt_hal_cs_pin, LOW);
	}
}

void lt_hal_cs_high(void)
{
	if (lt_hal_cs_pin >= 0)
	{
		digitalWrite(lt_hal_cs_pin, HIGH);
	}
}

bool lt_hal_read_gpo(void)
{
	if (lt_hal_gpo_pin >= 0)
	{
		// Read the GPO pin state directly (for diagnostic purposes only)
		return gpio_get_level((gpio_num_t)lt_hal_gpo_pin) == 1;
	}
	return false;
}

bool lt_hal_wait_for_gpo_change(uint32_t timeout_ms)
{
	// Based on STM32 reference implementation, GPO pin is not used for state change detection
	// This function always returns true immediately, similar to STM32 reference
	lt_hal_log(2, "GPO wait bypassed (STM32 reference doesn't wait for GPO state changes)");

	// Return success immediately
	return true;
}

bool lt_hal_transfer_bytes(const uint8_t *tx_data, uint8_t *rx_data, uint16_t length)
{
	if (!lt_hal_initialized)
	{
		lt_hal_log(0, "HAL not initialized");
		return false;
	}

	// Use DMA-based transfer for better performance
	if (length > 1)
	{
		return spiDmaTransferBytes(tx_data, rx_data, length);
	}
	else
	{
		// For single byte, use polling-based transfer
		rx_data[0] = spiReadWriteByte(tx_data ? tx_data[0] : 0xFF);
		return true;
	}
}

void lt_hal_delay_ms(uint32_t ms)
{
	delayMs(ms);
}

void lt_hal_delay_us(uint32_t us)
{
	delayUs(us);
}

bool lt_hal_random_bytes(uint8_t *buffer, uint32_t length)
{
	if (buffer == NULL || length == 0)
	{
		lt_hal_log(0, "Invalid buffer or length");
		return false;
	}

	// Use ESP32's hardware random number generator
	for (uint32_t i = 0; i < length; i++)
	{
		buffer[i] = (uint8_t)random(256);
	}

	return true;
}

void lt_hal_log(uint8_t level, const char *msg)
{
	debug_println(level, msg);
}
