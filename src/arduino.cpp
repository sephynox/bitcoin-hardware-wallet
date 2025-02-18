#include <Arduino_GFX_Library.h>
#include <Arduino_DataBus.h>
#include <SPI.h>
#include <SD.h>

// LCD Control Pins
#define LCD_BL 19  // Backlight
#define LCD_CS 17  // Chip Select
#define LCD_RS 16  // Register Select (DC)
#define LCD_WR 15  // Write
#define LCD_RD 14  // Read
#define LCD_RST 18 // Reset

// LCD Data Pins (8-bit parallel)
#define LCD_D0 8
#define LCD_D1 9
#define LCD_D2 2
#define LCD_D3 3
#define LCD_D4 4
#define LCD_D5 5
#define LCD_D6 6
#define LCD_D7 7

// SD Card Pins
#define SD_SS 10  // SD Card Chip Select
#define SD_DI 11  // MOSI
#define SD_DO 12  // MISO
#define SD_SCK 13 // Clock

// Initialize display with Arduino Hardware SPI
Arduino_DataBus *bus = new Arduino_UNOPAR8();
Arduino_GFX *tft = new Arduino_ILI9486(bus, LCD_RST, 3 /* rotation */, false /* IPS */);

// Declare file handle globally
File imageFile;

extern "C"
{
	void arduino_serial_println(const char *msg)
	{
		Serial.println(msg);
	}

	void debug_println(uint8_t level, const char* msg) {
        const char* level_str;
		
        switch (level) {
            case 0: level_str = "ERROR"; break;
            case 1: level_str = "WARN"; break;
            case 2: level_str = "INFO"; break;
            case 3: level_str = "DEBUG"; break;
            case 4: level_str = "TRACE"; break;
            default: level_str = "UNKNOWN"; break;
        }

        Serial.print("[");
        Serial.print(level_str);
        Serial.print("] ");

        Serial.print(msg);
        Serial.println();
    }

	void setup_TFT_eSPI()
	{
		debug_println(2, "Starting display initialization...");

		if (!tft->begin())
		{
			debug_println(0, "Display initialization failed!");
			return;
		}

		debug_println(2, "Display initialized successfully");
		debug_println(3, "Starting display tests...");

		// Test 1: Basic screen fills
		debug_println(3, "Test 1: Screen fills");

		tft->fillScreen(BLACK);
		delay(50);
		tft->fillScreen(RED);
		delay(50);
		tft->fillScreen(GREEN);
		delay(50);
		tft->fillScreen(BLUE);
		delay(50);
		tft->fillScreen(BLACK);

		// Test 2: Draw some basic shapes
		debug_println(3, "Test 2: Basic shapes");

		tft->drawRect(10, 10, 50, 50, WHITE);
		tft->fillRect(70, 10, 50, 50, RED);
		tft->drawCircle(160, 35, 25, GREEN);
		tft->fillCircle(220, 35, 25, BLUE);
		delay(100);

		// Test 3: Text rendering
		debug_println(3, "Test 3: Text");

		tft->setTextSize(2);
		tft->setTextColor(WHITE);
		tft->setCursor(10, 80);
		tft->println("Hello TFT!");
		tft->setTextColor(YELLOW);
		tft->setCursor(10, 110);
		tft->println("Display Test");
		delay(100);

		// Test 4: Lines and diagonals
		debug_println(3, "Test 4: Lines");

		for (int i = 0; i < tft->width(); i += 20)
		{
			tft->drawLine(0, 0, i, tft->height() - 1, MAGENTA);
		}

		delay(100);

		debug_println(3, "Display tests completed successfully");

		// Turn on backlight only after all tests are complete
		digitalWrite(LCD_BL, HIGH);
	}

	bool init_sd_card()
	{
		debug_println(2, "Initializing SD card...");

		bool success = SD.begin(SD_SS);

		if (!success)
		{
			debug_println(0, "SD card initialization failed!");
			return false;
		}
		else 
		{
			debug_println(2, "SD card initialized successfully");
			return success;
		}
	}

	bool sd_open_file(const char *filename, uint8_t len)
	{
		char fname[32];
		memcpy(fname, filename, len);
		fname[len] = '\0';

		imageFile = SD.open(fname);

		if (!imageFile)
		{
			debug_println(0, "Failed to open file");
			return false;
		}
		else
		{
			debug_println(2, "File opened successfully");
			return true;
		}
	}

	bool sd_read_bytes(uint8_t *buffer, size_t len)
	{
        if (!imageFile)
        {
            debug_println(1, "Read failed: no file open");
            return false;
        }

        size_t bytesRead = imageFile.read(buffer, len);

        char msg_buffer[64];
        snprintf(msg_buffer, sizeof(msg_buffer), "Read bytes: %u of %u", (unsigned int)bytesRead, (unsigned int)len);
        debug_println(2, msg_buffer);
        
        return bytesRead == len;
		return bytesRead == len;
	}

	void sd_close_file()
	{
		if (imageFile) {
			debug_println(2, "Closing SD card file");
			imageFile.close();
			debug_println(2, "SD card file closed");
		} else {
			debug_println(1, "No file to close");
		}
	}

	void tft_fill_screen(uint32_t color)
	{
		tft->fillScreen((uint16_t)color);
	}

	void tft_draw_line(int16_t x0, int16_t y0, int16_t x1, int16_t y1, uint32_t color) {
        tft->drawLine(x0, y0, x1, y1, (uint16_t)color);
    }

	void tft_set_text_color(uint32_t color)
	{
		tft->setTextColor((uint16_t)color);
	}

	void tft_set_text_size(uint32_t size)
	{
		tft->setTextSize((uint8_t)size);
	}

	void tft_set_cursor(uint32_t x, uint32_t y)
	{
		tft->setCursor((int16_t)x, (int16_t)y);
	}

	void tft_print_text(const char *text)
	{
		tft->println(text);
	}

	void tft_start_write()
	{
		tft->startWrite();
	}

	void tft_end_write()
	{
		tft->endWrite();
	}

    void tft_draw_rgb_bitmap(int16_t x, int16_t y, const uint16_t* bitmap, int16_t w, int16_t h) {
        tft->draw16bitRGBBitmap(x, y, bitmap, w, h);
    }
}