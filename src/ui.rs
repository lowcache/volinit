//! Drawing: loader, panel (header · slab column · viewport · footer), modals.
use crate::app::{Anim, App, Hit, Modal, Screen, TileId};
use crate::gfx::braille::Canvas;
use crate::gfx::kitty::Pixels;
use crate::gfx::{font, Surface, View};
use crate::menu::{Kind, Node};
use crate::wire::mesh::Mesh;
use std::collections::HashSet;
use std::time::Instant;
use crate::sources;
use crate::theme::{self, colors};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::Frame;


/// Pixel image for the kitty path: cell placement plus the rendered surface.
pub struct Img {
    pub px: Pixels,
    pub area: Rect,
}

/// Paints `scene` onto pixels (kitty, at rest) or braille (otherwise / during transitions).
fn raster(buf: &mut Buffer, area: Rect, app: &mut App, scene: impl Fn(&mut dyn Surface)) {
    match app.cell_px {
        Some((cw, ch)) => {
            let mut px = Pixels::new(area.width as usize * cw as usize, area.height as usize * ch as usize);
            px.weight = (ch as f32 / 18.0).round().max(1.0) as i32;
            scene(&mut px);
            app.image = Some(Img { px, area });
        }
        None => {
            let mut cv = Canvas::new(area.width, area.height);
            scene(&mut cv);
            cv.render(area, buf);
        }
    }
}

/// Keeps text legible over the pixel layer: clears the image under `r` (cell units).
fn mask(app: &mut App, r: Rect) {
    let Some((cw, ch)) = app.cell_px else { return };
    let Some(img) = app.image.as_mut() else { return };
    let a = img.area;
    let (x0, y0) = (r.x.max(a.x), r.y.max(a.y));
    let (x1, y1) = ((r.x + r.width).min(a.x + a.width), (r.y + r.height).min(a.y + a.height));
    if x1 > x0 && y1 > y0 {
        let (cw, ch) = (cw as usize, ch as usize);
        img.px.clear((x0 - a.x) as usize * cw, (y0 - a.y) as usize * ch, (x1 - x0) as usize * cw, (y1 - y0) as usize * ch);
    }
}

pub fn draw(f: &mut Frame, app: &mut App) {
    let full = f.area();
    let buf = f.buffer_mut();
    fill(buf, full, theme::ink());
    app.hits.clear();
    app.image = None;
    match app.screen {
        Screen::Intro => loader(buf, full, app),
        Screen::Panel => {
            panel(buf, full, app);
            let reveal = app.reveal();
            if reveal < 1.0 {
                let w = (full.width as f32 * (1.0 - ease_out(reveal)) * 0.5).round() as u16;
                for x in [full.x, full.right() - w] {
                    let strip = Rect::new(x, full.y, w, full.height);
                    fill(buf, strip, theme::ink());
                    mask(app, strip);
                }
            }
        },
    }
}

// ── primitives ───────────────────────────────────────────────────────────

fn fill(buf: &mut Buffer, r: Rect, st: Style) {
    for y in r.y..r.y + r.height {
        for x in r.x..r.x + r.width {
            if let Some(c) = buf.cell_mut((x, y)) {
                c.set_char(' ').set_style(st);
            }
        }
    }
}

/// Writes `s` clipped to `max` columns; returns columns written.
fn put(buf: &mut Buffer, x: u16, y: u16, s: &str, st: Style, max: u16) -> u16 {
    let mut n = 0;
    for ch in s.chars() {
        if n >= max {
            break;
        }
        if let Some(c) = buf.cell_mut((x + n, y)) {
            c.set_char(ch).set_style(st);
        }
        n += 1;
    }
    n
}

fn hline(buf: &mut Buffer, x: u16, y: u16, w: u16, ch: char, st: Style) {
    for i in 0..w {
        if let Some(c) = buf.cell_mut((x + i, y)) {
            c.set_char(ch).set_style(st);
        }
    }
}

