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
    pub fn new(font: &'static dyn Font, cols: usize, rows: usize) -> Self {
        let surface = Surface::new(cols * CELL_WIDTH, rows * CELL_HEIGHT, 0);
        let renderer = FontRenderer::new(font);
        Self {
            cell_height: 16,
            cell_width: 8,
            palette: Palette::default(),
            surface,
            renderer,
        }
    }
    pub fn draw_cell(&mut self, cy: usize, cx: usize, cell: &Cell) {
        // fill bg
        let bg_col = cell.bg.unwrap_or(self.palette.bg).bgra();
        self.surface
            .fill_rect_raw(cx as isize, cy as isize, CELL_WIDTH, CELL_HEIGHT, bg_col);
        self.renderer.draw_char(
            &mut self.surface,
            cell.char,
            cx as isize,
            cy as isize,
            cell.style.color.bgra(),
            Px(16),
        );
    }
    /// draws all dirty cells in the grid and marks them clean. Returns the Rect that bounds drawn cells.
    pub fn draw_dirty(&mut self, grid: &mut Grid) -> Option<Rect> {
        let mut min_y = grid.height;
        let mut max_y = 0;
        let mut dirty = false;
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
                    self.draw_cell(row, x, cell);
                }
            }
            grid.clean(row);
        }
        if dirty {
            Some(Rect::new(
                0,
                min_y as isize,
                grid.width,
                max_y.saturating_sub(min_y),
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
                self.draw_cell(row, x, cell);
            }
        }
    }
    pub fn draw_cursor(&mut self, cursor: &Cursor) {
        let color = self.palette.fg.bgra().with_alpha(128);
        self.surface.fill_rect_raw(
            cursor.x as isize,
            cursor.y as isize,
            self.cell_width as usize,
            self.cell_height as usize,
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
            let srce = (row + 1) * irec.w;
            let dsts = irec.y * size.x + ;
            let dste = 
        }

        let offset = rect.position();
    }

    pub fn resize(&mut self, cols: usize, rows: usize) {
        // old surface is dropped here
        self.surface = Surface::new(cols * CELL_WIDTH, rows * CELL_HEIGHT, 0);
    }
}
