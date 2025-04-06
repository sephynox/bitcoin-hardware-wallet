/*******************************************************************************
 * Touch functionality using LGFX library
 ******************************************************************************/

#ifndef TOUCH_H
#define TOUCH_H

#include <Arduino.h>

// Global variables
extern int touch_last_x, touch_last_y;

// Function declarations
void touch_init();
bool touch_has_signal();
bool touch_touched();
bool touch_released();

// Additional touch functions for Rust integration
extern "C"
{
  bool touch_draw_button(int x, int y, int w, int h, const char *label, unsigned long color, unsigned long text_color);
  bool touch_is_button_pressed(int x, int y, int w, int h, int touch_x, int touch_y);
  int touch_get_last_x();
  int touch_get_last_y();
}

// Additional touch functions
bool touch_get_point(int *x, int *y);
int touch_get_points(int *x_array, int *y_array, int max_points);

#endif // TOUCH_H