fn frame(buf: &mut Buffer, r: Rect, st: Style) {
    if r.width < 2 || r.height < 2 {
        return;
    }
    let (x1, y1) = (r.x + r.width - 1, r.y + r.height - 1);
    hline(buf, r.x + 1, r.y, r.width - 2, '─', st);
    hline(buf, r.x + 1, y1, r.width - 2, '─', st);
    for y in r.y + 1..y1 {
        put(buf, r.x, y, "│", st, 1);
        put(buf, x1, y, "│", st, 1);
    }
    put(buf, r.x, r.y, "┌", st, 1);
    put(buf, x1, r.y, "┐", st, 1);
    put(buf, r.x, y1, "└", st, 1);
    put(buf, x1, y1, "┘", st, 1);
}

/// Deterministic barcode from a seed string.
fn barcode(seed: &str, w: usize) -> String {
    const BARS: [char; 9] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'];
    let mut h: u32 = 2166136261;
    seed.bytes().for_each(|b| h = (h ^ b as u32).wrapping_mul(16777619));
    (0..w)
        .map(|_| {
            h ^= h << 13;
            h ^= h >> 17;
            h ^= h << 5;
            BARS[1 + (h % 8) as usize]
        })
        .collect()
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn center(outer: Rect, w: u16, h: u16) -> Rect {
    let (w, h) = (w.min(outer.width), h.min(outer.height));
    Rect::new(outer.x + (outer.width - w) / 2, outer.y + (outer.height - h) / 2, w, h)
}

// ── loader ───────────────────────────────────────────────────────────────

fn loader(buf: &mut Buffer, r: Rect, app: &mut App) {
    let t = if app.reduced { 2.0 } else { app.t() };
    let logo = font::bitmap("VOLNIX");
    let scale = (r.width.saturating_sub(4) / logo[0].len() as u16)
        .min(r.height.saturating_sub(7) * 2 / 7).min(4);
    if scale == 0 {
        let line = center(r, 24, 1);
        put(buf, line.x, line.y, "VOLNIX  /  PRESS ANY KEY", theme::bold(), line.width);
        return;
    }
    let a = center(r, logo[0].len() as u16 * scale, (7 * scale).div_ceil(2));
    for x in 0..a.width {
        for y in 0..a.height {
            let lit = |dy| logo.get(((2 * y + dy) / scale) as usize).is_some_and(|row| row[(x / scale) as usize]);
            let glyph = match (lit(0), lit(1)) {
                (true, true) => '█', (true, false) => '▀', (false, true) => '▄', _ => continue,
            };
            let seed = (x as u32 * 37 + y as u32 * 71 + x as u32 * y as u32 * 13) % 97;
            let age = t - 0.78 * x as f32 / a.width as f32 - 0.002 * seed as f32;
            let (ch, color) = if age < 0.0 {
                let i = (seed + (t * 13.0) as u32) as usize;
                (['·', ' ', '░', ' ', '/', ' '][i % 6], colors().line)
            } else if age < 0.15 {
                ('▓', theme::blend(colors().accent, colors().fg, age / 0.15))
            } else {
                let base = theme::blend(colors().fg, colors().accent, y as f32 / a.height as f32);
                (glyph, theme::blend(colors().fg, base, ease_out((age - 0.15) / 0.42)))
            };
            buf[(a.x + x, a.y + y)].set_char(ch).set_fg(color);
        }
    }
    let tag = "L O W C A C H E   /   A D M I N";
    let x = a.x + (a.width - tag.len() as u16) / 2;
    let count = (ease_out((t - 0.55) / 0.65) * tag.len() as f32) as u16;
    put(buf, x, a.y - 2, tag, theme::mid(), count);
    let prompt = "[ PRESS ANY KEY ]";
    put(buf, a.x + (a.width - prompt.len() as u16) / 2, a.bottom() + 2, prompt, theme::bold().fg(colors().accent), a.width);
}

// ── panel ────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum TileKind {
    Cat,
    Open,
    Sliver,
    Text,
}

struct Spec {
    id: TileId,
    kind: TileKind,
    to: Rect,
    sel: bool,
}

struct Geo {
    row_y: u16,
    th: u16,
    more: (bool, bool),
    region: (u16, u16),
}

const ROOT_TAGS: [&str; 7] = ["NET", "SYS", "DEV", "AI", "PWR", "NIX", "TTY"];
const ROOT_N: u16 = 7;

