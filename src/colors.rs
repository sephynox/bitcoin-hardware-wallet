#![allow(dead_code)]

use crate::debug_println;

// Match LovyanGFX library color definitions
pub const BLACK: u16 = 0x0000;
pub const NAVY: u16 = 0x000F;
pub const DARKGREEN: u16 = 0x03E0;
pub const DARKCYAN: u16 = 0x03EF;
pub const MAROON: u16 = 0x7800;
pub const PURPLE: u16 = 0x780F;
pub const OLIVE: u16 = 0x7BE0;
pub const LIGHTGREY: u16 = 0xD69A;
pub const DARKGREY: u16 = 0x7BEF;
pub const BLUE: u16 = 0x001F;
pub const GREEN: u16 = 0x07E0;
pub const CYAN: u16 = 0x07FF;
pub const RED: u16 = 0xF800;
pub const MAGENTA: u16 = 0xF81F;
pub const YELLOW: u16 = 0xFFE0;
pub const WHITE: u16 = 0xFFFF;
pub const ORANGE: u16 = 0xFDA0;
pub const GREENYELLOW: u16 = 0xB7E0;
pub const PINK: u16 = 0xFE19;
pub const BROWN: u16 = 0x9A60;
pub const GOLD: u16 = 0xFEA0;
pub const SILVER: u16 = 0xC618;
pub const SKYBLUE: u16 = 0x867D;
pub const VIOLET: u16 = 0x915C;
pub const BTC_ORANGE: u16 = 0xFD40;

// Add debug function to print color values
pub fn debug_print_colors() {
    unsafe {
        debug_println(2, b"Color values:\0".as_ptr());
        debug_println(2, b"BLACK: 0x0000\0".as_ptr());
        debug_println(2, b"WHITE: 0xFFFF\0".as_ptr());
        debug_println(2, b"RED: 0xF800\0".as_ptr());
        debug_println(2, b"GREEN: 0x07E0\0".as_ptr());
        debug_println(2, b"BLUE: 0x001F\0".as_ptr());
        debug_println(2, b"BTC_ORANGE: 0xFD40\0".as_ptr());
    }
}
