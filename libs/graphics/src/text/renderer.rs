use alloc::string::String;

use crate::{
    drawing::{bgra::Bgra, surface::Surface},
    text::font::{Coverage, Font, GlyphId, Px, RasterGlyph},
};

pub struct FontRenderer {
    font: &'static dyn Font,
}

impl FontRenderer {
    pub fn new(font: &'static dyn Font) -> Self {
        FontRenderer { font }
    }
    pub fn draw_text(
        &self,
        surface: &mut Surface,
        text: &str,
        x: isize,
        y: isize,
        col: Bgra,
        size: Px,
    ) {
        let mut px = x;
        let mut py = y;

        for ch in text.chars() {
            if ch == '\n' {
                px = x;
                py += self.font.data(size).line_gap as isize;
                continue;
            }

            let Some(glyph_id) = self.font.glyph_id(ch) else {
                continue;
            };

            px += self.draw_glyph(surface, glyph_id, px, py, col, size);
        }
    }

    pub fn draw_char(
        &self,
        surface: &mut Surface,
        c: char,
        x: isize,
        y: isize,
        col: Bgra,
        size: Px,
    ) {
        let Some(glyph_id) = self.font.glyph_id(c) else {
            return;
        };
        self.draw_glyph(surface, glyph_id, x, y, col, size);
    }

    pub fn draw_glyph(
        &self,
        surface: &mut Surface,
        glyph_id: GlyphId,
        px: isize,
        py: isize,
        col: Bgra,
        size: Px,
    ) -> isize {
        let Some(glyph) = self.font.rasterize(glyph_id, size, &mut []) else {
            return 0;
        };

        let width = glyph.data.width as usize;
        let height = glyph.data.height as usize;

        match glyph.coverage {
            Coverage::Mono { bytes, stride } => {
                surface.blit_mono(bytes, stride, width, height, px, py, col);
            }
            Coverage::Alpha { data, stride } => {
                surface.blit_alpha(data, width, height, px, py, |b| col.with_alpha(b));
            }
        }

        glyph.data.adv as isize
    }
}
