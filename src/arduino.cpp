#include <MCUFRIEND_kbv.h>
#include <Adafruit_GFX.h>
#include <SPI.h>
#include <SD.h>

MCUFRIEND_kbv tft;
File imageFile;

extern "C" {
    void setup_TFT_eSPI() {
        Serial.begin(9600);
        uint16_t ID = tft.readID();
        Serial.print("TFT ID = 0x");
        Serial.println(ID, HEX);
        tft.begin(ID);
        tft.setRotation(1);  // Try different rotation values (0-3)
        Serial.println("TFT initialized");
    }

    bool init_sd_card() {
        bool success = SD.begin(4); // Use default SD card CS pin (4)
        Serial.print("SD card init: ");
        Serial.println(success ? "OK" : "FAILED");
        return success;
    }

    bool sd_open_file(const char* filename, uint8_t len) {
        char fname[32];
        memcpy(fname, filename, len);
        fname[len] = '\0';
        
        imageFile = SD.open(fname);
        Serial.print("Opening file: ");
        Serial.print(fname);
        Serial.println(imageFile ? " OK" : " FAILED");
        return imageFile;
    }

    bool sd_read_bytes(uint8_t* buffer, size_t len) {
        if (!imageFile) {
            Serial.println("Read failed: no file open");
            return false;
        }
        size_t bytesRead = imageFile.read(buffer, len);
        Serial.print("Read bytes: ");
        Serial.print(bytesRead);
        Serial.print(" of ");
        Serial.println(len);
        return bytesRead == len;
    }

    void sd_close_file() {
        if (imageFile) imageFile.close();
    }

    void tft_fill_screen(uint32_t color) {
        tft.fillScreen((uint16_t)color);
    }

    void tft_set_text_color(uint32_t color) {
        tft.setTextColor((uint16_t)color);
    }

    void tft_set_text_size(uint32_t size) {
        tft.setTextSize((uint8_t)size);
    }

    void tft_set_cursor(uint32_t x, uint32_t y) {
        tft.setCursor((uint16_t)x, (uint16_t)y);
    }

    void tft_print_text(const char* text) {
        tft.println(text);
    }

    void tft_start_write() {
        tft.startWrite();
    }

    void tft_end_write() {
        tft.endWrite();
    }

    void tft_set_window(uint32_t x, uint32_t y, uint32_t w, uint32_t h) {
        tft.setAddrWindow((int16_t)x, (int16_t)y, (int16_t)w, (int16_t)h);
    }

    void tft_push_colors(const uint16_t* colors, uint32_t len) {
        tft.pushColors((uint16_t*)colors, len, true);
    }
}