use graphics::{
    drawing::surface::Surface,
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
            .fill_rect(cx, cy, CELL_WIDTH, CELL_HEIGHT, bg_col);
        self.renderer.draw_char(
            &mut self.surface,
            cell.char,
            cx as isize,
            cy as isize,
            cell.style.color.bgra(),
            Px(16),
        );
    }
    pub fn draw_dirty(&mut self, grid: &mut Grid) -> Option<(usize, usize, usize, usize)> {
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
            Some((0, min_y, grid.width, max_y.saturating_sub(min_y)))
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
        self.surface.fill_rect(
            cursor.x,
            cursor.y,
            self.cell_width as usize,
            self.cell_height as usize,
            color,
        );
    }
    pub fn present(&self, framebuffer: &mut [u8], rect: )

    pub fn resize(&mut self, cols: usize, rows: usize) {

    }
}
