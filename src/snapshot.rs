//! Headless frame dumps for visual review: `cargo test snapshot -- --ignored`.
//! Writes target/snap/<scene>.tsv (x, y, char, fg, bg); scripts/snap2png.py paints them.
use crate::app::{App, Modal};
use crate::menu::Prompt;
use crate::{sources, ui};
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent};
use ratatui::style::Color;
use ratatui::Terminal;
use std::fmt::Write as _;
use std::time::{Duration, Instant};

fn hex(c: Color) -> String {
    match c {
        Color::Rgb(r, g, b) => format!("{r:02x}{g:02x}{b:02x}"),
        _ => "000000".into(),
    }
}

fn frame(term: &mut Terminal<TestBackend>, app: &mut App, dt: Duration) {
    app.last_draw = Some(Instant::now() - dt);
    term.draw(|f| {
        ui::draw(f, app);
        let a = f.area();
        app.fx.process_effects(dt.into(), f.buffer_mut(), a);
    })
    .unwrap();
    app.settle();
}

/// Runs frames until queued transitions settle.
fn settle(term: &mut Terminal<TestBackend>, app: &mut App) {
    for _ in 0..12 {
        frame(term, app, Duration::from_millis(200));
    }
}

fn key(app: &mut App, term: &mut Terminal<TestBackend>, code: KeyCode) {
    app.on_event(Event::Key(KeyEvent::from(code)));
    settle(term, app);
}

fn dump(name: &str, term: &mut Terminal<TestBackend>, app: &mut App, age: f32) {
    app.t0 = Instant::now() - Duration::from_secs_f32(age);
    app.sel_t = Instant::now() - Duration::from_secs(5);
    frame(term, app, Duration::ZERO);
    let buf = term.backend().buffer();
    let mut out = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            let c = &buf[(x, y)];
            let sym = c.symbol().replace('\t', " ");
            let _ = writeln!(out, "{x}\t{y}\t{sym}\t{}\t{}", hex(c.fg), hex(c.bg));
        }
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/snap");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{name}.tsv")), out).unwrap();
    if let Some(img) = app.image.take() {
        let mut ppm = format!("P6\n{} {}\n255\n", img.px.w, img.px.h).into_bytes();
        ppm.extend(img.px.rgb_bytes());
        std::fs::write(dir.join(format!("{name}.ppm")), ppm).unwrap();
        std::fs::write(dir.join(format!("{name}.pos")), format!("{} {}", img.area.x, img.area.y)).unwrap();
    }
}

fn rig(w: u16, h: u16, intro: bool) -> (Terminal<TestBackend>, App) {
    let term = Terminal::new(TestBackend::new(w, h)).unwrap();
    (term, App::new(intro, None))
}

#[test]
#[ignore]
fn snapshot() {
    let (mut t, mut a) = rig(132, 40, true);
    dump("01-loader", &mut t, &mut a, 1.4);
    scenes("", None);
}

/// Same scenes through the kitty pixel path (10×20 px cells, matching snap2png).
#[test]
#[ignore]
fn snapshot_kitty() {
    scenes("k", Some((10, 20)));
}

/// Shared scene list; `p` = "" (braille) or "k" (kitty), `px` = cell size for kitty.
fn scenes(p: &str, px: Option<(u16, u16)>) {
    let mk = |w, h| {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        let mut a = App::new(false, px);
        settle(&mut t, &mut a);
        (t, a)
    };
    let (mut t, mut a) = mk(132, 40);
    key(&mut a, &mut t, KeyCode::Right);
    dump(&format!("{p}02-root"), &mut t, &mut a, 3.0);

    key(&mut a, &mut t, KeyCode::Enter);
    dump(&format!("{p}03-system"), &mut t, &mut a, 4.0);

    // mid-unfold: two short frames after engaging CODE
    let (mut t, mut a) = mk(132, 40);
    key(&mut a, &mut t, KeyCode::Right);
    key(&mut a, &mut t, KeyCode::Right);
    a.on_event(Event::Key(KeyEvent::from(KeyCode::Enter)));
    frame(&mut t, &mut a, Duration::from_millis(16));
    frame(&mut t, &mut a, Duration::from_millis(60));
    dump(&format!("{p}04-code-unfolding"), &mut t, &mut a, 5.0);
    settle(&mut t, &mut a);
    key(&mut a, &mut t, KeyCode::Right);
    key(&mut a, &mut t, KeyCode::Enter);
    dump(&format!("{p}05-code-git"), &mut t, &mut a, 5.5);

    key(&mut a, &mut t, KeyCode::Up);
    key(&mut a, &mut t, KeyCode::Left);
    key(&mut a, &mut t, KeyCode::Enter);
    let cands = sources::repo_candidates();
    let shown = sources::filter(&cands, "vol");
    a.modal = Some(Modal::Input { prompt: Prompt::Repo, input: "vol".into(), cands, shown, sel: Some(0), err: None });
    dump(&format!("{p}06-repo-modal"), &mut t, &mut a, 6.0);

    let (mut t, mut a) = mk(100, 30);
    for _ in 0..4 {
        key(&mut a, &mut t, KeyCode::Right);
    }
    key(&mut a, &mut t, KeyCode::Enter);
    key(&mut a, &mut t, KeyCode::Right);
    key(&mut a, &mut t, KeyCode::Enter);
    dump(&format!("{p}07-power-confirm-100x30"), &mut t, &mut a, 7.0);

    let (mut t, mut a) = mk(80, 24);
    dump(&format!("{p}08-root-80x24"), &mut t, &mut a, 2.0);
}
