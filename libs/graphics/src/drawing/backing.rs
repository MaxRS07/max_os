use alloc::vec::Vec;

pub struct TextureBacking {
    buffer: Vec<u8>,
}

struct TextureHandle {
    id: u32,
    generation: u32,
}
impl TextureHandle {
    pub fn is_valid(&self) -> bool {
        self.id != 0
    }
    pub fn empty() -> Self {
        Self {
            id: 0,
            generation: 0,
        }
    }
}
