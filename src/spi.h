#ifndef __SPI_H
#define __SPI_H

#include <stdio.h>
#include <stdbool.h>
#include "driver/spi_master.h"
#include "driver/gpio.h"

#define PIN_NUM_CS 0
#define PIN_NUM_MISO 5
#define PIN_NUM_MOSI 4
#define PIN_NUM_CLK 6

#define CAMERA_HOST HSPI
#define CAMERA_SPI_CLK_FREQ (4 * 1000 * 1000) // 4MHz
#define MAX_FIFO_SIZE 0x8000

#ifdef __cplusplus
extern "C"
{
#endif

	// ESP32 SPI functions
	void spiBegin(void);
	void spiCsOutputMode(int cs);
	void spiCsHigh(int cs);
	void spiCsLow(int cs);
	uint8_t spiReadWriteByte(uint8_t val);

	// DMA-based transfer function - renamed to avoid conflict with Arduino ESP32 HAL
	bool spiDmaTransferBytes(const uint8_t *tx_data, uint8_t *rx_data, uint16_t len);

	// Flag control for TROPIC operations
	void spiSetTropicMode(bool enable);
	bool spiGetTropicMode(void);

	// Arduino compatibility functions
	void arducamSpiBegin();
	void arducamSpiCsOutputMode(int cs);
	void arducamSpiCsHigh(int cs);
	void arducamSpiCsLow(int cs);
	uint8_t arducamSpiTransfer(uint8_t val);
	void arducamSpiTransferBlock(uint8_t *buff, uint16_t len);

#ifdef __cplusplus
}
#endif

#endif /*__SPI_H*/
