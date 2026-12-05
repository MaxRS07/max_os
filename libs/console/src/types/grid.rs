use core::debug_assert;

use alloc::{
    collections::VecDeque,
    vec::{self, Vec},
};
use collections::bitmap::Bitmap;

use crate::types::{cell::Cell, cursor::Cursor};

pub struct Grid {
    /// Width in cells
    pub width: usize,
    /// Height in cells
    pub height: usize,
    scale: usize,
    /// width * height cells
    cells: VecDeque<Cell>,
    /// track which lines need to be rerendered
    dirty: Bitmap<[u64; 6]>,
}

impl Grid {
    pub fn new(width: usize, height: usize, scale: usize) -> Self {
        Grid {
            width,
            height,
            cells: alloc::vec![Cell::default(); width * height].into(),
            dirty: Bitmap::new([0; 6], 384),
            scale: 1,
        }
    }
    pub fn mut_cell(&mut self, x: usize, y: usize) -> Option<&mut Cell> {
        let index = self.coord_index(x, y)?;
        self.cells.get_mut(index)
    }
    pub fn cell(&self, x: usize, y: usize) -> Option<&Cell> {
        let index = self.coord_index(x, y)?;
        self.cells.get(index)
    }
    fn coord_index(&self, x: usize, y: usize) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(y * self.width + x)
    }
    /// Shifts the console `n` lines up, removing overflow.
    pub fn shift_drain(&mut self, n: usize) {
        let len = self.cells.len();
        if n == 0 || len == 0 {
            return;
        }

        if n * self.width >= len {
            for item in self.cells.iter_mut() {
                *item = Cell::default();
            }
            return;
        }

        self.cells.rotate_right(n * self.width);
        for item in self.cells.iter_mut().take(n * self.width) {
            *item = Cell::default();
        }
    }
    pub fn is_dirty(&self, y: usize) -> bool {
        self.dirty.is_used(y)
    }
    pub fn set_dirty(&mut self, y: usize) {
        self.dirty.set_used(y);
    }
    pub fn clean(&mut self, y: usize) {
        self.dirty.set_free(y);
    }
    pub fn clean_all(&mut self) {
        self.dirty.clear();
    }
    pub fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        debug_assert!(
            width * height > 0,
            "Width and height must be greater than 0"
        );
        self.cells.resize(width * height, Cell::default());
    }

    pub fn rescale(&mut self, scale: usize) {
        let width = (self.width * self.scale) / scale;
        let height = (self.height * self.scale) / scale;
        self.scale = scale;
        self.resize(width, height);
    }
    pub fn scale(&self) -> usize {
        self.scale
    }
}
