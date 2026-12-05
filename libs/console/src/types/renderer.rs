use core::cmp::{max, min};

use graphics::{
    drawing::{bgra::Bgra, surface::Surface},
    primitives::rect::{Point, Rect},
    text::{
        font::{Font, Px},
        renderer::FontRenderer,
    },
};

use crate::types::{ansi::Ansi16, cell::Cell, cursor::Cursor, grid::Grid, terminal::Terminal};

pub struct ConsoleRenderer {
    surface: Surface,
    renderer: FontRenderer,
    cell_height: u16,
    cell_width: u16,
    palette: Palette,
}
pub struct Palette {
    bg: Ansi16,
    fg: Ansi16,
}
impl Default for Palette {
    fn default() -> Self {
        Self {
            bg: Ansi16::Black,
            fg: Ansi16::White,
        }
    }
}
pub const CELL_HEIGHT: usize = 16;
pub const CELL_WIDTH: usize = 8;

impl ConsoleRenderer {
    pub fn new(font: &'static dyn Font, cols: usize, rows: usize, scale: usize) -> Self {
        let cell_height = CELL_HEIGHT * scale;
        let cell_width = CELL_WIDTH * scale;
        let surface = Surface::new(cols * cell_width, rows * cell_height, cols * CELL_WIDTH);
        let renderer = FontRenderer::new(font);
        Self {
            cell_height: cell_height as u16,
            cell_width: cell_width as u16,
            palette: Palette::default(),
            surface,
            renderer,
        }
    }
    pub fn draw_cell(&mut self, cy: usize, cx: usize, cell: &Cell, scale: usize) {
        // fill bg
        let bg_col = cell.bg.unwrap_or(self.palette.bg).bgra();
        let text_col = cell.style.color.unwrap_or(self.palette.fg).bgra();

        let x = (cx * self.cell_width as usize * scale) as isize;
        let y = (cy * self.cell_height as usize * scale) as isize;

        self.surface.fill_rect_raw(
            x,
            y,
            self.cell_width as usize * scale,
            self.cell_height as usize * scale,
            bg_col,
        );
        self.renderer
            .draw_char(&mut self.surface, cell.char, x, y, text_col, Px(16));
    }
    /// draws all dirty cells in the grid and marks them clean. Returns the Rect that bounds drawn cells.
    pub fn draw_dirty(&mut self, grid: &mut Grid) -> Option<Rect> {
        let mut min_y = grid.height;
        let mut max_y = 0;
        let mut dirty = false;
        let scale = grid.scale();
        for row in 0..grid.height {
            if grid.is_dirty(row) {
                dirty = true;
                if row < min_y {
                    min_y = row;
                }
                if row > max_y {
                    max_y = row;
                }
                for x in 0..grid.width {
                    let Some(cell) = grid.mut_cell(x, row) else {
                        continue;
                    };
                    self.draw_cell(row, x, cell, scale);
                }
            }
            grid.clean(row);
        }
        if dirty {
            Some(Rect::new(
                0,
                (min_y * self.cell_height as usize * scale) as isize,
                grid.width * self.cell_width as usize * scale,
                (max_y - min_y + 1) * self.cell_height as usize * scale,
            ))
        } else {
            None
        }
    }
    pub fn draw_all(&mut self, grid: &Grid) {
        for row in 0..grid.height {
            for x in 0..grid.width {
                let Some(cell) = grid.cell(x, row) else {
                    continue;
                };
                self.draw_cell(row, x, cell, grid.scale());
            }
        }
    }
    pub fn draw_cursor(&mut self, cursor: &Cursor, scale: usize) {
        let color = self.palette.fg.bgra().with_alpha(128);
        self.surface.fill_rect_raw(
            (cursor.x * self.cell_width as usize * scale) as isize,
            (cursor.y * self.cell_height as usize * scale) as isize,
            self.cell_width as usize * scale,
            self.cell_height as usize * scale,
            color,
        );
    }
    /// Copies the portion of the surface image overlapping `rect` to the `framebuffer`.
    pub fn present(&self, framebuffer: &mut [Bgra], rect: Rect) {
        let size = self.surface.size();
        let irec = rect.intersection(Rect::new(0, 0, size.x as usize, size.y as usize));
        let slice = self.surface.slice(irec);

        for row in 0..irec.h {
            let srcs = row * irec.w;
            let srce = srcs + irec.w;
            let dsts = (irec.y as usize + row) * size.x as usize + irec.x as usize;
            let dste = dsts + irec.w;

            framebuffer[dsts..dste].copy_from_slice(&slice[srcs..srce]);
        }
    }
}
