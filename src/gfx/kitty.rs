//! Pixel surface shown through the kitty graphics protocol: anti-aliased (Wu) lines,
//! greyscale, transmitted as a temp file in /dev/shm and placed under the text layer.
use super::Surface;
use std::io::{self, Write};

pub struct Pixels {
    pub w: usize,
    pub h: usize,
    /// Stroke weight in pixels (scales with cell height on HiDPI).
    pub weight: i32,
    lum: Vec<f32>,
}

impl Pixels {
    pub fn new(w: usize, h: usize) -> Self {
        Self { w, h, weight: 1, lum: vec![0.0; w * h] }
    }

    fn plot(&mut self, x: i32, y: i32, a: f32) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return;
        }
        let i = y as usize * self.w + x as usize;
        self.lum[i] = (self.lum[i] + a * (1.0 - self.lum[i] * 0.5)).min(1.0);
    }

    /// Blank a rectangle (pixel units) so text placed there stays legible.
    pub fn clear(&mut self, x: usize, y: usize, w: usize, h: usize) {
        for yy in y.min(self.h)..(y + h).min(self.h) {
            let row = yy * self.w;
            self.lum[row + x.min(self.w)..row + (x + w).min(self.w)].fill(0.0);
        }
    }

    #[cfg(test)]
    pub fn rgb_bytes(&self) -> Vec<u8> {
        self.rgb()
    }

    /// Theme ink with alpha = luminance: empty pixels stay transparent over cell backgrounds.
    fn rgba(&self) -> Vec<u8> {
        let ratatui::style::Color::Rgb(r, g, b) = crate::theme::colors().fg else { unreachable!() };
        self.lum.iter().flat_map(|&l| [r, g, b, (l.clamp(0.0, 1.0).powf(0.8) * 255.0) as u8]).collect()
    }

    #[cfg(test)]
    fn rgb(&self) -> Vec<u8> {
        let ratatui::style::Color::Rgb(r, g, b) = crate::theme::colors().fg else { unreachable!() };
        self.lum
            .iter()
            .flat_map(|&l| {
                let v = l.clamp(0.0, 1.0).powf(0.8);
                [r, g, b].map(|c| (c as f32 * v) as u8)
            })
            .collect()
    }
}

fn fpart(x: f32) -> f32 {
    x - x.floor()
}

impl Surface for Pixels {
    fn size(&self) -> (f32, f32) {
        (self.w as f32, self.h as f32)
    }

    /// Xiaolin Wu line, brightness interpolated end to end.
    fn line(&mut self, (mut x0, mut y0): (f32, f32), (mut x1, mut y1): (f32, f32), mut b0: f32, mut b1: f32) {
        if !(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite()) {
            return;
        }
        let steep = (y1 - y0).abs() > (x1 - x0).abs();
        if steep {
            std::mem::swap(&mut x0, &mut y0);
            std::mem::swap(&mut x1, &mut y1);
        }
        if x0 > x1 {
            std::mem::swap(&mut x0, &mut x1);
            std::mem::swap(&mut y0, &mut y1);
            std::mem::swap(&mut b0, &mut b1);
        }
        let (dx, dy) = (x1 - x0, y1 - y0);
        let grad = if dx.abs() < 1e-6 { 1.0 } else { dy / dx };
        let (xs, xe) = (x0.round() as i32, x1.round() as i32);
        if xe - xs > 8000 {
            return;
        }
        let mut y = y0 + grad * (xs as f32 - x0);
        for x in xs..=xe {
            let t = if xe > xs { (x - xs) as f32 / (xe - xs) as f32 } else { 0.0 };
            let b = b0 + (b1 - b0) * t;
            let (yi, f) = (y.floor() as i32, fpart(y));
            let k = self.weight;
            for o in 0..k {
                let a = if o == 0 { 1.0 - f } else { 1.0 };
                let (p, q) = if steep { (yi + o, x) } else { (x, yi + o) };
                self.plot(p, q, b * a);
            }
            let (p, q) = if steep { (yi + k, x) } else { (x, yi + k) };
            self.plot(p, q, b * f);
            y += grad;
        }
    }
}

/// Whether the attached terminal speaks the kitty graphics protocol.
pub fn supported() -> bool {
    std::env::var_os("KITTY_WINDOW_ID").is_some() || std::env::var("TERM").is_ok_and(|t| t.contains("kitty"))
}

/// Cell size in pixels, from the tty's winsize.
pub fn cell_px() -> Option<(u16, u16)> {
    let ws = ratatui::crossterm::terminal::window_size().ok()?;
    if ws.width == 0 || ws.height == 0 || ws.columns == 0 || ws.rows == 0 {
        return None;
    }
    Some((ws.width / ws.columns, ws.height / ws.rows))
}

pub const IMAGE_ID: u32 = 7330;

fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Transmit + place the image at cell (col, row) spanning (cols, rows), under the text.
pub fn place(out: &mut impl Write, px: &Pixels, col: u16, row: u16, cols: u16, rows: u16, seq: u64) -> io::Result<()> {
    let path = format!("/dev/shm/tty-graphics-protocol-volinit-{}-{}", std::process::id(), seq % 4);
    std::fs::write(&path, px.rgba())?;
    write!(
        out,
        "\x1b7\x1b[{};{}H\x1b_Ga=T,f=32,t=t,s={},v={},i={IMAGE_ID},p=1,q=2,C=1,z=-1,c={cols},r={rows};{}\x1b\\\x1b8",
        row + 1,
        col + 1,
        px.w,
        px.h,
        b64(path.as_bytes())
    )
}

pub fn remove(out: &mut impl Write) -> io::Result<()> {
    write!(out, "\x1b_Ga=d,d=I,i={IMAGE_ID},q=2\x1b\\")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_rfc4648() {
        assert_eq!(b64(b""), "");
        assert_eq!(b64(b"f"), "Zg==");
        assert_eq!(b64(b"fo"), "Zm8=");
        assert_eq!(b64(b"foo"), "Zm9v");
        assert_eq!(b64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn wu_line_lights_endpoints_and_clips() {
        let mut p = Pixels::new(10, 10);
        p.line((1.0, 1.0), (8.0, 1.0), 1.0, 1.0);
        assert!(p.lum[11] > 0.9 && p.lum[18] > 0.9);
        p.line((-50.0, -50.0), (-10.0, -10.0), 1.0, 1.0);
        p.clear(0, 0, 10, 10);
        assert!(p.lum.iter().all(|&l| l == 0.0));
    }
}
