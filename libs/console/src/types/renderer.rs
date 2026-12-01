use graphics::text::font::Font;

use crate::types::{ansi::Ansi16, cell::Color};

pub struct Renderer {
    font: &'static dyn Font,
    cell_size: u16,
    palette: Palette,
}
pub struct Palette {
    bg: Ansi16,
    fg: Ansi16,
    font: Ansi16,
}
impl Default for Palette {
    fn default() -> Self {
        Self {
            bg: Ansi16::Black,
            fg: Ansi16::Black,
            font: Ansi16::White,
        }
    }
}
impl Renderer {
    pub fn new(font: &'static dyn Font) -> Self {
        Self {
            font,
            cell_size: 8,
            palette: Palette::default(),
        }
    }
}
