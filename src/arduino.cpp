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
// File imageFile;

extern "C"
{
	void arduino_serial_println(const char *msg)
	{
		Serial.println(msg);
	}

	void setup_TFT_eSPI()
	{
		Serial.println("\n\nStarting display initialization...");

		if (!tft->begin())
		{
			Serial.println("Display initialization failed!");
			return;
		}

		Serial.println("Display initialized successfully");
		Serial.println("Starting display tests...");

		// Test 1: Basic screen fills
		Serial.println("Test 1: Screen fills");

		tft->fillScreen(BLACK);
		delay(500);
		tft->fillScreen(RED);
		delay(500);
		tft->fillScreen(GREEN);
		delay(500);
		tft->fillScreen(BLUE);
		delay(500);
		tft->fillScreen(BLACK);

		// Test 2: Draw some basic shapes
		Serial.println("Test 2: Basic shapes");

		tft->drawRect(10, 10, 50, 50, WHITE);
		tft->fillRect(70, 10, 50, 50, RED);
		tft->drawCircle(160, 35, 25, GREEN);
		tft->fillCircle(220, 35, 25, BLUE);
		delay(1000);

		// Test 3: Text rendering
		Serial.println("Test 3: Text");

		tft->setTextSize(2);
		tft->setTextColor(WHITE);
		tft->setCursor(10, 80);
		tft->println("Hello TFT!");
		tft->setTextColor(YELLOW);
		tft->setCursor(10, 110);
		tft->println("Display Test");
		delay(1000);

		// Test 4: Lines and diagonals
		Serial.println("Test 4: Lines");

		for (int i = 0; i < tft->width(); i += 20)
		{
			tft->drawLine(0, 0, i, tft->height() - 1, MAGENTA);
		}

		delay(1000);

		Serial.println("Display tests completed successfully");

		// Turn on backlight only after all tests are complete
		digitalWrite(LCD_BL, HIGH);
	}

	bool init_sd_card()
	{
		bool success = SD.begin(SD_SS);
		Serial.print("SD card init: ");
		Serial.println(success ? "OK" : "FAILED");
		return success;
	}

	// bool sd_open_file(const char *filename, uint8_t len)
	// {
	// 	char fname[32];
	// 	memcpy(fname, filename, len);
	// 	fname[len] = '\0';

	// 	imageFile = SD.open(fname);
	// 	Serial.print("Opening file: ");
	// 	Serial.print(fname);
	// 	Serial.println(imageFile ? " OK" : " FAILED");
	// 	return imageFile ? true : false;
	// }

	// bool sd_read_bytes(uint8_t *buffer, size_t len)
	// {
	// 	if (!imageFile)
	// 	{
	// 		Serial.println("Read failed: no file open");
	// 		return false;
	// 	}
	// 	size_t bytesRead = imageFile.read(buffer, len);
	// 	Serial.print("Read bytes: ");
	// 	Serial.print(bytesRead);
	// 	Serial.print(" of ");
	// 	Serial.println(len);
	// 	return bytesRead == len;
	// }

	// void sd_close_file()
	// {
	// 	if (imageFile)
	// 		imageFile.close();
	// }

	// void tft_fill_screen(uint32_t color)
	// {
	// 	tft->fillScreen((uint16_t)color);
	// }

	// void tft_set_text_color(uint32_t color)
	// {
	// 	tft->setTextColor((uint16_t)color);
	// }

	// void tft_set_text_size(uint32_t size)
	// {
	// 	tft->setTextSize((uint8_t)size);
	// }

	// void tft_set_cursor(uint32_t x, uint32_t y)
	// {
	// 	tft->setCursor((int16_t)x, (int16_t)y);
	// }

	// void tft_print_text(const char *text)
	// {
	// 	tft->println(text);
	// }

	// void tft_start_write()
	// {
	// 	tft->startWrite();
	// }

	// void tft_end_write()
	// {
	// 	tft->endWrite();
	// }

	// void tft_set_window(uint32_t x, uint32_t y, uint32_t w, uint32_t h)
	// {
	// 	// Draw pixel by pixel since there's no direct window setting method
	// 	for (uint32_t py = y; py < y + h; py++)
	// 	{
	// 		for (uint32_t px = x; px < x + w; px++)
	// 		{
	// 			// We'll overwrite these pixels with actual data later
	// 			tft->drawPixel(px, py, 0);
	// 		}
	// 	}
	// }

	// void tft_push_colors(const uint16_t *colors, uint32_t len)
	// {
	// 	// Since we don't have direct buffer, we need to write pixel by pixel
	// 	uint32_t x = tft->getCursorX();
	// 	uint32_t y = tft->getCursorY();

	// 	tft->startWrite();
	// 	for (uint32_t i = 0; i < len; i++)
	// 	{
	// 		tft->drawPixel(x++, y, colors[i]);
	// 		if (x >= tft->width())
	// 		{
	// 			x = 0;
	// 			y++;
	// 		}
	// 	}
	// 	tft->endWrite();
	// }
}