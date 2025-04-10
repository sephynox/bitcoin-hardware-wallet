#include "sd_card.h"

// External function declarations
extern "C"
{
    void debug_println(uint8_t level, const char *msg);

    // SD card functions for Rust
    bool setup_sd_card() { return init_sd_card(); }
    bool sd_card_open_file(const uint8_t *filename, uint8_t len) { return sd_open_file(filename, len); }
    bool sd_card_read_bytes(uint8_t *buffer, size_t len) { return sd_read_bytes(buffer, len); }
    void sd_card_close_file() { sd_close_file(); }
    bool sd_card_file_exists(const uint8_t *filename, uint8_t len) { return sd_file_exists(filename, len); }
    bool sd_card_create_file(const uint8_t *filename, uint8_t len) { return sd_create_file(filename, len); }
    bool sd_card_delete_file(const uint8_t *filename, uint8_t len) { return sd_delete_file(filename, len); }
    bool sd_card_write_bytes(const uint8_t *buffer, size_t len) { return sd_write_bytes(buffer, len); }
}

// Global variables
File fileHandle;
SPIClass SD_SPI = SPIClass(HSPI);

// Function to initialize the SD card
bool init_sd_card()
{
    // Configure SPI pins
    pinMode(SD_CS, OUTPUT);
    digitalWrite(SD_CS, HIGH);
    pinMode(SD_SCK, OUTPUT);
    pinMode(SD_MISO, INPUT);
    pinMode(SD_MOSI, OUTPUT);
    delay(50);

    // Check if any SPI is already initialized
    extern bool any_spi_initialized; // Reference the global flag from camera.cpp

    if (any_spi_initialized)
    {
        debug_println(2, "SPI already initialized elsewhere, skipping bus initialization");

        // Just configure the parameters without reinitializing the bus
        SD_SPI.setFrequency(40000000); // 40MHz for SD card
    }
    else
    {
        debug_println(2, "No SPI initialized yet, initializing SD card SPI...");

        // Initialize SPI with explicit pin assignments
        SD_SPI.begin(SD_SCK, SD_MISO, SD_MOSI, -1); // Don't include CS in begin()

        // Configure SPI parameters
        SD_SPI.setFrequency(40000000); // 40MHz for SD card

        // Mark that SPI is initialized
        any_spi_initialized = true;
    }

    // Try to mount the SD card with high speed (80MHz)
    if (!SD.begin(SD_CS, SD_SPI, 80000000))
    {
        debug_println(0, "ERROR: SD card mount failed!");
        return false;
    }

    return true;
}

bool sd_open_file(const uint8_t *filename, uint8_t len)
{
    char fname[256];
    memcpy(fname, filename, len);
    fname[len] = '\0';

    fileHandle = SD.open(fname, FILE_READ);

    if (!fileHandle)
    {
        debug_println(0, "Failed to open file");
        return false;
    }

    return true;
}

bool sd_read_bytes(uint8_t *buffer, size_t len)
{
    if (!fileHandle)
    {
        debug_println(0, "No file open");
        return false;
    }

    size_t bytesRead = fileHandle.read(buffer, len);

    // If this is a header read (typically small), print the dimensions
    if (len == sizeof(uint16_t) * 2)
    {
        uint16_t width = *((uint16_t *)buffer);
        uint16_t height = *((uint16_t *)(buffer + sizeof(uint16_t)));
    }

    if (bytesRead != len)
    {
        debug_println(0, "Failed to read bytes");
        return false;
    }

    return true;
}

void sd_close_file()
{
    if (fileHandle)
    {
        fileHandle.close();
    }
}

extern "C" uint64_t sd_card_get_size()
{
    return SD.cardSize();
}

extern "C" uint64_t sd_get_file_size()
{
    if (!fileHandle)
    {
        debug_println(0, "No file open when getting size");
        return 0;
    }

    return fileHandle.size();
}

bool sd_file_exists(const uint8_t *filename, uint8_t len)
{
    char fname[256];
    memcpy(fname, filename, len);
    fname[len] = '\0';

    // Check if the file exists
    bool exists = SD.exists(fname);

    if (!exists)
    {
        debug_println(3, "File does not exist");
    }

    return exists;
}

bool sd_create_file(const uint8_t *filename, uint8_t len)
{
    char fname[256];
    memcpy(fname, filename, len);
    fname[len] = '\0';

    // Open the file for writing (creates it if it doesn't exist)
    fileHandle = SD.open(fname, FILE_WRITE);

    if (!fileHandle)
    {
        debug_println(0, "Failed to create file");
        return false;
    }

    return true;
}

bool sd_delete_file(const uint8_t *filename, uint8_t len)
{
    char fname[256];
    memcpy(fname, filename, len);
    fname[len] = '\0';

    // Delete the file
    bool result = SD.remove(fname);

    if (!result)
    {
        debug_println(0, "Failed to delete file");
    }

    return result;
}

bool sd_write_bytes(const uint8_t *buffer, size_t len)
{
    if (!fileHandle)
    {
        debug_println(0, "No file open for writing");
        return false;
    }

    size_t bytesWritten = fileHandle.write(buffer, len);

    if (bytesWritten != len)
    {
        debug_println(0, "Failed to write all bytes");
        return false;
    }

    return true;
}
