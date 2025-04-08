#define LGFX_USE_V1

#include "lcd.h"

// Create LGFX instance
LGFX lcd;

// Create TCA9534 instance
TCA9534 ioex;

// LGFX constructor implementation
LGFX::LGFX(void)
{
    {
        auto cfg = _panel_instance.config();

        cfg.memory_width = screenWidth;
        cfg.memory_height = screenHeight;
        cfg.panel_width = screenWidth;
        cfg.panel_height = screenHeight;

        cfg.offset_x = 0;
        cfg.offset_y = 0;

        _panel_instance.config(cfg);
    }

    {
        auto cfg = _panel_instance.config_detail();

        cfg.use_psram = 1;

        _panel_instance.config_detail(cfg);
    }

    {
        auto cfg = _bus_instance.config();
        cfg.panel = &_panel_instance;

        cfg.pin_d0 = GPIO_NUM_21;  // B0
        cfg.pin_d1 = GPIO_NUM_47;  // B1
        cfg.pin_d2 = GPIO_NUM_48;  // B2
        cfg.pin_d3 = GPIO_NUM_45;  // B3
        cfg.pin_d4 = GPIO_NUM_38;  // B4
        cfg.pin_d5 = GPIO_NUM_9;   // G0
        cfg.pin_d6 = GPIO_NUM_10;  // G1
        cfg.pin_d7 = GPIO_NUM_11;  // G2
        cfg.pin_d8 = GPIO_NUM_12;  // G3
        cfg.pin_d9 = GPIO_NUM_13;  // G4
        cfg.pin_d10 = GPIO_NUM_14; // G5
        cfg.pin_d11 = GPIO_NUM_7;  // R0
        cfg.pin_d12 = GPIO_NUM_17; // R1
        cfg.pin_d13 = GPIO_NUM_18; // R2
        cfg.pin_d14 = GPIO_NUM_3;  // R3
        cfg.pin_d15 = GPIO_NUM_46; // R4

        cfg.pin_henable = GPIO_NUM_42;
        cfg.pin_vsync = GPIO_NUM_41;
        cfg.pin_hsync = GPIO_NUM_40;
        cfg.pin_pclk = GPIO_NUM_39;
        cfg.freq_write = 21000000;

        cfg.hsync_polarity = 0;
        cfg.hsync_front_porch = 8;
        cfg.hsync_pulse_width = 4;
        cfg.hsync_back_porch = 8;
        cfg.vsync_polarity = 0;
        cfg.vsync_front_porch = 8;
        cfg.vsync_pulse_width = 4;
        cfg.vsync_back_porch = 8;
        cfg.pclk_idle_high = 1;

        _bus_instance.config(cfg);
    }

    _panel_instance.setBus(&_bus_instance);

    // {
    // 	auto cfg = _light_instance.config();
    // 	cfg.pin_bl = GPIO_NUM_2;
    // 	_light_instance.config(cfg);
    // 	_panel_instance.light(&_light_instance);
    // }

    {
        auto cfg = _touch_instance.config();

        cfg.x_min = 0;
        cfg.x_max = 800;
        cfg.y_min = 0;
        cfg.y_max = 480;
        cfg.pin_int = -1;
        cfg.bus_shared = false;
        cfg.offset_rotation = 0;

        cfg.i2c_port = I2C_NUM_0;
        cfg.pin_sda = GPIO_NUM_15;
        cfg.pin_scl = GPIO_NUM_16;
        cfg.pin_rst = -1;
        cfg.freq = 400000;
        cfg.i2c_addr = 0x5D; // 0x5D , 0x14

        _touch_instance.config(cfg);
        _panel_instance.setTouch(&_touch_instance);
    }

    setPanel(&_panel_instance);
}

// External function declarations
extern "C"
{
    void debug_println(uint8_t level, const char *msg);
    void esp_twdt_reset();
}

