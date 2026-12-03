use crate::text::font::{Coverage, Font, GlyphId, RasterGlyph};

/// Font struct for bitmap fonts
pub struct BitmapFont {
    pub width: u16,
    pub height: u16,
    /// packed font bitmap data 1bpp
    pub glyphs: &'static [u8],
    pub asc: i16,
    pub mapping: GlyphMap,
}

impl Font for BitmapFont {
    fn data(&self, size: super::font::Px) -> super::font::FontData {
        super::font::FontData {
            asc: self.asc,
            desc: 0,
            line_gap: 0,
        }
    }

    fn glyph_id(&self, ch: char) -> Option<super::font::GlyphId> {
        Some(GlyphId(self.mapping.map(ch)?))
    }

    fn glyph_data(
        &self,
        id: super::font::GlyphId,
        size: super::font::Px,
    ) -> super::font::GlyphData {
        super::font::GlyphData {
            width: self.width,
            height: self.height,
            bear_x: 0,
            bear_y: 0,
            adv: self.width as i16,
        }
    }

    fn rasterize<'a>(
        &'a self,
        id: super::font::GlyphId,
        size: super::font::Px,
        scratch: &'a mut [u8],
    ) -> Option<super::font::RasterGlyph<'a>> {
        let data = self.glyph_data(id, size);
        let row = (self.width as usize + 7) / 8;
        let glyph_size = row * self.height as usize;
        let start = id.0 as usize * glyph_size;
        let bytes = self.glyphs.get(start..start + glyph_size)?;
        let coverage = Coverage::Mono { bytes, stride: row };
        Some(RasterGlyph { data, coverage })
    }
}

pub enum GlyphMap {
    CP437,
    Custom(fn(char) -> Option<u32>),
}
impl GlyphMap {
    pub fn map(&self, c: char) -> Option<u32> {
        match self {
            Self::CP437 => cp437_map(c),
            Self::Custom(map) => map(c),
        }
    }
}
pub fn cp437_map(c: char) -> Option<u32> {
    let c = c as u32;
    (c < 0x80).then_some(c)
}
