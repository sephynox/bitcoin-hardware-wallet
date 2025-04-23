#ifndef LCD_H
#define LCD_H

#include <LovyanGFX.hpp>
#include <lgfx/v1/platforms/esp32s3/Panel_RGB.hpp>
#include <lgfx/v1/platforms/esp32s3/Bus_RGB.hpp>
#include <TCA9534.h>
#include <driver/i2c.h>

// Define pins
#define TFT_BL 2

// Define screen dimensions
#define screenWidth 800
#define screenHeight 480

// LGFX class for display
class LGFX : public lgfx::LGFX_Device
{
public:
    lgfx::Bus_RGB _bus_instance;
    lgfx::Panel_RGB _panel_instance;
    lgfx::Touch_GT911 _touch_instance;

    LGFX(void);
};

// External declarations for global instances
extern LGFX lcd;
extern TCA9534 ioex;

// Function declarations
void driver_setup_lcd();

// Utility functions
uint16_t convert_color(uint32_t color);
void tft_start_write();
void tft_end_write();
void tft_fill_screen(uint32_t color);
void tft_draw_line(int16_t x0, int16_t y0, int16_t x1, int16_t y1, uint32_t color);
void tft_set_text_color(uint32_t color);
void tft_set_text_size(uint32_t size);
void tft_set_cursor(int16_t x, int16_t y);
void tft_print_text(const uint8_t *text);
void tft_draw_rect(int16_t x, int16_t y, int16_t w, int16_t h, uint32_t color);
void tft_fill_rect(int16_t x, int16_t y, int16_t w, int16_t h, uint32_t color);
void tft_draw_circle(int16_t x, int16_t y, int16_t r, uint32_t color);
void tft_fill_circle(int16_t x, int16_t y, int16_t r, uint32_t color);
void tft_draw_rgb_bitmap(int16_t x, int16_t y, const uint16_t *bitmap, int16_t w, int16_t h);
void tft_draw_jpg(int16_t x, int16_t y, const uint8_t *jpg_data, size_t jpg_size);
void draw_transaction(void (*callback)());

extern "C"
{
    bool lcd_draw_button(int x, int y, int w, int h, const char *label, unsigned long color, unsigned long text_color);
    uint32_t lcd_get_width();
    uint32_t lcd_get_height();
    void lcd_begin_transaction();
    void lcd_end_transaction();
    void lcd_draw_rect(int16_t x, int16_t y, int16_t w, int16_t h, uint32_t color);
    void lcd_fill_rect(int16_t x, int16_t y, int16_t w, int16_t h, uint32_t color);
    void lcd_draw_circle(int16_t x, int16_t y, int16_t r, uint32_t color);
    void lcd_fill_circle(int16_t x, int16_t y, int16_t r, uint32_t color);
}

// Draw transaction function

#endif // LCD_H