void driver_setup_lcd()
{
    debug_println(2, "Starting display initialization with LGFX...");
    debug_println(2, "Initializing display...");

    // Initialize with more detailed error checking
    if (!lcd.begin())
    {
        debug_println(0, "Display initialization FAILED!");

        // Try a direct low-level approach with specific timing
        debug_println(2, "Attempting recovery...");
        delay(200);
        lcd.startWrite();
        delay(50);
        lcd.endWrite();

        while (1)
            delay(100); // Halt
    }

    lcd.init();
    lcd.initDMA();

    delay(500);

    Wire.begin(15, 16);

    delay(50);

    ioex.attach(Wire);
    ioex.setDeviceAddress(0x18);
    ioex.config(1, TCA9534::Config::OUT);
    /* Turn on backlight */
    ioex.output(1, TCA9534::Level::H);

    // Set rotation to vertical
    lcd.setRotation(1);

    // Try a very simple test pattern - alternating black and white pixels
    for (int y = 0; y < lcd.height(); y++)
    {
        for (int x = 0; x < lcd.width(); x++)
        {
            lcd.drawPixel(x, y, (x + y) % 2 ? TFT_BLACK : TFT_WHITE);
        }
    }

    // Turn on backlight after drawing
    digitalWrite(TFT_BL, HIGH);

    delay(1000);

    debug_println(3, "Display initialized successfully");
    debug_println(3, "Setting display rotation..");

    // Set rotation to vertical
    // lcd.setRotation(0);

    debug_println(3, "Display rotation set");
    debug_println(3, "Clearing screen...");

    lcd.beginTransaction();

    lcd.fillScreen(TFT_BLACK);

    lcd.endTransaction();

    delay(100); // Short delay before turning on backlight

    debug_println(3, "Screen cleared successfully");
    debug_println(3, "Turning on backlight...");

    // Turn on backlight AFTER display is initialized
    digitalWrite(TFT_BL, HIGH);

    debug_println(2, "Display initialized successfully");
    debug_println(3, "Starting display tests...");
    debug_println(3, "Test 1: Screen fills");

    // Add diagnostic code before drawing shapes
    debug_println(3, "Testing basic pixel operations...");

    lcd.beginTransaction();

    // Try the most basic operation - setting individual pixels
    for (int i = 0; i < 100; i++)
    {
        lcd.drawPixel(i, 10, TFT_WHITE);
        lcd.drawPixel(i, 11, TFT_RED);
        lcd.drawPixel(i, 12, TFT_GREEN);
        delay(10);
    }

    lcd.endTransaction();
    lcd.beginTransaction();

    // Test 1: Basic screen fills
    lcd.fillScreen(TFT_BLACK);
    delay(500);
    lcd.fillScreen(6);
    delay(500);
    lcd.fillScreen(TFT_GREEN);
    delay(500);
    lcd.fillScreen(TFT_BLUE);
    delay(500);
    lcd.fillScreen(TFT_BLACK);

    lcd.endTransaction();

    debug_println(3, "Test 1: Screen fills completed successfully");
    debug_println(3, "Test 2: Basic shapes");

    lcd.beginTransaction();

    // Test 2: Draw some basic shapes
    lcd.drawRect(10, 10, 50, 50, TFT_WHITE);
    lcd.fillRect(70, 10, 50, 50, TFT_RED);
    lcd.drawCircle(160, 35, 25, TFT_GREEN);
    lcd.fillCircle(220, 35, 25, TFT_BLUE);

    lcd.endTransaction();

    delay(1000);

    debug_println(3, "Test 2: Basic shapes completed successfully");
    debug_println(3, "Test 3: Text");

    lcd.beginTransaction();

    // Test 3: Text rendering
    lcd.setTextSize(2);
    lcd.setTextColor(TFT_WHITE);
    lcd.setCursor(10, 80);
    lcd.println("Hello LGFX!");
    lcd.setTextColor(TFT_YELLOW);
    lcd.setCursor(10, 110);
    lcd.println("Display Test");

    lcd.endTransaction();

    delay(1000);

    debug_println(3, "Test 3: Text completed successfully");
    debug_println(3, "Display tests completed successfully");
}

// Convert color values to the format expected by the display
uint16_t convert_color(uint32_t color)
{
    // Extract the 16-bit color value from the 32-bit parameter
    uint16_t color16 = (uint16_t)color;

// Check if we need to swap bytes for the display
#if defined(LV_COLOR_16_SWAP) && LV_COLOR_16_SWAP == 1
    return ((color16 & 0xFF) << 8) | ((color16 >> 8) & 0xFF);
#else
    return color16;
#endif
}

void tft_start_write()
{
    lcd.startWrite();
}

void tft_end_write()
{
    lcd.endWrite();
}

void tft_fill_screen(uint32_t color)
{
    lcd.fillScreen(convert_color(color));
}