/// Target rectangles for every visible tile at the current depth.
fn layout(app: &mut App, body: Rect) -> (Vec<Spec>, Geo) {
    let sliver = if body.width >= 100 { 5 } else { 4 };
    let gap = if body.width >= ROOT_N * 12 + 2 * (ROOT_N - 1) { 2 } else { 1 };
    let tw = ((body.width.saturating_sub(gap * (ROOT_N - 1))) / ROOT_N).clamp(7, 36);
    let th = (tw * 3 / 4).min(body.height / 2).clamp(5, body.height.saturating_sub(9).max(5));
    let row_y = body.y + (body.height.saturating_sub(th + 4) / 2).max(2);
    let depth = app.stack.len();
    let rsel = app.stack[0].sel;
    let mut specs = Vec::new();
    let mut geo = Geo { row_y, th, more: (false, false), region: (0, 0) };

    if depth == 1 {
        let total = ROOT_N * tw + (ROOT_N - 1) * gap;
        let x0 = body.x + body.width.saturating_sub(total) / 2;
        for i in 0..ROOT_N as usize {
            let sel = i == rsel;
            let to = Rect::new(x0 + i as u16 * (tw + gap), row_y - sel as u16, tw, th);
            specs.push(Spec { id: (0, i), kind: TileKind::Cat, to, sel });
        }
        return (specs, geo);
    }

    let mut x = body.x;
    for i in 0..rsel {
        specs.push(Spec { id: (0, i), kind: TileKind::Sliver, to: Rect::new(x, row_y, sliver, th), sel: false });
        x += sliver;
    }
    if rsel > 0 {
        x += 1;
    }
    for k in 0..depth - 2 {
        let id = (k, app.stack[k].sel);
        specs.push(Spec { id, kind: TileKind::Sliver, to: Rect::new(x, row_y, sliver, th), sel: false });
        x += sliver;
    }
    if depth > 2 {
        x += 1;
    }
    let open = (depth - 2, app.stack[depth - 2].sel);
    specs.push(Spec { id: open, kind: TileKind::Open, to: Rect::new(x, row_y, tw.max(14), th), sel: false });
    x += tw.max(14) + 2;

    let right_n = ROOT_N - 1 - rsel as u16;
    let right_x = body.x + body.width - right_n * sliver;
    for (j, i) in (rsel + 1..ROOT_N as usize).enumerate() {
        specs.push(Spec { id: (0, i), kind: TileKind::Sliver, to: Rect::new(right_x + j as u16 * sliver, row_y, sliver, th), sel: false });
    }

    let lvl_i = depth - 1;
    let region_w = right_x.saturating_sub(x + 2);
    let lvl = &mut app.stack[lvl_i];
    let longest = lvl.items.iter().map(|n| n.label.chars().count().max(n.hint.chars().count().min(18))).max().unwrap_or(8) as u16;
    let fit = ((region_w + 1) / lvl.items.len().max(1) as u16).saturating_sub(1);
    let sw = (longest + 6).clamp(14, 24).max(fit.min(36)).min(fit.max(14)).min(region_w.max(10));
    let visible = ((region_w + 1) / (sw + 1)).max(1) as usize;
    if lvl.sel < lvl.scroll {
        lvl.scroll = lvl.sel;
    } else if lvl.sel >= lvl.scroll + visible {
        lvl.scroll = lvl.sel + 1 - visible;
    }
    let end = (lvl.scroll + visible).min(lvl.items.len());
    let count = (end - lvl.scroll) as u16;
    let offset = region_w.saturating_sub(count * (sw + 1)) / 2;
    geo.more = (lvl.scroll > 0, end < lvl.items.len());
    geo.region = (x, x + region_w);
    for i in lvl.scroll..end {
        let sel = i == lvl.sel;
        let to = Rect::new(x + offset + (i - lvl.scroll) as u16 * (sw + 1), row_y - sel as u16, sw, th);
        specs.push(Spec { id: (lvl_i, i), kind: TileKind::Text, to, sel });
    }
    (specs, geo)
}

