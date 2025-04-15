#ifndef SPIFFS_H
#define SPIFFS_H

#include <Arduino.h>

// Initialize SPIFFS
bool setup_spiffs();
// Check if a file exists in SPIFFS
bool spiffs_file_exists(const uint8_t *filename, uint8_t len);
// Open a file in SPIFFS
bool spiffs_open_file(const uint8_t *filename, uint8_t len);
// Read bytes from an open file
bool spiffs_read_bytes(uint8_t *buffer, size_t len);
// Close the currently open file
void spiffs_close_file();
// Create a file in SPIFFS
bool spiffs_create_file(const uint8_t *filename, uint8_t len);
// Write bytes to an open file
bool spiffs_write_bytes(const uint8_t *buffer, size_t len);
// Delete a file from SPIFFS
bool spiffs_delete_file(const uint8_t *filename, uint8_t len);
// Create a directory in SPIFFS (note: SPIFFS doesn't support directories, but we can simulate them)
bool spiffs_create_dir(const uint8_t *dirname, uint8_t len);
// Get the size of the currently open file
uint64_t spiffs_get_file_size();
// List files in a directory
int32_t spiffs_list_files(const uint8_t *dirname, uint8_t len, uint8_t *buffer, size_t buffer_len);

#endif // SPIFFS_H
