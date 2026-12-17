use gpui::{Rgba, rgb, rgba};

pub use scheduli_core::palette::*;

pub fn c(hex: u32) -> Rgba {
    rgb(hex)
}

pub fn ca(hex_rgba: u32) -> Rgba {
    rgba(hex_rgba)
}