fn panel(buf: &mut Buffer, r: Rect, app: &mut App) {
    if r.height < 16 || r.width < 60 {
        put(buf, r.x, r.y, "VOLINIT // TERMINAL TOO SMALL", theme::bold(), r.width);
        return;
    }
    header(buf, Rect::new(r.x, r.y, r.width, 3), app);
    let body = Rect::new(r.x + 1, r.y + 3, r.width - 2, r.height - 5);

    // spring every tile toward its target; new submenu tiles unfold out of the open tile
    let now = Instant::now();
    let dt = app.last_draw.map_or(0.0, |t| now.duration_since(t).as_secs_f32()).min(0.1);
    app.last_draw = Some(now);
    let k = if app.reduced { 1.0 } else { 1.0 - (-dt * 13.0).exp() };
    let age = if app.reduced { 5.0 } else { app.sel_t.elapsed().as_secs_f32() };
    let shade = if app.modal.is_none() { 0.0 } else if app.reduced { 1.0 } else {
        app.modal_at.map_or(1.0, |at| ease_out(at.elapsed().as_secs_f32() / 0.18))
    };
    let (specs, geo) = layout(app, body);
    let depth = app.stack.len();
    let fresh = !app.tiles.keys().any(|(lv, _)| *lv == depth - 1) && depth > 1;
    let spawn = specs.iter().find(|s| s.kind == TileKind::Open).and_then(|s| app.tiles.get(&s.id).copied());
    for s in &specs {
        let to = Anim::of(s.to);
        let a = app.tiles.entry(s.id).or_insert_with(|| match (s.kind, spawn, fresh) {
            (TileKind::Text, Some(o), true) => Anim { x: o.x + o.w, w: 0.0, ..o },
            _ => to,
        });
        a.toward(to, k);
    }
    let live: HashSet<TileId> = specs.iter().map(|s| s.id).collect();
    app.tiles.retain(|id, _| live.contains(id));
    for g in &mut app.ghosts {
        let to = g.to;
        g.a.toward(to, k);
    }
    app.ghosts.retain(|g| g.a.w > 1.5);

    // wireframes: one raster over the tile band, a mesh inside each graphic tile
    let t = if app.reduced { 0.0 } else { app.t() };
    let selected = app.stack[0].sel;
    for (i, orbit) in app.orbits.iter_mut().enumerate() {
        if app.reduced {
            orbit.focus = (i == selected) as u8 as f32;
        } else {
            orbit.advance(i == selected, dt);
        }
    }
    let jobs: Vec<(Anim, Mesh, f32, f32, f32)> = specs
        .iter()
        .filter(|s| matches!(s.kind, TileKind::Cat | TileKind::Open))
        .filter_map(|s| {
            let shape = if s.id.0 == 0 { app.stack[0].items[s.id.1].shape } else { app.root_shape() };
            let m = app.meshes.get(shape)?.clone();
            let i = if s.kind == TileKind::Open { selected } else { s.id.1 };
            let orbit = app.orbits[i];
            let pulse = if app.reduced { 0.0 } else { 0.045 * (t * 1.6 + i as f32 * 2.4).sin() };
            let gain = (0.39 + 0.56 * orbit.focus + pulse) * (1.0 - 0.78 * shade);
            let scale = 0.74 + 0.26 * orbit.focus;
            let swing = if s.sel { app.direction as f32 * 0.38 * (age * 20.0).sin() * (-age * 9.0).exp() } else { 0.0 };
            Some((app.tiles[&s.id], m, gain, scale, orbit.yaw + i as f32 * 0.9 + swing))
        })
        .collect();
    let band_y = geo.row_y.saturating_sub(1).max(body.y);
    let band = Rect::new(body.x, band_y, body.width, (geo.th + 2).min(body.y + body.height - band_y));
    raster(buf, band, app, |s| {
        let (sw, sh) = s.size();
        let (ux, uy) = (sw / band.width as f32, sh / band.height as f32);
        for (a, m, gain, scale, yaw) in &jobs {
            let (ix, iy) = ((a.x + 1.0 - band.x as f32) * ux, (a.y + 1.0 - band.y as f32) * uy);
            let (iw, ih) = ((a.w - 2.0).max(0.0) * ux, (a.h - 2.0).max(0.0) * uy);
            if iw < 6.0 || ih < 6.0 {
                continue;
            }
            let radius = iw.min(ih) * 0.44 * scale;
            let view = View { yaw: *yaw, pitch: 0.45 + 0.12 * (t * 0.4 + yaw).sin(), cx: ix + iw / 2.0, cy: iy + ih / 2.0, radius, dist: 5.0 };
            s.mesh(m, view, *gain);
        }
    });

    for g in &app.ghosts {
        frame(buf, g.a.rect(), Style::new().fg(colors().line).bg(colors().bg));
    }
    let mut hits = Vec::new();
    for s in &specs {
        let a = app.tiles[&s.id].rect();
        if a.width < 3 || a.height < 3 {
            continue;
        }
        let lvl = &app.stack[s.id.0];
        let node = &lvl.items[s.id.1];
        match s.kind {
            TileKind::Cat => {
                cat_tile(buf, a, node, s.id.1, s.sel);
                hits.push((Rect::new(a.x, a.y, a.width, a.height + 1), Hit::Item(s.id.1)));
            }
            TileKind::Open => {
                frame2(buf, a, theme::ink().fg(colors().accent));
                put(buf, a.x + 2, a.y, &format!(" {:02} ", app.stack[0].sel + 1), theme::inv(), 4);
                let label = format!("▾ {}", node.label);
                put(buf, a.x, a.y + a.height, &label, theme::bold(), a.width + 6);
                hits.push((a, Hit::Sliver(s.id)));
            }
            TileKind::Sliver => {
                let on_path = s.id.0 + 1 < depth && app.stack[s.id.0].sel == s.id.1;
                let st = if on_path { theme::mid() } else { Style::new().fg(colors().dim).bg(colors().bg) };
                frame(buf, a, st);
                let num = if s.id.0 == 0 { format!("{:02}", s.id.1 + 1) } else { "··".into() };
                let mid = a.y + a.height / 2;
                put(buf, a.x + 1, mid - 1, &num, st, 2);
                let tag = if s.id.0 != 0 { &node.label } else if a.width < 5 {
                    ["NW", "SY", "CD", "AI", "PW", "NX", "TM"][s.id.1]
                } else { ROOT_TAGS[s.id.1] };
                let accent = if on_path { colors().accent } else { colors().fg };
                put(buf, a.x + 1, mid, tag, theme::bold().fg(accent), a.width - 2);
                hits.push((a, Hit::Sliver(s.id)));
            }
            TileKind::Text => {
                text_tile(buf, a, node, s.id.1, s.sel);
                if node.selectable() {
                    hits.push((a, Hit::Item(s.id.1)));
                }
            }
        }
        if s.sel && age < 0.34 {
            ignite(buf, a, age / 0.34, app.direction);
        }
    }
    app.hits.extend(hits);
    if geo.more.0 {
        put(buf, geo.region.0.saturating_sub(2), geo.row_y + geo.th / 2, "◂", theme::bold(), 1);
    }
    if geo.more.1 {
        put(buf, geo.region.1, geo.row_y + geo.th / 2, "▸", theme::bold(), 1);
    }

    // breadcrumb + typed-in detail for the selection
    let crumb: Vec<String> = std::iter::once("ROOT".to_string()).chain(app.stack.iter().skip(1).map(|l| l.title.clone())).collect();
    let lvl = app.level();
    let position = format!("{:02} / {:02}", lvl.sel + 1, lvl.items.len());
    let pw = position.len() as u16;
    put(buf, body.x + 1, body.y, &crumb.join(" ▸ "), theme::mid(), body.width - pw - 4);
    put(buf, body.right() - pw - 1, body.y, &position, theme::mid(), pw);
    if let Some(active) = specs.iter().find(|s| s.sel) {
        detail(buf, body, &geo, app, active.to.x);
    }

    if app.modal.is_some() {
        for cell in &mut buf.content {
            cell.fg = theme::blend(cell.fg, colors().bg, 0.72 * shade);
            cell.bg = theme::blend(cell.bg, colors().bg, 0.86 * shade);
        }
    }
    footer(buf, Rect::new(r.x, r.bottom() - 2, r.width, 2), app);
    if app.modal.is_some() {
        app.hits.clear();
        let m = modal(buf, r, app);
        if shade < 1.0 {
            for y in m.y..m.bottom() {
                for x in m.x..m.right() {
                    let c = &mut buf[(x,y)];
                    c.fg = theme::blend(colors().bg, c.fg, 0.5 + 0.5 * shade);
                    c.bg = theme::blend(colors().bg, c.bg, 0.5 + 0.5 * shade);
                }
            }
        }
        mask(app, m);
    }
}

