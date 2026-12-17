mod action;
mod app;
mod gfx;
mod menu;
mod sources;
mod status;
mod theme;
mod ui;
mod wire;
#[cfg(test)]
mod snapshot;

use anyhow::Result;
use app::{App, Outcome};
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture};
use ratatui::crossterm::execute;
use std::io::{stdout, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const USAGE: &str = "volinit — volnix admin panel

usage: volinit [--no-intro] [--gfx auto|kitty|braille] [--handoff FILE]
       volinit init fish     print the fish wrapper (source it: `volinit init fish | source`)

--gfx auto (default) draws kitty pixel graphics when the terminal supports them, braille otherwise.
ESC aborts to the shell at any level. Endpoints exit the panel and run in the shell.";

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mut handoff: Option<PathBuf> = None;
    let mut intro = std::env::var_os("VOLINIT_NO_INTRO").is_none();
    let mut gfx = std::env::var("VOLINIT_GFX").unwrap_or_else(|_| "auto".into());
    while let Some(a) = args.next() {
        match a.as_str() {
            "--handoff" => handoff = args.next().map(PathBuf::from),
            "--no-intro" => intro = false,
            "--gfx" => gfx = args.next().unwrap_or_default(),
            "init" => {
                if args.next().as_deref() == Some("fish") {
                    print!("{}", action::FISH_INIT);
                    return Ok(());
                }
                anyhow::bail!("only `volinit init fish` is supported");
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            "-V" | "--version" => {
                println!("volinit {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            other => anyhow::bail!("unknown argument: {other}\n\n{USAGE}"),
        }
    }

    let kitty = match gfx.as_str() {
        "auto" | "kitty" => true,
        "braille" => false,
        other => anyhow::bail!("--gfx expects auto|kitty|braille, got {other:?}"),
    };
    let outcome = run(intro, kitty)?;
    if let Outcome::Run(a) = outcome {
        match &handoff {
            Some(p) => a.write_handoff(p)?,
            None => {
                a.run_direct()?;
            }
        }
    }
    Ok(())
}

fn run(intro: bool, kitty: bool) -> Result<Outcome> {
    let cell_px = if kitty && gfx::kitty::supported() { gfx::kitty::cell_px() } else { None };
    let mut term = ratatui::init();
    execute!(stdout(), EnableMouseCapture)?;
    let res = event_loop(&mut term, intro, cell_px);
    if cell_px.is_some() {
        let _ = gfx::kitty::remove(&mut stdout());
        for i in 0..4 {
            let _ = std::fs::remove_file(format!("/dev/shm/tty-graphics-protocol-volinit-{}-{i}", std::process::id()));
        }
    }
    let _ = execute!(stdout(), DisableMouseCapture);
    ratatui::restore();
    res
}

fn event_loop(term: &mut ratatui::DefaultTerminal, intro: bool, cell_px: Option<(u16, u16)>) -> Result<Outcome> {
    let mut app = App::new(intro, cell_px);
    let palette = theme::Palette::detect();
    let (mut shown, mut seq, mut sent) = (false, 0u64, Instant::now());
    let mut themed: Option<Instant> = None;
    loop {
        let last = Instant::now();
        // Follow Noctalia's live scheme; low-color modes keep their fixed mapping.
        if palette == theme::Palette::True && themed.is_none_or(|t| t.elapsed() >= Duration::from_secs(1)) {
            theme::refresh();
            themed = Some(last);
        }
        term.draw(|f| {
            ui::draw(f, &mut app);
            palette.apply(f.buffer_mut());
        })?;
        if let Some(img) = app.image.take() {
            if app.reduced || app.modal.is_some() || app.reveal() < 1.0 || !shown || sent.elapsed() >= Duration::from_millis(33) {
                let mut out = stdout().lock();
                let a = img.area;
                gfx::kitty::place(&mut out, &img.px, a.x, a.y, a.width, a.height, seq)?;
                out.flush()?;
                (shown, seq, sent) = (true, seq + 1, Instant::now());
            }
        } else if shown {
            gfx::kitty::remove(&mut stdout())?;
            stdout().flush()?;
            shown = false;
        }
        app.settle();
        if let Some(o) = app.outcome.take() {
            return Ok(o);
        }
        let deadline = Duration::from_millis(app.frame_ms()).saturating_sub(last.elapsed());
        if event::poll(deadline)? {
            app.on_event(event::read()?);
            while event::poll(Duration::ZERO)? {
                app.on_event(event::read()?);
            }
        }
    }
}
