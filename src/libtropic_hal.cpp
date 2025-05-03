#include "tropic.h"
#include "libtropic_hal.h"
#include "spi.h"
#include "delay.h"
#include <Arduino.h>

// Configuration constants to match STM32 reference
#define SPI_RESET_DELAY_MS 500 // Delay after reset

// Local variables
static bool lt_hal_initialized = false;
static int lt_hal_cs_pin = TROPIC_CS_PIN;
// No GPO tracking needed - following STM32 reference implementation

extern "C"
{
	void debug_println(uint8_t level, const char *msg);
}

/**
 * @brief Initialize the hardware abstraction layer
 *
 * This implementation follows the STM32 reference timing and patterns
 *
 * @param cs_pin Chip select pin
 * @param gpo_pin GPO pin (ignored in this implementation)
 * @return true if successful
 */
bool lt_hal_init(int cs_pin, int gpo_pin)
{
	if (lt_hal_initialized)
	{
		return true;
	}

	// Store CS pin assignment (ignore GPO pin - not used in STM32 reference)
	lt_hal_cs_pin = cs_pin;

	// Configure CS pin as output
	pinMode(lt_hal_cs_pin, OUTPUT);
	digitalWrite(lt_hal_cs_pin, HIGH);

	// Initialize SPI and enable TROPIC mode for DMA transfers
	// Note: ESP32 SPI hardware is configured for MODE 0 by default
	// (CPOL=0, CPHA=0) which matches the STM32 reference
	spiBegin();

	// Initial hardware reset cycle
	digitalWrite(lt_hal_cs_pin, HIGH);
	lt_hal_delay_ms(10);
	digitalWrite(lt_hal_cs_pin, LOW);
	lt_hal_delay_ms(5);
	digitalWrite(lt_hal_cs_pin, HIGH);
	lt_hal_delay_ms(SPI_RESET_DELAY_MS);

	lt_hal_initialized = true;
	lt_hal_log(2, "HAL initialized successfully");
	return true;
}

void lt_hal_cleanup(void)
{
	lt_hal_initialized = false;
}

/**
 * @brief Set CS pin low with proper timing
 *
 * This follows the STM32 reference implementation more closely by waiting
 * for the pin to actually change state
 */
void lt_hal_cs_low(void)
{
	if (lt_hal_cs_pin >= 0)
	{
		digitalWrite(lt_hal_cs_pin, LOW);
		// Wait for the pin to actually go low (matches STM32 reference)
		uint8_t retry = 10;
		while (digitalRead(lt_hal_cs_pin) != LOW && retry-- > 0)
		{
			lt_hal_delay_us(1);
		}
	}
}
/**
 * @brief Set CS pin high with proper timing
 *
 * This follows the STM32 reference implementation more closely by waiting
 * for the pin to actually change state
 */
void lt_hal_cs_high(void)
{
	if (lt_hal_cs_pin >= 0)
	{
		digitalWrite(lt_hal_cs_pin, HIGH);
		// Wait for the pin to actually go high (matches STM32 reference)
		uint8_t retry = 10;
		while (digitalRead(lt_hal_cs_pin) != HIGH && retry-- > 0)
		{
			lt_hal_delay_us(1);
		}
	}
}

bool lt_hal_transfer_bytes(const uint8_t *tx_data, uint8_t *rx_data, uint16_t length)
{
	if (!lt_hal_initialized)
	{
		lt_hal_log(0, "HAL not initialized");
		return false;
	}

	// Simplified implementation that matches the STM32 reference
	// For Tropic secure element, use polling-based transfer for all operations
	for (uint16_t i = 0; i < length; i++)
	{
		rx_data[i] = spiReadWriteByte(tx_data ? tx_data[i] : 0xFF);
	}

	return true;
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

bool lt_hal_read_gpo(void)
{
	// In STM32 reference implementation, GPO is not used
	// Always return true (ready state) to indicate device is ready
	return true;
}

void lt_hal_log(uint8_t level, const char *msg)
{
	debug_println(level, msg);
}
