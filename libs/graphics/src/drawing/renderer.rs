use crate::drawing::{
    backing::{TextureBacking, TextureEntry},
    format::ColorFormat,
    texture::Texture2D,
};

pub trait Renderer2D {
    fn create_texture(&mut self, info: Texture2D, backing: TextureBacking) -> u32;
    fn create_render_target(
        &mut self,
        w: usize,
        h: usize,
        format: ColorFormat,
        usage: u32,
        data: *const u8,
    );
    fn entry(&self, id: u32) -> &TextureEntry;
    fn mut_entry(&mut self, id: u32) -> &mut TextureEntry;
}
