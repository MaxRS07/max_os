#[derive(Clone, Copy, Default, Debug)]
pub struct Bgr {
    pub b: u8,
    pub g: u8,
    pub r: u8,
}

impl Bgr {
    pub fn new(b: u8, g: u8, r: u8) -> Self {
        Bgr { b, g, r }
    }
    /// Makes a color from bgra values 0..1
    pub fn from_f32(b: f32, g: f32, r: f32) -> Self {
        let b = (b * 255f32) as u8;
        let g = (g * 255f32) as u8;
        let r = (r * 255f32) as u8;
        Bgr { b, g, r }
    }
}
