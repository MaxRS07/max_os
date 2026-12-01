use core::iter::Filter;

use crate::drawing::format::ColorFormat;

pub struct Texture2D {
    width: usize,
    height: usize,
    format: ColorFormat,
    min_filter: FilterMode,
    mag_filter: FilterMode,
    wrap_u: WrapMode,
    wrap_v: WrapMode,
    mip_levels: u8,
}
impl Texture2D {
    pub fn set_sampling(
        &mut self,
        min_filter: FilterMode,
        mag_filter: FilterMode,
        wrap_u: WrapMode,
        wrap_v: WrapMode,
    ) {
        self.min_filter = min_filter;
        self.mag_filter = mag_filter;
        self.wrap_u = wrap_u;
        self.wrap_v = wrap_v;
    }
    pub fn destroy(&mut self) {}
}
enum WrapMode {
    Clamp,
    Repeat,
}
enum FilterMode {
    Linear,
    Clamp,
}
