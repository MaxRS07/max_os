use graphics::{
    drawing::{bgra::Bgra, surface::Surface},
    text::{fonts::modernos::PC_FACE_MODERNDOS, renderer::FontRenderer},
};

use crate::types::{renderer::ConsoleRenderer, terminal::Terminal};

pub struct Console {
    pub terminal: Terminal,
    renderer: ConsoleRenderer,
}

impl Console {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            terminal: Terminal::new(width, height),
            renderer: ConsoleRenderer::new(&PC_FACE_MODERNDOS, width, height),
        }
    }
    pub fn draw(&mut self, buffer: &mut [Bgra]) {
        let grid = self.terminal.grid_mut();
        if let Some(bounds) = self.renderer.draw_dirty(grid) {
            self.renderer.draw_cursor(self.terminal.cursor());
            self.renderer.present(buffer, bounds);
        }
    }
}
