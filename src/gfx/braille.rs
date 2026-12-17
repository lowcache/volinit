//! Braille dot canvas: 2×4 dots per cell, per-cell brightness = brightest dot drawn.
use crate::theme;
use super::Surface;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

const BITS: [[u8; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];

pub struct Canvas {
    w: usize,
    h: usize,
    bits: Vec<u8>,
    lum: Vec<f32>,
}

impl Canvas {
    pub fn new(w: u16, h: u16) -> Self {
        let n = w as usize * h as usize;
        Self { w: w as usize, h: h as usize, bits: vec![0; n], lum: vec![0.0; n] }
    }
    pub fn plot(&mut self, x: i32, y: i32, b: f32) {
        if x < 0 || y < 0 || x as usize >= self.w * 2 || y as usize >= self.h * 4 {
            return;
        }
        let (cx, cy) = (x as usize / 2, y as usize / 4);
        let i = cy * self.w + cx;
        self.bits[i] |= BITS[x as usize % 2][y as usize % 4];
        if b > self.lum[i] {
            self.lum[i] = b;
        }
    }

}

impl Surface for Canvas {
    fn size(&self) -> (f32, f32) {
        ((self.w * 2) as f32, (self.h * 4) as f32)
    }

    /// DDA line with brightness interpolated end to end.
    fn line(&mut self, (x0, y0): (f32, f32), (x1, y1): (f32, f32), b0: f32, b1: f32) {
        let (dx, dy) = (x1 - x0, y1 - y0);
        let n = dx.abs().max(dy.abs()).ceil().max(1.0) as i32;
        if n > 4000 {
            return;
        }
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.plot((x0 + dx * t).round() as i32, (y0 + dy * t).round() as i32, b0 + (b1 - b0) * t);
        }
    }
}

impl Canvas {
    pub fn render(&self, area: Rect, buf: &mut Buffer) {
        for cy in 0..self.h.min(area.height as usize) {
            for cx in 0..self.w.min(area.width as usize) {
                let i = cy * self.w + cx;
                if self.bits[i] == 0 {
                    continue;
                }
                let ch = char::from_u32(0x2800 + self.bits[i] as u32).unwrap_or(' ');
                if let Some(cell) = buf.cell_mut((area.x + cx as u16, area.y + cy as u16)) {
                    cell.set_char(ch).set_fg(theme::wire(self.lum[i])).set_bg(theme::colors().bg);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plot_sets_braille_bits() {
        let mut c = Canvas::new(2, 1);
        c.plot(0, 0, 1.0);
        c.plot(1, 3, 0.5);
        c.plot(2, 0, 0.3);
        assert_eq!(c.bits[0], 0x01 | 0x80);
        assert_eq!(c.bits[1], 0x01);
        assert!((c.lum[0] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn out_of_bounds_ignored() {
        let mut c = Canvas::new(1, 1);
        c.plot(-1, 0, 1.0);
        c.plot(0, 9, 1.0);
        assert_eq!(c.bits[0], 0);
    }
}