// Sweep both halves of the perimeter from the leading corner.
fn ignite(buf: &mut Buffer, a: Rect, progress: f32, direction: i8) {
    let end = a.width + a.height - 2;
    let head = progress * (end + 5) as f32;
    for i in 0..=end {
        let d = head - i as f32;
        if !(0.0..5.0).contains(&d) { continue; }
        for (dx, dy) in [(i.min(a.width - 1), i.saturating_sub(a.width - 1)),
                         (i.saturating_sub(a.height - 1), i.min(a.height - 1))] {
            let x = if direction < 0 { a.right() - 1 - dx } else { a.x + dx };
            if let Some(c) = buf.cell_mut((x, a.y + dy)) && c.bg == colors().bg {
                c.set_fg(theme::blend(colors().fg, colors().accent, d / 5.0));
            }
        }
    }
}

fn frame2(buf: &mut Buffer, r: Rect, st: Style) {
    if r.width < 2 || r.height < 2 {
        return;
    }
    let (x1, y1) = (r.x + r.width - 1, r.y + r.height - 1);
    hline(buf, r.x + 1, r.y, r.width - 2, '═', st);
    hline(buf, r.x + 1, y1, r.width - 2, '═', st);
    for y in r.y + 1..y1 {
        put(buf, r.x, y, "║", st, 1);
        put(buf, x1, y, "║", st, 1);
    }
    put(buf, r.x, r.y, "╔", st, 1);
    put(buf, x1, r.y, "╗", st, 1);
    put(buf, r.x, y1, "╚", st, 1);
    put(buf, x1, y1, "╝", st, 1);
}

