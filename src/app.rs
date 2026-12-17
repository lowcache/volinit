//! Screen state, navigation, and transitions.
use crate::action::Action;
use crate::menu::{self, Kind, Node, Prompt};
use crate::sources;
use crate::status::{self, Status};
use crate::wire::{mesh::Mesh, shapes};
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind};
use ratatui::layout::Rect;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Intro,
    Panel,
}

pub struct Level {
    pub title: String,
    pub items: Vec<Node>,
    pub sel: usize,
    pub scroll: usize,
}

pub enum Modal {
    Input { prompt: Prompt, input: String, cands: Vec<String>, shown: Vec<String>, sel: Option<usize>, err: Option<(&'static str, Instant)> },
    Confirm { action: Action, text: String, yes: bool },
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Run(Action),
    Shell,
}

/// A tile is addressed by (stack level, item index); root categories are level 0.
pub type TileId = (usize, usize);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    Item(usize),
    Sliver(TileId),
    Cand(usize),
    Yes,
    No,
}

/// Animated tile rectangle in fractional cells.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Anim {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Anim {
    pub fn of(r: Rect) -> Self {
        Self { x: r.x as f32, y: r.y as f32, w: r.width as f32, h: r.height as f32 }
    }
    pub fn toward(&mut self, to: Anim, k: f32) {
        self.x += (to.x - self.x) * k;
        self.y += (to.y - self.y) * k;
        self.w += (to.w - self.w) * k;
        self.h += (to.h - self.h) * k;
    }
    pub fn rect(&self) -> Rect {
        Rect::new(self.x.round().max(0.0) as u16, self.y.round().max(0.0) as u16, self.w.round().max(0.0) as u16, self.h.round().max(0.0) as u16)
    }
}

/// A tile of a level being left, folding back into its parent.
pub struct Ghost {
    pub a: Anim,
    pub to: Anim,
}

#[derive(Clone, Copy, Default)]
pub struct Orbit {
    pub yaw: f32,
    pub focus: f32,
}

impl Orbit {
    pub fn advance(&mut self, active: bool, dt: f32) {
        let target = if active { 1.0 } else { 0.0 };
        let change = (target - self.focus) * (1.0 - (-dt * 9.0).exp());
        self.focus += change;
        let integrated = target * dt - change / 9.0;
        self.yaw = (self.yaw + 0.22 * dt + 0.88 * integrated).rem_euclid(std::f32::consts::TAU);
    }
}

pub struct App {
    pub screen: Screen,
    pub t0: Instant,
    pub stack: Vec<Level>,
    pub modal: Option<Modal>,
    pub reduced: bool,
    pub direction: i8,
    pub modal_at: Option<Instant>,
    entering: bool,
    leaving: Option<(Instant, Outcome)>,
    pub outcome: Option<Outcome>,
    pub status: Arc<Mutex<Status>>,
    pub hits: Vec<(Rect, Hit)>,
    pub orbits: Vec<Orbit>,
    pub meshes: HashMap<&'static str, Mesh>,
    /// When the selection last changed (drives detail reveal).
    pub sel_t: Instant,
    /// Some(cell px) when drawing through the kitty graphics protocol.
    pub cell_px: Option<(u16, u16)>,
    pub image: Option<crate::ui::Img>,
    pub tiles: HashMap<TileId, Anim>,
    pub ghosts: Vec<Ghost>,
    pub last_draw: Option<Instant>,
}

impl App {
    pub fn new(intro: bool, cell_px: Option<(u16, u16)>) -> Self {
        let meshes = shapes::NAMES.iter().filter_map(|n| shapes::by_name(n).map(|m| (*n, m))).collect();
        let root = menu::root();
        Self {
            screen: if intro { Screen::Intro } else { Screen::Panel },
            t0: Instant::now(),
            orbits: vec![Orbit::default(); root.len()],
            stack: vec![Level { title: "ROOT".into(), items: root, sel: 0, scroll: 0 }],
            modal: None,
            reduced: std::env::var_os("VOLINIT_REDUCED_MOTION").is_some(),
            direction: 1,
            modal_at: None,
            entering: true,
            leaving: None,
            outcome: None,
            status: status::spawn(),
            hits: vec![],
            meshes,
            sel_t: Instant::now(),
            cell_px,
            image: None,
            tiles: HashMap::new(),
            ghosts: vec![],
            last_draw: None,
        }
    }

