use crate::text::font::{Font, GlyphId};

/// Font struct for bitmap fonts
pub struct BitmapFont {
    width: u16,
    height: u16,
    /// packed font bitmap data 1bpp
    pub glyphs: &'static [u8],
    pub asc: i16,
    pub map: fn(char) -> Option<u32>,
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
        Some(GlyphId((self.map)(ch)?))
    }

    fn glyph_data(
        &self,
        id: super::font::GlyphId,
        size: super::font::Px,
    ) -> super::font::GlyphData {
        todo!()
    }

    fn rasterize<'a>(
        &'a self,
        id: super::font::GlyphId,
        size: super::font::Px,
        scratch: &'a mut [u8],
    ) -> Option<super::font::RasterGlyph<'a>> {
        todo!()
    }
}