fn cat_tile(buf: &mut Buffer, r: Rect, n: &Node, i: usize, sel: bool) {
    if sel {
        frame2(buf, r, theme::ink().fg(colors().accent));
    } else {
        frame(buf, r, Style::new().fg(colors().dim).bg(colors().bg));
    }
    put(buf, r.x + 2, r.y, &format!("{:02}", i + 1), if sel { theme::inv() } else { theme::mid() }, 2);
    let label: String = n.label.chars().take(r.width as usize).collect();
    let lw = label.chars().count() as u16;
    let x = r.x + (r.width - lw) / 2;
    let st = if sel { theme::inv() } else { theme::mid() };
    if sel {
        put(buf, x.saturating_sub(1), r.y + r.height, &format!(" {label} "), st, lw + 2);
    } else {
        put(buf, x, r.y + r.height, &label, st, lw);
    }
}

fn text_tile(buf: &mut Buffer, r: Rect, n: &Node, i: usize, sel: bool) {
    if !n.selectable() {
        frame(buf, r, Style::new().fg(colors().line).bg(colors().bg));
        put(buf, r.x + 2, r.y + r.height / 2, &n.label, theme::dim(), r.width.saturating_sub(4));
        return;
    }
    let (edge, text, soft) = if sel {
        let active = theme::bold().bg(colors().surface);
        fill(buf, r, active);
        (theme::ink().fg(colors().accent), active, theme::mid().bg(colors().surface))
    } else {
        (Style::new().fg(colors().dim).bg(colors().bg), theme::bold(), theme::dim())
    };
    frame(buf, r, edge);
    let label = match n.kind {
        Kind::Back => "◂ BACK".to_string(),
        Kind::Exit => "✕ EXIT".to_string(),
        _ => n.label.clone(),
    };
    let iw = r.width.saturating_sub(4);
    put(buf, r.x + 2, r.y, &format!("{:02}", i + 1), if sel { theme::inv() } else { theme::mid() }, 2);
    let badge = n.badge();
    let bw = badge.chars().count() as u16;
    if bw > 0 && r.width > bw + 6 {
        put(buf, r.x + r.width - 2 - bw, r.y, &badge, soft, bw);
    }
    put(buf, r.x + 2, r.y + 2, &label, text, iw);
    if r.height >= 6 {
        put(buf, r.x + 2, r.y + 3, &n.hint, soft, iw);
    }
    if r.height >= 5 {
        put(buf, r.x + 2, r.y + r.height - 2, &barcode(&n.label, iw.min(10) as usize), soft, iw);
    }
}

