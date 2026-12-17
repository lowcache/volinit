//! Noctalia's generated Kitty theme, with an embedded ember fallback.
use ratatui::style::{Color, Modifier, Style};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub bg: Color,
    pub fg: Color,
    mid: Color,
    pub dim: Color,
    pub line: Color,
    pub accent: Color,
    on_accent: Color,
    error: Color,
    pub surface: Color,
}

const EMBER: Colors = Colors {
    bg: Color::Rgb(12, 10, 12),
    fg: Color::Rgb(255, 240, 216),
    mid: Color::Rgb(206, 184, 164),
    dim: Color::Rgb(164, 135, 119),
    line: Color::Rgb(80, 54, 46),
    accent: Color::Rgb(255, 135, 56),
    on_accent: Color::Rgb(12, 10, 12),
    error: Color::Rgb(255, 79, 91),
    surface: Color::Rgb(42, 24, 18),
};

thread_local! { static CURRENT: Cell<Colors> = const { Cell::new(EMBER) }; }

pub fn colors() -> Colors { CURRENT.get() }

fn noctalia(text: &str) -> Option<Colors> {
    let get = |key: &str| {
        let hex = text.lines().rev().find_map(|line| {
            let mut words = line.split_whitespace();
            (words.next()? == key).then(|| words.next().unwrap_or_default())
        })?.strip_prefix('#')?;
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
        let [_, r, g, b] = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
        Some(Color::Rgb(r, g, b))
    };
    let bg = get("background")?;
    let fg = get("foreground")?;
    let dim = get("inactive_tab_foreground")?;
    Some(Colors {
        bg, fg, dim,
        mid: blend(dim, fg, 0.6),
        line: blend(bg, dim, 0.6),
        accent: get("active_tab_background")?,
        on_accent: get("active_tab_foreground")?,
        error: get("color1")?,
        surface: get("inactive_tab_background")?,
    })
}

pub fn refresh() {
    let config = std::env::var_os("XDG_CONFIG_HOME").map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")));
    // Keep the last complete palette during a Noctalia rewrite.
    if let Some(dir) = config
        && let Ok(text) = std::fs::read_to_string(dir.join("kitty/themes/noctalia.conf"))
        && let Some(next) = noctalia(&text) {
        CURRENT.set(next);
    }
}

pub fn blend(a: Color, b: Color, t: f32) -> Color {
    let (Color::Rgb(r,g,b), Color::Rgb(x,y,z)) = (a,b) else { return a };
    let mix = |u: u8, v: u8| (u as f32 + (v as f32 - u as f32) * t.clamp(0.0, 1.0)) as u8;
    Color::Rgb(mix(r,x), mix(g,y), mix(b,z))
}

pub fn wire(b: f32) -> Color {
    blend(colors().bg, colors().fg, 0.08 + 0.92 * b)
}

pub fn warning() -> Style { inv().fg(colors().bg).bg(colors().error) }

pub fn ink() -> Style {
    Style::new().fg(colors().fg).bg(colors().bg)
}
pub fn dim() -> Style {
    Style::new().fg(colors().dim).bg(colors().bg)
}
pub fn mid() -> Style {
    Style::new().fg(colors().mid).bg(colors().bg)
}
pub fn inv() -> Style {
    Style::new().fg(colors().on_accent).bg(colors().accent).add_modifier(Modifier::BOLD)
}
pub fn bold() -> Style {
    ink().add_modifier(Modifier::BOLD)
}
/// Bright 16-color stand-in for the live accent, chosen by dominant channel.
fn bright(c: Color) -> Color {
    let Color::Rgb(r, g, b) = c else { return c };
    let (r, g, b) = (r as i16, g as i16, b as i16);
    if r > b + 60 && g > b + 60 { Color::LightYellow }
    else if r > g + 60 && r > b + 60 { Color::LightRed }
    else if b > r + 60 && b > g + 60 { Color::LightBlue }
    else if g > r + 60 && g > b + 60 { Color::LightGreen }
    else if g > r && b > r { Color::LightCyan }
    else if r > g && b > g { Color::LightMagenta }
    else { Color::White }
}

#[derive(Clone, Copy, Debug, PartialEq)]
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
        let cur = colors();
        match c {
            c if c == cur.error => Color::LightRed,
            c if c == cur.accent => bright(c),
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


#[cfg(test)]
mod tests {
    use super::*;

    const NOCTALIA: &str = "color1 #e95678\nactive_tab_background #25b2bc\nactive_tab_foreground #16161c\ninactive_tab_foreground #6c6f93\ninactive_tab_background #232530\nbackground #1c1e26\nforeground #fdf0ed\n";

    #[test]
    fn parses_noctalia_roles() {
        let c = noctalia(NOCTALIA).unwrap();
        assert_eq!(c.accent, Color::Rgb(37, 178, 188));
        assert_eq!(c.on_accent, Color::Rgb(22, 22, 28));
        assert_eq!(c.error, Color::Rgb(233, 86, 120));
        assert_eq!(c.surface, Color::Rgb(35, 37, 48));
        assert_eq!(c.mid, blend(c.dim, c.fg, 0.6));
    }

    #[test]
    fn incomplete_theme_is_rejected() {
        assert!(noctalia("background #1c1e26").is_none());
        assert!(noctalia("active_tab_background nothex").is_none());
    }

    /// Inverted styles must stay legible in low-color modes whatever the live accent.
    #[test]
    fn low_color_modes_keep_inverted_contrast() {
        for pal in [EMBER, noctalia(NOCTALIA).unwrap()] {
            CURRENT.set(pal);
            for mode in [Palette::Basic, Palette::Indexed] {
                let mut b = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 1, 1));
                b[(0, 0)].set_style(inv());
                mode.apply(&mut b);
                let cell = &b[(0, 0)];
                assert_ne!(cell.fg, cell.bg, "{mode:?} {pal:?}");
            }
        }
    }
}
