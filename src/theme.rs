//! Monochrome palette: black ground, white ink, three greys.
use ratatui::style::{Color, Modifier, Style};

pub const BG: Color = Color::Rgb(0, 0, 0);
pub const FG: Color = Color::Rgb(242, 242, 242);
pub const G1: Color = Color::Rgb(170, 170, 170);
pub const G2: Color = Color::Rgb(100, 100, 100);
pub const G3: Color = Color::Rgb(40, 40, 40);

/// Grey ramp, 0.0 = near-black, 1.0 = white.
pub fn grey(b: f32) -> Color {
    let v = (22.0 + 233.0 * b.clamp(0.0, 1.0)) as u8;
    Color::Rgb(v, v, v)
}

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
    Style::new().fg(BG).bg(FG).add_modifier(Modifier::BOLD)
}
pub fn bold() -> Style {
    ink().add_modifier(Modifier::BOLD)
}
