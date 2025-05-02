// Custom setup for ESP32 with ILI6122/ILI5960 display and GT911 touch controller

// Define custom display driver
#define USER_SETUP_LOADED

// Uncomment ONE of these display driver options
#define ILI6122_DRIVER
// #define ILI5960_DRIVER

// Define pins for ESP32
#define TFT_MISO 19
#define TFT_MOSI 23
#define TFT_SCLK 18
#define TFT_CS 15 // Chip select control pin
#define TFT_DC 2  // Data Command control pin
#define TFT_RST 4 // Reset pin

// Define display parameters
#define TFT_WIDTH 480  // Set the width to match your display
#define TFT_HEIGHT 800 // Set the height to match your display

// Touch screen settings
#define TOUCH_CS 5 // Touch chip select pin (if using SPI touch controller)

// For GT911 touch controller (I2C)
#define TOUCH_DRIVER 0x911 // GT911 driver
#define TOUCH_GT911_SCL 16
#define TOUCH_GT911_SDA 15
#define TOUCH_GT911_INT 39 // Interrupt pin (adjust as needed)
#define TOUCH_GT911_RST 38 // Reset pin (adjust as needed)

// Color depth options
#define SPI_FREQUENCY 40000000
#define SPI_READ_FREQUENCY 20000000
#define SPI_TOUCH_FREQUENCY 2500000

// Fonts to be available
#define LOAD_GLCD  // Font 1
#define LOAD_FONT2 // Font 2
#define LOAD_FONT4 // Font 4
#define LOAD_FONT6 // Font 6
#define LOAD_FONT7 // Font 7
#define LOAD_FONT8 // Font 8
#define LOAD_GFXFF // FreeFonts
