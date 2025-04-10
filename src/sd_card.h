#ifndef SD_CARD_H
#define SD_CARD_H

#include <Arduino.h>
#include <SD.h>
#include <SPI.h>

// Define pins
#define SD_MOSI 6
#define SD_MISO 4
#define SD_SCK 5
#define SD_CS 0

// Function declarations
bool init_sd_card();
bool sd_open_file(const uint8_t *filename, uint8_t len);
bool sd_read_bytes(uint8_t *buffer, size_t len);
void sd_close_file();
bool sd_file_exists(const uint8_t *filename, uint8_t len);
bool sd_create_file(const uint8_t *filename, uint8_t len);
bool sd_delete_file(const uint8_t *filename, uint8_t len);
bool sd_write_bytes(const uint8_t *buffer, size_t len);

// Additional SD functions for Rust integration
extern "C"
{
    uint64_t sd_card_get_size();
    uint64_t sd_get_file_size();
}

// External declarations
extern File fileHandle;
extern SPIClass SD_SPI;

#endif // SD_CARD_H