    pub fn t(&self) -> f32 {
        self.t0.elapsed().as_secs_f32()
    }
    pub fn level(&self) -> &Level {
        self.stack.last().expect("root level")
    }
    fn level_mut(&mut self) -> &mut Level {
        self.stack.last_mut().expect("root level")
    }
    pub fn reveal(&self) -> f32 {
        if self.reduced { return 1.0; }
        if let Some((at, _)) = self.leaving.as_ref() {
            return (1.0 - at.elapsed().as_secs_f32() / 0.22).max(0.0);
        }
        if self.entering { (self.t() / 0.42).min(1.0) } else { 1.0 }
    }

    pub fn frame_ms(&self) -> u64 {
        if self.reduced { return 1000; }
        if self.screen == Screen::Intro { return if self.t() < 1.6 { 16 } else { 1000 }; }
        if self.leaving.is_some() || self.reveal() < 1.0 || self.sel_t.elapsed().as_secs_f32() < 0.65
            || self.modal_at.is_some_and(|at| at.elapsed().as_secs_f32() < 0.25) {
            return 16;
        }
        if self.modal.is_some() { 125 } else { 66 }
    }

    /// Shape of the root category currently open or selected.
    pub fn root_shape(&self) -> &'static str {
        let r = &self.stack[0];
        r.items.get(r.sel).map_or("globe", |n| n.shape)
    }

    pub fn settle(&mut self) {
        if self.reveal() <= 0.0 && self.outcome.is_none() {
            self.outcome = self.leaving.take().map(|(_, outcome)| outcome);
        }
    }

    fn finish(&mut self, o: Outcome) {
        if self.reduced || self.reveal() < 1.0 {
            self.outcome = Some(o);
        } else {
            self.leaving = Some((Instant::now(), o));
        }
    }

    pub fn on_event(&mut self, ev: Event) {
        if let Event::Key(k) = &ev {
            if k.kind == KeyEventKind::Press && k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) {
                self.outcome = Some(Outcome::Shell);
                return;
            }
        }
        if self.leaving.is_some() || self.outcome.is_some() {
            return;
        }
        match self.screen {
            Screen::Intro => {
                let go = match &ev {
                    Event::Key(k) => k.kind == KeyEventKind::Press,
                    Event::Mouse(m) => matches!(m.kind, MouseEventKind::Down(_)),
                    _ => false,
                };
                if go {
                    self.screen = Screen::Panel;
                    self.t0 = Instant::now();
                    self.sel_t = self.t0;
                }
            }
            Screen::Panel => {
                if matches!(&ev, Event::Key(k) if k.kind == KeyEventKind::Press) || matches!(&ev, Event::Mouse(m) if !matches!(m.kind, MouseEventKind::Moved)) {
                    self.entering = false;
                }
                if self.modal.is_some() {
                    self.modal_event(ev);
                } else {
                    self.panel_event(ev);
                    if self.modal.is_some() { self.modal_at = Some(Instant::now()); }
                }
            }
        }
    }

    fn panel_event(&mut self, ev: Event) {
        match ev {
            Event::Key(KeyEvent { code, kind: KeyEventKind::Press, .. }) => match code {
                KeyCode::Left | KeyCode::Char('h') | KeyCode::BackTab => self.step(-1),
                KeyCode::Right | KeyCode::Char('l') | KeyCode::Tab => self.step(1),
                KeyCode::Enter | KeyCode::Down | KeyCode::Char('j') | KeyCode::Char(' ') => self.engage(),
                KeyCode::Up | KeyCode::Char('k') | KeyCode::Backspace => self.back(),
                KeyCode::Esc | KeyCode::Char('q') => self.finish(Outcome::Shell),
                KeyCode::Char(c @ '1'..='9') => {
                    let i = c as usize - '1' as usize;
                    if let Some(&j) = self.selectable().get(i) {
                        self.select(j);
                        self.engage();
                    }
                }
                _ => {}
            },
            Event::Mouse(m) => {
                let hit = self.hit_at(m.column, m.row);
                match m.kind {
                    MouseEventKind::Moved => {
                        if let Some(Hit::Item(i)) = hit {
                            self.select(i);
                        }
                    }
                    MouseEventKind::Down(MouseButton::Left) => match hit {
                        Some(Hit::Item(i)) => {
                            self.select(i);
                            self.engage();
                        }
                        Some(Hit::Sliver(id)) => self.jump(id),
                        _ => {}
                    },
                    MouseEventKind::Down(MouseButton::Right) => self.back(),
                    MouseEventKind::ScrollUp => self.step(-1),
                    MouseEventKind::ScrollDown => self.step(1),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn hit_at(&self, x: u16, y: u16) -> Option<Hit> {
        self.hits.iter().rev().find(|(r, _)| x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height).map(|(_, h)| *h)
    }

    fn selectable(&self) -> Vec<usize> {
        self.level().items.iter().enumerate().filter(|(_, n)| n.selectable()).map(|(i, _)| i).collect()
    }

    fn select(&mut self, i: usize) {
        let l = self.level_mut();
        if i < l.items.len() && l.items[i].selectable() && l.sel != i {
            let forward = i > l.sel;
            l.sel = i;
            self.direction = if forward { 1 } else { -1 };
            self.sel_t = Instant::now();
        }
    }

    fn step(&mut self, d: isize) {
        let sel = self.selectable();
        if sel.is_empty() {
            return;
        }
        let cur = sel.iter().position(|&i| i == self.level().sel).unwrap_or(0) as isize;
        let n = sel.len() as isize;
        self.select(sel[((cur + d).rem_euclid(n)) as usize]);
        self.direction = d.signum() as i8;
    }

    /// Pops back to `depth` levels, folding the abandoned level's tiles into its parent.
    fn truncate(&mut self, depth: usize) {
        if depth == 0 || self.stack.len() <= depth {
            return;
        }
        let top = self.stack.len() - 1;
        let open = (top - 1, self.stack[top - 1].sel);
        if let Some(to) = self.tiles.get(&open).map(|a| Anim { x: a.x + a.w, w: 0.0, ..*a }) {
            for i in 0..self.stack[top].items.len() {
                if let Some(a) = self.tiles.remove(&(top, i)) {
                    self.ghosts.push(Ghost { a, to });
                }
            }
        }
        self.stack.truncate(depth);
        self.sel_t = Instant::now();
    }

    fn back(&mut self) {
        if self.stack.len() > 1 {
            let d = self.stack.len() - 1;
            self.truncate(d);
        }
    }

    /// Sliver click: an ancestor on the open path reopens its level; a root sibling opens directly.
    pub fn jump(&mut self, (k, i): TileId) {
        if k + 1 < self.stack.len() && self.stack[k].sel == i {
            self.truncate(k + 2);
            return;
        }
        if k == 0 && i < self.stack[0].items.len() {
            self.truncate(1);
            self.stack[0].sel = i;
            self.sel_t = Instant::now();
            if matches!(self.stack[0].items[i].kind, Kind::Menu(_) | Kind::Dynamic(_)) {
                self.engage();
            }
        }
    }

    fn engage(&mut self) {
        let l = self.level();
        let Some(node) = l.items.get(l.sel).cloned() else { return };
        let children = match node.kind {
            Kind::Menu(c) => Some(c),
            Kind::Dynamic(src) => Some(sources::expand(&src)),
            Kind::Ask(p) => {
                let cands = if p == Prompt::Repo { sources::repo_candidates() } else { vec![] };
                let shown = sources::filter(&cands, "");
                self.modal = Some(Modal::Input { prompt: p, input: String::new(), cands, shown, sel: None, err: None });
                None
            }
            Kind::Run(a) => {
                if let Some(text) = a.confirm.clone() {
                    self.modal = Some(Modal::Confirm { action: a, text, yes: false });
                } else {
                    self.finish(Outcome::Run(a));
                }
                None
            }
            Kind::Exit => {
                self.finish(Outcome::Shell);
                None
            }
            Kind::Back => {
                self.back();
                None
            }
            Kind::Note => None,
        };
        if let Some(mut items) = children {
            items.push(Node::new("BACK", "up a level", "", Kind::Back));
            items.push(Node::new("EXIT", "to shell", "", Kind::Exit));
            let sel = items.iter().position(Node::selectable).unwrap_or(0);
            self.stack.push(Level { title: node.label.clone(), items, sel, scroll: 0 });
            self.sel_t = Instant::now();
        }
    }

    fn modal_event(&mut self, ev: Event) {
        let click = match &ev {
            Event::Mouse(m) if matches!(m.kind, MouseEventKind::Down(MouseButton::Left)) => self.hit_at(m.column, m.row),
            _ => None,
        };
        let Some(modal) = self.modal.as_mut() else { return };
        let mut done: Option<Outcome> = None;
        let mut close = false;
        match modal {
            Modal::Confirm { action, yes, .. } => match ev {
                Event::Key(KeyEvent { code, kind: KeyEventKind::Press, .. }) => match code {
                    KeyCode::Left | KeyCode::Right | KeyCode::Tab | KeyCode::Char('h') | KeyCode::Char('l') => *yes = !*yes,
                    KeyCode::Char('y') => done = Some(Outcome::Run(action.clone())),
                    KeyCode::Char('n') | KeyCode::Backspace => close = true,
                    KeyCode::Enter => {
                        if *yes {
                            done = Some(Outcome::Run(action.clone()));
                        } else {
                            close = true;
                        }
                    }
                    KeyCode::Esc => done = Some(Outcome::Shell),
                    _ => {}
                },
                Event::Mouse(_) => match click {
                    Some(Hit::Yes) => done = Some(Outcome::Run(action.clone())),
                    Some(Hit::No) => close = true,
                    _ => {}
                },
                _ => {}
            },
            Modal::Input { prompt, input, cands, shown, sel, err } => {
                let mut refilter = false;
                let mut submit: Option<String> = None;
                match ev {
                    Event::Key(KeyEvent { code, kind: KeyEventKind::Press, modifiers, .. }) => match code {
                        KeyCode::Esc => done = Some(Outcome::Shell),
                        KeyCode::Backspace if input.is_empty() => close = true,
                        KeyCode::Backspace => {
                            input.pop();
                            refilter = true;
                        }
                        KeyCode::Char('u') if modifiers.contains(KeyModifiers::CONTROL) => {
                            input.clear();
                            refilter = true;
                        }
                        KeyCode::Char(c) => {
                            input.push(c);
                            refilter = true;
                        }
                        KeyCode::Down if !shown.is_empty() => *sel = Some(sel.map_or(0, |s| (s + 1).min(shown.len() - 1))),
                        KeyCode::Up => *sel = sel.and_then(|s| s.checked_sub(1)),
                        KeyCode::Tab => {
                            if let Some(c) = sel.and_then(|s| shown.get(s)).or(shown.first()) {
                                *input = c.clone();
                                refilter = true;
                            }
                        }
                        KeyCode::Enter => submit = Some(sel.and_then(|s| shown.get(s).cloned()).unwrap_or_else(|| input.clone())),
                        _ => {}
                    },
                    Event::Mouse(_) => {
                        if let Some(Hit::Cand(i)) = click {
                            submit = shown.get(i).cloned();
                        }
                    }
                    _ => {}
                }
                if refilter {
                    *shown = sources::filter(cands, input);
                    *sel = None;
                    *err = None;
                }
                if let Some(text) = submit {
                    match sources::prompt_action(*prompt, &text) {
                        Ok(a) => done = Some(Outcome::Run(a)),
                        Err(msg) => {
                            *err = Some((msg, Instant::now()));
                            *input = text;
                            *shown = sources::filter(cands, input);
                            *sel = None;
                        }
                    }
                }
            }
        }
        if let Some(o) = done {
            self.finish(o);
        } else if close {
            self.modal = None;
            self.modal_at = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Orbit;
    use std::f32::consts::TAU;

    #[test]
    fn focus_changes_preserve_rotation() {
        let mut orbit = Orbit { yaw: TAU - 0.001, focus: 0.5 };
        for active in [true, false, true] {
            let before = orbit;
            orbit.advance(active, 0.016);
            let delta = (orbit.yaw - before.yaw).rem_euclid(TAU);
            assert!(delta > 0.0 && delta < 0.018);
            assert!((orbit.focus - before.focus).abs() < 0.15);
            assert_eq!(orbit.focus > before.focus, active);
        }
    }
}
