use core::cmp::min;

use alloc::vec::Vec;

use crate::drawing::{bgra::Bgra, format::ColorFormat};

pub struct Surface {
    width: usize,
    height: usize,
    stride: usize,
    data: Vec<Bgra>,
}

impl Surface {
    pub fn new(width: usize, height: usize, stride: usize) -> Self {
        debug_assert!(stride > width, "Stride must be greater than width");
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
    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: Bgra) {
        for py in y..y + h {
            let i: usize = self.get_pos(x, py);
            let jmax = self.get_pos(self.width, py);
            let j = min(jmax, x + w);
            self.data[i..j].fill(color);
        }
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
