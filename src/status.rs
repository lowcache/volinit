//! HUD readouts. Cheap /proc reads inline; slow ones (systemctl) on a thread.
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Default)]
pub struct Status {
    pub host: String,
    pub kernel: String,
    pub generation: String,
    pub failed: Option<(usize, usize)>,
    pub clock: String,
    up_base: f64,
    t0: Option<Instant>,
}

impl Status {
    pub fn uptime(&self) -> String {
        let s = self.up_base + self.t0.map_or(0.0, |t| t.elapsed().as_secs_f64());
        let s = s as u64;
        let (d, h, m) = (s / 86400, (s % 86400) / 3600, (s % 3600) / 60);
        if d > 0 { format!("{d}d {h:02}h") } else { format!("{h:02}h {m:02}m") }
    }
}

fn read(p: &str) -> String {
    std::fs::read_to_string(p).map(|s| s.trim().to_string()).unwrap_or_default()
}

fn clock() -> String {
    std::process::Command::new("date")
        .arg("+%H:%M")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn failed_count(user: bool) -> Option<usize> {
    let mut c = std::process::Command::new("systemctl");
    if user {
        c.arg("--user");
    }
    let o = c.args(["--failed", "--no-legend", "--plain"]).output().ok()?;
    Some(String::from_utf8_lossy(&o.stdout).lines().filter(|l| !l.trim().is_empty()).count())
}

pub fn spawn() -> Arc<Mutex<Status>> {
    let generation = std::fs::read_link("/nix/var/nix/profiles/system")
        .ok()
        .and_then(|p| {
            let s = p.to_string_lossy().into_owned();
            s.split('-').nth(1).map(|g| format!("gen {g}"))
        })
        .unwrap_or_default();
    let up_base = read("/proc/uptime").split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let st = Arc::new(Mutex::new(Status {
        host: read("/proc/sys/kernel/hostname"),
        kernel: read("/proc/sys/kernel/osrelease").split('-').next().unwrap_or("").to_string(),
        generation,
        failed: None,
        clock: String::new(),
        up_base,
        t0: Some(Instant::now()),
    }));
    let bg = Arc::clone(&st);
    std::thread::spawn(move || loop {
        let f = failed_count(false).zip(failed_count(true));
        let c = clock();
        if let Ok(mut s) = bg.lock() {
            s.failed = f;
            s.clock = c;
        }
        std::thread::sleep(Duration::from_secs(20));
    });
    st
}
