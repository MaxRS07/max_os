use core::cmp::{max, min};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}
impl Point {
    pub fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: isize,
    pub y: isize,
    pub w: usize,
    pub h: usize,
}

impl Rect {
    pub const ZERO: Self = Self::new(0, 0, 0, 0);
    pub const fn new(x: isize, y: isize, w: usize, h: usize) -> Self {
        Self { x, y, w, h }
    }
    pub fn intersects(&self, b: Self) -> bool {
        self.intersection(b) == Self::ZERO
    }
    pub fn intersection(&self, b: Self) -> Self {
        let Point { x: x2_a, y: y2_a } = self.bottom_right();
        let Point { x: x2_b, y: y2_b } = self.bottom_right();

        let x1 = max(self.x, b.x);
        let y1 = max(self.y, b.y);
        let x2 = min(x2_a, x2_b);
        let y2 = min(y2_a, y2_b);

        if x1 < x2 && y1 < y2 {
            let width = x2 - x1;
            let height = y2 - y1;
            Rect::new(x1, y1, width as usize, height as usize)
        } else {
            Rect::ZERO
        }
    }
    pub fn position(&self) -> Point {
        Point::new(self.x, self.y)
    }
    pub fn bottom_right(&self) -> Point {
        Point::new(self.x + self.w as isize, self.y + self.h as isize)
    }
}