void tft_draw_line(int16_t x0, int16_t y0, int16_t x1, int16_t y1, uint32_t color)
{
    lcd.drawLine(x0, y0, x1, y1, convert_color(color));
}

void tft_set_text_color(uint32_t color)
{
    lcd.setTextColor(convert_color(color));
}

void tft_set_text_size(uint32_t size)
{
    lcd.setTextSize(size);
}

void tft_set_cursor(int16_t x, int16_t y)
{
    lcd.setCursor(x, y);
}

void tft_print_text(const uint8_t *text)
{
    lcd.print((const char *)text);
}

void tft_draw_rect(int16_t x, int16_t y, int16_t w, int16_t h, uint32_t color)
{
    debug_println(3, "Drawing rectangle outline");
    lcd.drawRect(x, y, w, h, convert_color(color));
}

void tft_fill_rect(int16_t x, int16_t y, int16_t w, int16_t h, uint32_t color)
{
    debug_println(3, "Filling rectangle");
    lcd.fillRect(x, y, w, h, convert_color(color));
}

void tft_draw_rgb_bitmap(int16_t x, int16_t y, const uint16_t *bitmap, int16_t w, int16_t h)
{
    debug_println(3, "Drawing RGB bitmap");

    // Check if bitmap pointer is valid
    if (!bitmap)
    {
        debug_println(0, "Bitmap pointer is null");
        return;
    }

    // Check if dimensions are valid
    if (w <= 0 || h <= 0)
    {
        debug_println(0, "Invalid bitmap dimensions");
        return;
    }

    // Draw the bitmap
    lcd.pushImage(x, y, w, h, bitmap);

    debug_println(3, "Bitmap drawn successfully");
}

// Draw transaction function that takes a callback function
void draw_transaction(void (*callback)())
{
    lcd.beginTransaction();
    callback();
    lcd.endTransaction();
}

// Draw a button on the screen
extern "C" bool lcd_draw_button(int x, int y, int w, int h, const char *label, unsigned long color, unsigned long text_color)
{
    // Draw button background
    lcd.fillRoundRect(x, y, w, h, 10, color);
    // Draw button border
    lcd.drawRoundRect(x, y, w, h, 10, TFT_WHITE);

    // Calculate text position for centering
    int textWidth = strlen(label) * 12; // Approximate width based on font size
    int textX = x + (w - textWidth) / 2;
    int textY = y + (h - 16) / 2; // Assuming 16 is the height of the text

    // Draw button label with explicit settings
    lcd.setTextColor(text_color);
    lcd.setTextSize(2);
    lcd.setCursor(textX, textY);
    lcd.print(label);

    return true;
}

// Function to get the screen width
extern "C" uint32_t lcd_get_width()
{
    return lcd.width();
}

// Function to get the screen height
extern "C" uint32_t lcd_get_height()
{
    return lcd.height();
}

// Function to begin a transaction
extern "C" void lcd_begin_transaction()
{
    lcd.beginTransaction();
}

// Function to end a transaction
extern "C" void lcd_end_transaction()
{
    lcd.endTransaction();
}

// Function to draw a rectangle outline
extern "C" void lcd_draw_rect(int16_t x, int16_t y, int16_t w, int16_t h, uint32_t color)
{
    tft_draw_rect(x, y, w, h, color);
}

// Function to fill a rectangle with a color
extern "C" void lcd_fill_rect(int16_t x, int16_t y, int16_t w, int16_t h, uint32_t color)
{
    tft_fill_rect(x, y, w, h, color);
}

// Function to draw a circle outline
void tft_draw_circle(int16_t x, int16_t y, int16_t r, uint32_t color)
{
    debug_println(3, "Drawing circle outline");
    lcd.drawCircle(x, y, r, convert_color(color));
}

// Function to fill a circle with a color
void tft_fill_circle(int16_t x, int16_t y, int16_t r, uint32_t color)
{
    debug_println(3, "Filling circle");
    lcd.fillCircle(x, y, r, convert_color(color));
}

// Function to draw a circle outline
extern "C" void lcd_draw_circle(int16_t x, int16_t y, int16_t r, uint32_t color)
{
    tft_draw_circle(x, y, r, color);
}

// Function to fill a circle with a color
extern "C" void lcd_fill_circle(int16_t x, int16_t y, int16_t r, uint32_t color)
{
    tft_fill_circle(x, y, r, color);
}
