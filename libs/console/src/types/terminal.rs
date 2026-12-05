use core::fmt::Write;

use alloc::{string::String, vec::Vec};
use collections::bitmap::Bitmap;
use graphics::primitives::rect::Rect;

use crate::types::{
    cell::Cell,
    cursor::Cursor,
    grid::Grid,
    renderer::{CELL_HEIGHT, CELL_WIDTH},
};

pub struct Terminal {
    grid: Grid,
    cursor: Cursor,
}

impl Terminal {
    pub fn new(width: usize, height: usize) -> Self {
        Terminal {
            grid: Grid::new(width, height, 1),
            cursor: Cursor::default(),
        }
    }
    /// returns a mut ref to the cell at the cursor position
    pub fn mut_curr_cell(&mut self) -> &mut Cell {
        self.grid.mut_cell(self.cursor.x, self.cursor.y).unwrap()
    }
    pub fn write_char(&mut self, c: char) {
        match c {
            '\n' => self.newline(),
            '\r' => self.cursor.x = 0,
            '\t' => {}
            '\x08' => self.cursor.x = self.cursor.x.saturating_sub(1),
            _ => {
                if self.cursor.x >= self.grid.width {
                    self.newline();
                }
                let style = self.cursor.style;
                let cell = self.mut_curr_cell();
                cell.char = c;
                cell.style = style;
                self.grid.set_dirty(self.cursor.y);
                self.cursor.x += 1;
            }
        }
    }
    pub fn grid_mut(&mut self) -> &mut Grid {
        &mut self.grid
    }
    pub fn cursor(&self) -> &Cursor {
        &self.cursor
    }
    fn newline(&mut self) {
        self.cursor.x = 0;
        if self.cursor.y + 1 < self.grid.height {
            self.cursor.y += 1;
        } else {
            self.grid.shift_drain(1);
        }
    }
    pub fn cursor_rect(&self) -> Rect {
        let scale = self.grid.scale();
        let w = CELL_WIDTH * scale;
        let h = CELL_HEIGHT * scale;
        let x = self.cursor.x * w;
        let y = self.cursor.y * h;
        Rect::new(x as isize, y as isize, w, h)
    }
}

impl Write for Terminal {
    fn write_char(&mut self, c: char) -> core::fmt::Result {
        self.write_char(c);
        Ok(())
    }
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for c in s.chars() {
            self.write_char(c);
        }
        Ok(())
    }
    fn write_fmt(&mut self, args: core::fmt::Arguments<'_>) -> core::fmt::Result {
        let mut string = String::new();
        write!(&mut string, "{}", args)?;
        self.write_str(&string)
    }
}
