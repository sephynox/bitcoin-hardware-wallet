#include "sd_card.h"

// External function declarations
extern "C"
{
    void debug_println(uint8_t level, const char *msg);
}

// Global variables
File imageFile;
SPIClass SD_SPI = SPIClass(HSPI);

// Function to initialize the SD card
bool init_sd_card()
{
    debug_println(2, "Initializing SD card...");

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

    debug_println(2, "Card Mount Succeeded");

    // Get card info
    uint64_t cardSize = SD.cardSize() / (1024 * 1024);

    char sizeMsg[64];

    snprintf(sizeMsg, sizeof(sizeMsg), "SD Size: %lluMB", cardSize);

    debug_println(2, sizeMsg);
    debug_println(2, "SD Card initialization complete");

    return true;
}

bool sd_open_file(const uint8_t *filename, uint8_t len)
{
    char fname[256];
    memcpy(fname, filename, len);
    fname[len] = '\0';

    debug_println(3, "Opening file from SD card");
    imageFile = SD.open(fname, FILE_READ);

    if (!imageFile)
    {
        debug_println(0, "Failed to open file");
        return false;
    }

    debug_println(3, "File opened successfully");
    return true;
}

bool sd_read_bytes(uint8_t *buffer, size_t len)
{
    if (!imageFile)
    {
        debug_println(0, "No file open");
        return false;
    }

    size_t bytesRead = imageFile.read(buffer, len);

    // If this is a header read (typically small), print the dimensions
    if (len == sizeof(uint16_t) * 2)
    {
        uint16_t width = *((uint16_t *)buffer);
        uint16_t height = *((uint16_t *)(buffer + sizeof(uint16_t)));
        char msg[64];
        snprintf(msg, sizeof(msg), "Image dimensions: %dx%d", width, height);
        debug_println(2, msg);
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
    if (imageFile)
    {
        imageFile.close();
        debug_println(3, "File closed");
    }
}

uint64_t sd_get_size()
{
    return SD.cardSize() / (1024 * 1024);
}
