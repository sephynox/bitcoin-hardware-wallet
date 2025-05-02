#ifndef __TROPIC_H
#define __TROPIC_H

#include <stdio.h>
#include "driver/spi_master.h"
#include "driver/gpio.h"
#include "spi.h"
#include "delay.h"

// Pin definitions for Tropic secure element
#define TROPIC_CS_PIN 2	  // Chip select
#define TROPIC_SCK_PIN 6  // Clock (same as PIN_NUM_CLK)
#define TROPIC_SDO_PIN 5  // Data out (same as PIN_NUM_MISO)
#define TROPIC_SDI_PIN 4  // Data in (same as PIN_NUM_MOSI)
#define TROPIC_GPO_PIN 19 // General Purpose Output from Tropic (interrupt/status)

// Status codes
#define TROPIC_OK 0
#define TROPIC_ERROR 1

// SPI configuration
#define TROPIC_SPI_CLK_FREQ (1 * 1000 * 1000) // 1MHz - slower for stability
#define TROPIC_MAX_TRANSFER_SIZE 64

// Tropic command codes (based on TROPIC01 User API documentation)
// REQ_ID values
#define TROPIC_REQ_ID_GET_INFO 0x01		// Get_Info_Req
#define TROPIC_REQ_ID_GET_RESPONSE 0x02 // Get_Response
#define TROPIC_REQ_ID_RESET 0x03		// Reset_Req

// Object IDs for Get_Info_Req
#define TROPIC_OBJECT_ID_X509_CERTIFICATE 0x00 // X509_CERTIFICATE
#define TROPIC_OBJECT_ID_CHIP_ID 0x01		   // CHIP_ID
#define TROPIC_OBJECT_ID_RISCV_FW_VERSION 0x02 // RISCV_FW_VERSION
#define TROPIC_OBJECT_ID_SPECT_FW_VERSION 0x04 // SPECT_FW_VERSION
#define TROPIC_OBJECT_ID_FW_BANK 0xB0		   // FW_BANK

// Response format
// RSP_LEN: 0x01 - 0x80 (1-128 bytes)
// RSP_DATA: The actual data (1-128 bytes)
// RSP_CRC: 2 bytes CRC

// Maximum response data size
#define TROPIC_MAX_RESPONSE_DATA_SIZE 128
#define TROPIC_RESPONSE_OVERHEAD 3 // RSP_LEN (1 byte) + RSP_CRC (2 bytes)

#ifdef __cplusplus
extern "C"
{
#endif

	// Initialization functions
	bool tropic_init(void);
	void tropic_deinit(void);

	// Low-level SPI communication functions (deprecated, use libtropic_esp32.h functions instead)
	// These functions are kept for backward compatibility but should not be used in new code
	// They will print a warning message when used
	bool tropic_cs_low(void) __attribute__((deprecated));
	bool tropic_cs_high(void) __attribute__((deprecated));
	uint8_t tropic_transfer_byte(uint8_t data) __attribute__((deprecated));
	bool tropic_transfer_bytes(uint8_t *tx_data, uint8_t *rx_data, uint16_t len) __attribute__((deprecated));

	// Command handling functions (deprecated, use libtropic_esp32.h functions instead)
	// These functions are kept for backward compatibility but should not be used in new code
	// They will print a warning message when used
	bool tropic_send_command(uint8_t *cmd, uint8_t cmd_len, uint8_t *resp_data, uint8_t *resp_len, uint16_t max_resp_len) __attribute__((deprecated));
	bool tropic_send_get_response(uint8_t *resp_data, uint8_t *resp_len, uint16_t max_resp_len) __attribute__((deprecated));

	// Helper function for logging data
	void tropic_log_data(const char *prefix, uint8_t *data, uint8_t len);

	// Higher-level functions
	bool tropic_ping(void);
	uint32_t tropic_get_chip_id(void);
	bool tropic_is_attached(void);

	// Transaction support functions
	// These functions automatically handle device readiness and CS pin management
	bool tropic_transaction_begin(void);
	void tropic_transaction_end(void);

#ifdef __cplusplus
}
#endif

#endif // __TROPIC_H
