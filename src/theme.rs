//! Obsidian ground, bone text, ember accents and crimson warnings.
use ratatui::style::{Color, Modifier, Style};

pub const BG: Color = Color::Rgb(12, 10, 12);
pub const FG: Color = Color::Rgb(255, 240, 216);
pub const G1: Color = Color::Rgb(206, 184, 164);
pub const G2: Color = Color::Rgb(164, 135, 119);
pub const G3: Color = Color::Rgb(80, 54, 46);
pub const FIRE: Color = Color::Rgb(255, 135, 56);
pub const RED: Color = Color::Rgb(255, 79, 91);
pub const SURFACE: Color = Color::Rgb(42, 24, 18);

pub fn blend(a: Color, b: Color, t: f32) -> Color {
    let (Color::Rgb(r,g,b), Color::Rgb(x,y,z)) = (a,b) else { return a };
    let mix = |u: u8, v: u8| (u as f32 + (v as f32 - u as f32) * t.clamp(0.0, 1.0)) as u8;
    Color::Rgb(mix(r,x), mix(g,y), mix(b,z))
}

pub fn wire(b: f32) -> Color {
    blend(BG, FG, 0.08 + 0.92 * b)
}

pub fn warning() -> Style { inv().bg(RED) }

pub fn ink() -> Style {
    Style::new().fg(FG).bg(BG)
}
pub fn dim() -> Style {
    Style::new().fg(G2).bg(BG)
}
pub fn mid() -> Style {
    Style::new().fg(G1).bg(BG)
}
pub fn inv() -> Style {
    Style::new().fg(BG).bg(FIRE).add_modifier(Modifier::BOLD)
}
pub fn bold() -> Style {
    ink().add_modifier(Modifier::BOLD)
}
#[derive(Clone, Copy, PartialEq)]
pub enum Palette { True, Indexed, Basic }

impl Palette {
    pub fn detect() -> Self {
        let term = std::env::var("TERM").unwrap_or_default();
        let colors = std::env::var("COLORTERM").unwrap_or_default();
        if matches!(colors.as_str(), "truecolor" | "24bit") || term.contains("direct") || term.contains("kitty") {
            Self::True
        } else if term.contains("256color") { Self::Indexed } else { Self::Basic }
    }

    fn map(self, c: Color) -> Color {
        let Color::Rgb(r,g,b) = c else { return c };
        if self == Self::Indexed {
            let level = |v: u8| if v < 48 { 0 } else { 1 + v.saturating_sub(75) / 40 };
            if r.abs_diff(b) < 36 && r < 200 { return Color::Indexed(232 + g / 10); }
            return Color::Indexed(16 + 36 * level(r) + 6 * level(g) + level(b));
        }
        match c {
            RED => Color::LightRed,
            FIRE => Color::Yellow,
            _ if r < 48 => Color::Black,
            _ if r < 138 => Color::DarkGray,
            _ if r > g.saturating_add(70) => Color::Yellow,
            _ if r < 220 => Color::Gray,
            _ => Color::White,
        }
    }

    pub fn apply(self, buf: &mut ratatui::buffer::Buffer) {
        if self == Self::True { return; }
        for cell in &mut buf.content {
            cell.fg = self.map(cell.fg);
            cell.bg = self.map(cell.bg);
        }
    }
}
