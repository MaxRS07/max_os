// libs/graphics/src/text/font.rs

use crate::text::font_data::{FontData, PC_FACE_MODERNDOS_8X16_FONT_LIST};

pub const FONT_WIDTH: usize = 8;
pub const FONT_HEIGHT: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GlyphId(pub u32);

#[derive(Copy, Clone, Debug)]
pub struct Px(pub u16);

pub struct FontData {
    pub asc: i16,
    pub desc: i16,
    pub line_gap: i16,
}

pub struct GlyphData {
    pub width: u16,
    pub height: u16,
    pub bear_x: i16,
    pub bear_y: i16,
    pub adv: i16,
}

pub enum Coverage<'a> {
    /// Raw bitmap, on/off 1 bit per pixel
    Mono { bits: &'a [u8], stride: usize },
    /// Antialiased bitmap, 8 bits per pixel
    Alpha { data: &'a [u8], stride: usize },
}

pub struct RasterGlyph<'a> {
    pub data: GlyphData,
    pub coverage: Coverage,
}
pub trait Font {
    fn data(&self, size: Px) -> FontData;
    fn glyph_id(&self, ch: char) -> Option<GlyphId>;
    fn glyph_data(&self, id: GlyphId, size: Px) -> GlyphData;

    fn rasterize<'a>(
        &'a self,
        id: GlyphId,
        size: Px,
        scratch: &'a mut [u8],
    ) -> Option<RasterGlyph<'a>>;
    fn kerning(&self, a: GlyphId, b: GlyphId, size: Px) -> i16 {
        0
    }
}