fn detail(buf: &mut Buffer, body: Rect, geo: &Geo, app: &App, anchor: u16) {
    let lvl = app.level();
    let Some(node) = lvl.items.get(lvl.sel) else { return };
    let y = geo.row_y + geo.th + 2;
    if y + 1 >= body.y + body.height {
        return;
    }
    let hint = if node.hint.is_empty() { "—".to_string() } else { node.hint.to_uppercase() };
    let preview = match &node.kind {
        Kind::Menu(c) => c.iter().map(|n| n.label.as_str()).collect::<Vec<_>>().join(" · "),
        Kind::Dynamic(_) => "LIVE SOURCE · READ ON ENGAGE".into(),
        Kind::Ask(p) => format!("INPUT · {}", sources::prompt_hint(*p).to_uppercase()),
        Kind::Run(a) => {
            let dir = a.cwd.as_ref().map(|d| format!("cd {} && ", d.display())).unwrap_or_default();
            format!("$ {dir}{}", a.argv.join(" "))
        }
        Kind::Exit => "RELEASE TO SHELL".into(),
        Kind::Back => "RETURN TO PREVIOUS LEVEL".into(),
        Kind::Note => String::new(),
    };
    // Reserve the final width so the text never slides left as it types.
    let title = format!("▸ {hint}");
    let w = title.chars().count().max(preview.chars().count()).min((body.width - 2) as usize) as u16;
    let x = anchor.clamp(body.x + 1, body.right() - 1 - w);
    let shown = if app.reduced { w + 8 } else { (app.sel_t.elapsed().as_secs_f32() * 160.0).min(w as f32 + 8.0) as u16 };
    put(buf, x, y, &title, theme::bold(), shown.min(w));
    put(buf, x, y + 1, &preview, theme::mid(), shown.saturating_sub(8));
}

fn header(buf: &mut Buffer, r: Rect, app: &App) {
    let s = app.status.lock().map(|s| s.clone()).unwrap_or_default();
    let line1 = format!("{} · {} · up {} · {}", s.host, s.kernel, s.uptime(), s.clock);
    let units = match s.failed {
        Some((0, 0)) => "units nominal".to_string(),
        Some((a, b)) => format!("FAILED {a} sys / {b} user"),
        None => "units ··".to_string(),
    };
    let line2 = format!("{} · {}", s.generation, units);
    let w1 = line1.chars().count() as u16;
    let w2 = line2.chars().count() as u16;
    let title = if r.width < 100 { "VOLNIX" } else { "VOLNIX // ADMIN.PANEL" };
    font::draw_braille(buf, r.x + 1, r.y, title, colors().fg, colors().bg);
    if r.width > w1.max(w2) + (font::bitmap(title)[0].len() as u16).div_ceil(2) + 4 {
        put(buf, r.x + r.width - 1 - w1, r.y, &line1, theme::mid(), w1);
        let st = if matches!(s.failed, Some((a, b)) if a + b > 0) { theme::warning() } else { theme::dim() };
        put(buf, r.x + r.width - 1 - w2, r.y + 1, &line2, st, w2);
    }
    hline(buf, r.x, r.y + 2, r.width, '─', Style::new().fg(colors().line).bg(colors().bg));
    for x in (r.x..r.x + r.width).step_by(12) {
        put(buf, x, r.y + 2, "┬", Style::new().fg(colors().dim).bg(colors().bg), 1);
    }
}

