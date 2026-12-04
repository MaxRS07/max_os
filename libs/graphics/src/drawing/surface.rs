use core::cmp::min;

use alloc::vec::Vec;

use crate::{
    drawing::{bgra::Bgra, format::ColorFormat},
    primitives::rect::{Point, Rect},
};

pub struct Surface {
    width: usize,
    height: usize,
    stride: usize,
    data: Vec<Bgra>,
}

impl Surface {
    pub fn size(&self) -> Point {
        Point::new(self.width as isize, self.height as isize)
    }
    pub fn new(width: usize, height: usize, stride: usize) -> Self {
        debug_assert!(
            stride >= width,
            "Stride must be greater than or equal to width"
        );
        let data = alloc::vec![Bgra::default(); width * height];
        Self {
            width,
            height,
            stride,
            data,
        }
    }
    pub fn from_buffer(data: &[Bgra], width: usize, height: usize, stride: usize) -> Self {
        let data = data.into();
        Self {
            width,
            height,
            stride,
            data,
        }
    }
    pub fn fill_rect_raw(&mut self, x: isize, y: isize, w: usize, h: usize, color: Bgra) {
        let x1 = x.clamp(0, self.width as isize) as usize;
        let y1 = y.clamp(0, self.height as isize) as usize;
        let x2 = (x.saturating_add(w.min(isize::MAX as usize) as isize))
            .clamp(0, self.width as isize) as usize;
        let y2 = (y.saturating_add(h.min(isize::MAX as usize) as isize))
            .clamp(0, self.height as isize) as usize;
        for py in y1..y2 {
            let start = self.get_pos(x1, py);
            let end = self.get_pos(x2, py);
            self.data[start..end].fill(color);
        }
    }
    pub fn fill_rect(&mut self, rect: Rect, color: Bgra) {
        self.fill_rect_raw(rect.x, rect.y, rect.w, rect.h, color);
    }
    pub fn blit(&mut self, src: &Surface, dx: isize, dy: isize) {
        let sx = (-dx).max(0) as usize;
        let sy = (-dy).max(0) as usize;
        let d_x = dx.max(0) as usize;
        let d_y = dy.max(0) as usize;

        if d_x >= self.width || d_y >= self.height || sx >= src.width || sy >= src.height {
            return;
        }

        let w = (src.width - sx).min(self.width - d_x);
        let h = (src.height - sy).min(self.height - d_y);

        for row in 0..h {
            let s = (sy + row) * src.stride + sx;
            let d = (d_y + row) * self.stride + d_x;
            self.data[d..d + w].copy_from_slice(&src.data[s..s + w]);
        }
    }
    pub fn blit_mono(
        &mut self,
        src: &[u8],
        src_stride: usize,
        width: usize,
        height: usize,
        dx: isize,
        dy: isize,
        color: Bgra,
    ) {
        let row_bytes = width.div_ceil(8);

        let sx = (-dx).max(0) as usize;
        let sy = (-dy).max(0) as usize;
        let d_x = dx.max(0) as usize;
        let d_y = dy.max(0) as usize;

        if !self.check_blit(src.len(), width, height, dx, dy, row_bytes, src_stride) {
            return;
        }

        let copy_w = width.saturating_sub(sx).min(self.width.saturating_sub(d_x));
        let copy_h = height
            .saturating_sub(sy)
            .min(self.height.saturating_sub(d_y));

        for row in 0..copy_h {
            let src_y = sy + row;
            let src_row_start = src_y * src_stride;
            let src_row = &src[src_row_start..src_row_start + row_bytes];
            let dst_start = (d_y + row) * self.stride + d_x;

            for x in 0..copy_w {
                let src_x = sx + x;
                let byte = src_row[src_x / 8];
                let mask = 0x80 >> (src_x % 8); // MSB-first; use `1 << (src_x % 8)` for LSB-first

                if (byte & mask) != 0 {
                    self.data[dst_start + x] = color;
                }
            }
        }
    }
    pub fn blit_alpha<F>(
        &mut self,
        src: &[u8],
        width: usize,
        height: usize,
        dx: isize,
        dy: isize,
        color: F,
    ) where
        F: Fn(u8) -> Bgra,
    {
        let row_bytes = width.div_ceil(8);

        let sx = (-dx).max(0) as usize;
        let sy = (-dy).max(0) as usize;
        let d_x = dx.max(0) as usize;
        let d_y = dy.max(0) as usize;

        if sx >= width || sy >= height || d_x >= self.width || d_y >= self.height {
            return;
        }

        let copy_w = width.saturating_sub(sx).min(self.width.saturating_sub(d_x));
        let copy_h = height
            .saturating_sub(sy)
            .min(self.height.saturating_sub(d_y));

        for row in 0..copy_h {
            let src_y = sy + row;
            let src_row = &src[src_y * row_bytes..(src_y + 1) * row_bytes];
            let dst_start = (d_y + row) * self.stride + d_x;

            for x in 0..copy_w {
                let src_x = sx + x;
                let byte = src_row[src_x];
                let color = color(byte);
                self.data[dst_start + x] = color;
            }
        }
    }
    pub fn slice(&self, rect: Rect) -> Vec<Bgra> {
        let Point { x, y } = self.size();
        let xs = rect.x.clamp(0, x) as usize;
        let ys = rect.y.clamp(0, y) as usize;
        let xe = (rect.x + rect.w as isize).clamp(0, x) as usize;
        let ye = (rect.y + rect.h as isize).clamp(0, y) as usize;

        let cw = xe.saturating_sub(xs);
        let ch = ye.saturating_sub(ys);

        let size = cw * ch;

        let mut buffer = alloc::vec![Bgra::default(); size];

        for row in ys..ye {
            let start = self.get_pos(xs, row);
            let end = self.get_pos(xe, row);
            let slice = &self.data[start..end];
            let buf_start = (row - ys) * cw;
            let buf_end = (row + 1 - ys) * cw;
            buffer[buf_start..buf_end].copy_from_slice(slice);
        }
        buffer
    }
    fn get_pos(&self, x: usize, y: usize) -> usize {
        y * self.stride + x
    }
    fn check_blit(
        &self,
        length: usize,
        width: usize,
        height: usize,
        dx: isize,
        dy: isize,
        row_bytes: usize,
        stride: usize,
    ) -> bool {
        let sx = (-dx).max(0) as usize;
        let sy = (-dy).max(0) as usize;
        let d_x = dx.max(0) as usize;
        let d_y = dy.max(0) as usize;
        !(width == 0
            || height == 0
            || self.width == 0
            || self.height == 0
            || sx >= width
            || sy >= height
            || d_x >= self.width
            || d_y >= self.height
            || stride < row_bytes
            || length < height.saturating_mul(stride))
    }
}
