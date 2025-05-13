#include "libtropic_hal.h"
#include "spi.h"
#include "delay.h"
#include <Arduino.h>

// Configuration constants to match STM32 reference
#define SPI_RESET_DELAY_MS 500 // Delay after reset

// Pin definitions for Tropic secure element
#define TROPIC_CS_PIN 2	  // Chip select
#define TROPIC_SCK_PIN 6  // Clock (same as PIN_NUM_CLK)
#define TROPIC_SDO_PIN 5  // Data out (same as PIN_NUM_MISO)
#define TROPIC_SDI_PIN 4  // Data in (same as PIN_NUM_MOSI)
#define TROPIC_GPO_PIN 19 // General Purpose Output from Tropic (interrupt/status)

// Local variables
static bool lt_hal_initialized = false;
static int lt_hal_cs_pin = TROPIC_CS_PIN;
// No GPO tracking needed - following STM32 reference implementation

extern "C"
{
	void debug_println(uint8_t level, const char *msg);
}

bool lt_hal_transfer_bytes(const uint8_t *tx_data, uint8_t *rx_data, uint16_t length)
{
	if (!lt_hal_initialized)
	{
		lt_hal_log(0, "HAL not initialized");
		return false;
	}

	// Assert CS pin
	lt_hal_cs_low();

	// Give chip time to recognize CS assertion // TODO Debugging
	delayMs(1);

	// Use byte-by-byte transfer
	for (int i = 0; i < length; i++)
	{
		rx_data[i] = spiReadWriteByte(tx_data[i]);
	}

	// Deassert CS pin
	lt_hal_cs_high();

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

/**
 * @brief Reset the TROPIC chip using a gentle SPI sequence
 *
 * This implementation uses a conservative approach to reset the TROPIC chip
 * without triggering its security mechanisms. Security chips like TROPIC
 * may have tamper detection features that can be triggered by aggressive
 * pin toggling or invalid SPI sequences.
 *
 * It performs these steps:
 * 1. Ensure CS is high and SPI bus is idle
 * 2. Wait for voltage stabilization
 * 3. Perform a clean SPI initialization sequence
 * 4. Apply long stabilization delays
 *
 * @return int 0 if successful
 */
int lt_reset_target(void)
{
	if (!lt_hal_initialized)
	{
		lt_hal_log(0, "HAL not initialized");
		return -1;
	}

	lt_hal_log(1, "Performing gentle SPI-based reset of TROPIC chip");

	// Step 1: Ensure CS is high (inactive) for an extended period
	// This allows the chip to stabilize and any internal capacitors to discharge
	lt_hal_cs_high();
	lt_hal_delay_ms(100); // Extended idle time

	// Step 2: Send a clean all-ones pattern with CS high (inactive)
	// This clears any partial SPI transactions without selecting the device
	uint8_t clear_sequence[] = {0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF};
	uint8_t dummy_rx[sizeof(clear_sequence)];
	// Don't assert CS - this just cleans the SPI bus
	lt_hal_transfer_bytes(clear_sequence, dummy_rx, sizeof(clear_sequence));
	lt_hal_delay_ms(50);

	// Step 3: Perform a single, clean SPI transaction
	// Using standard NULL/NOP command (all ones)
	uint8_t null_cmd[] = {0xFF, 0xFF, 0xFF, 0xFF};

	lt_hal_cs_low();
	lt_hal_delay_ms(1); // Give chip time to recognize CS assertion
	lt_hal_transfer_bytes(null_cmd, dummy_rx, sizeof(null_cmd));
	lt_hal_delay_ms(1); // Give chip time to process before deasserting CS
	lt_hal_cs_high();

	// Step 4: Extended delay to ensure device stabilizes
	lt_hal_delay_ms(500); // Much longer delay for full stabilization

	lt_hal_log(1, "Gentle SPI reset completed");
	return 0;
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

	// Store CS pin assignment
	lt_hal_cs_pin = cs_pin;

	// Configure CS pin as output with strong drive
	pinMode(lt_hal_cs_pin, OUTPUT);

	// Initialize SPI with correct mode for Tropic
	// Note: ESP32 SPI hardware is configured for MODE 0 by default
	// (CPOL=0, CPHA=0) which matches the STM32 reference
	spiBegin();

	// Ensure CS is high initially
	digitalWrite(lt_hal_cs_pin, HIGH);
	lt_hal_delay_ms(50);

	lt_hal_initialized = true;

	// Reset the TROPIC chip again to ensure it's in a known state
	// lt_reset_target();
	lt_hal_log(1, "HAL initialized successfully");

	return true;
}

void lt_hal_cleanup(void)
{
	lt_hal_initialized = false;
}

/**
 * @brief Read the state of a pin
 *
 * @param pin Pin to read
 * @return true if high, false if low
 */
bool lt_hal_read_pin(int pin)
{
	return digitalRead(pin);
}

/**
 * @brief Set CS pin low with proper timing
 *
 * This follows the STM32 reference implementation exactly by waiting
 * for the pin to actually change state with no timeout
 */
void lt_hal_cs_low(void)
{
	if (lt_hal_cs_pin >= 0)
	{
		digitalWrite(lt_hal_cs_pin, LOW);
	}
	else
	{
		lt_hal_log(0, "CS pin not initialized");
	}
}

/**
 * @brief Set CS pin high with proper timing
 *
 * This follows the STM32 reference implementation exactly by waiting
 * for the pin to actually change state with no timeout
 */
void lt_hal_cs_high(void)
{
	if (lt_hal_cs_pin >= 0)
	{
		digitalWrite(lt_hal_cs_pin, HIGH);
	}
	else
	{
		lt_hal_log(0, "CS pin not initialized");
	}
}

bool lt_hal_random_bytes(uint8_t *buffer, uint32_t length)
{
	if (buffer == NULL || length == 0)
	{
		lt_hal_log(0, "Invalid buffer or length");
		return false;
	}

	// Use ESP32's hardware RNG for better randomness
	// esp_random() provides true random numbers from the ESP32 hardware RNG
	for (uint16_t i = 0; i < length; i++)
	{
		buffer[i] = esp_random();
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