fn footer(buf: &mut Buffer, r: Rect, app: &App) {
    hline(buf, r.x, r.y, r.width, '─', Style::new().fg(colors().line).bg(colors().bg));
    let hints: &[(&str, &str)] = if matches!(app.modal, Some(Modal::Input { .. })) {
        &[("TYPE", "INPUT"), ("TAB", "COMPLETE"), ("⏎", "ENGAGE"), ("⌫", "CLOSE"), ("ESC", "ABORT → SHELL")]
    } else if app.modal.is_some() {
        &[("←→", "CHOOSE"), ("⏎", "CONFIRM"), ("N", "CLOSE"), ("ESC", "ABORT → SHELL")]
    } else {
        &[("←→", "SELECT"), ("⏎", "ENGAGE"), ("↑", "BACK"), ("ESC", "ABORT → SHELL")]
    };
    let mut x = r.x + 1;
    for (k, v) in hints {
        x += put(buf, x, r.y + 1, &format!("[{k}]"), theme::bold(), r.width);
        x += put(buf, x + 1, r.y + 1, v, theme::dim(), r.width) + 3;
    }
    let tag = format!("{}  VOLINIT {}", barcode("volinit", 10), env!("CARGO_PKG_VERSION"));
    let w = tag.chars().count() as u16;
    if r.width > x + w + 2 {
        put(buf, r.x + r.width - 1 - w, r.y + 1, &tag, theme::dim(), w);
    }
}

fn modal(buf: &mut Buffer, full: Rect, app: &mut App) -> Rect {
    let t = if app.reduced { 0.0 } else { app.t() };
    let Some(m) = app.modal.as_ref() else { return Rect::default() };
    match m {
        Modal::Confirm { text, yes, .. } => {
            let r = center(full, 46, 7);
            fill(buf, r, theme::ink());
            frame(buf, r, theme::ink());
            hline(buf, r.x + 1, r.y, r.width - 2, ' ', theme::warning());
            put(buf, r.x + 2, r.y, "CONFIRM // IRREVERSIBLE", theme::warning(), r.width - 4);
            put(buf, r.x + 3, r.y + 2, text, theme::bold(), r.width - 6);
            let no_r = Rect::new(r.x + 3, r.y + 4, 12, 1);
            let yes_r = Rect::new(r.x + r.width - 15, r.y + 4, 12, 1);
            put(buf, no_r.x, no_r.y, "[ ABORT  ]", if *yes { theme::dim() } else { theme::inv() }, 12);
            put(buf, yes_r.x, yes_r.y, "[ ENGAGE ]", if *yes { theme::warning() } else { theme::dim() }, 12);
            app.hits.push((no_r, Hit::No));
            app.hits.push((yes_r, Hit::Yes));
            r
        }
        Modal::Input { prompt, input, shown, sel, err, .. } => {
            let list_h = if shown.is_empty() { 0 } else { (shown.len() as u16).min(8) + 1 };
            let r = center(full, 58, 7 + list_h);
            fill(buf, r, theme::ink());
            frame(buf, r, theme::ink());
            hline(buf, r.x + 1, r.y, r.width - 2, ' ', theme::inv());
            put(buf, r.x + 2, r.y, sources::prompt_title(*prompt), theme::inv(), r.width - 4);
            put(buf, r.x + 3, r.y + 1, sources::prompt_hint(*prompt), theme::dim(), r.width - 6);
            let cursor = if ((t * 2.0) as u32).is_multiple_of(2) { "█" } else { " " };
            let field = format!("> {input}{cursor}");
            let fw = r.width - 6;
            let skip = field.chars().count().saturating_sub(fw as usize);
            let shown_field: String = field.chars().skip(skip).collect();
            put(buf, r.x + 3, r.y + 3, &shown_field, theme::bold(), fw);
            hline(buf, r.x + 3, r.y + 4, fw, '‾', Style::new().fg(colors().dim).bg(colors().bg));
            let mut y = r.y + 5;
            for (i, c) in shown.iter().take(8).enumerate() {
                let st = if *sel == Some(i) { theme::inv() } else { theme::mid() };
                let row = Rect::new(r.x + 3, y, fw, 1);
                if *sel == Some(i) {
                    fill(buf, row, st);
                }
                put(buf, row.x, y, &format!("{} {c}", if *sel == Some(i) { '▸' } else { ' ' }), st, fw);
                app.hits.push((row, Hit::Cand(i)));
                y += 1;
            }
            if let Some((msg, at)) = err && at.elapsed().as_secs_f32() < 2.5 {
                put(buf, r.x + 3, r.y + r.height - 2, &format!(" ✕ {msg} "), theme::warning(), fw);
            }
            r
        }
    }
}
