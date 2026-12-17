use gpui::{Rgba, rgb, rgba};

// Exact Wedgewood palette from apps/web/src/styles/globals.css
pub const WEDGEWOOD_50: u32 = 0xf2f9f9;
pub const WEDGEWOOD_100: u32 = 0xddeff0;
pub const WEDGEWOOD_200: u32 = 0xbfe0e2;
pub const WEDGEWOOD_300: u32 = 0x92cace;
pub const WEDGEWOOD_400: u32 = 0x5faab1;
pub const WEDGEWOOD_500: u32 = 0x438e96;
pub const WEDGEWOOD_600: u32 = 0x3b757f;
pub const WEDGEWOOD_700: u32 = 0x356169;
pub const WEDGEWOOD_800: u32 = 0x325158;
pub const WEDGEWOOD_900: u32 = 0x2d464c;
pub const WEDGEWOOD_950: u32 = 0x1a2c32;

// Accent & semantic colors matching Tailwind classes in Scheduli web
pub const RED_300: u32 = 0xfca5a5;
pub const RED_400: u32 = 0xf87171;
pub const RED_800: u32 = 0x991b1b;

pub const BLUE_700: u32 = 0x1d4ed8;
pub const BLUE_800: u32 = 0x1e40af;

pub const GRAY_600: u32 = 0x4b5563;
pub const GRAY_900: u32 = 0x111827;

// Feature card icon badge backgrounds & foregrounds (About page)
pub const INDIGO_100: u32 = 0xe0e7ff;
pub const INDIGO_600: u32 = 0x4f46e5;
pub const GREEN_100: u32 = 0xdcfce7;
pub const GREEN_600: u32 = 0x16a34a;
pub const BLUE_100: u32 = 0xdbeafe;
pub const BLUE_600: u32 = 0x2563eb;
pub const YELLOW_100: u32 = 0xfef9c3;
pub const YELLOW_600: u32 = 0xca8a04;
pub const TEAL_100: u32 = 0xccfbf1;
pub const TEAL_600: u32 = 0x0d9488;

pub fn c(hex: u32) -> Rgba {
    rgb(hex)
}

pub fn ca(hex_rgba: u32) -> Rgba {
    rgba(hex_rgba)
}

