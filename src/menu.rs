//! The panel's category tree (revamp.md §III).
use crate::action::Action;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum Source {
    SshKeys,
    OllamaModels,
    Disks,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Prompt {
    Repo,
    SkillSearch,
    NixSearch,
    NixShell,
}

#[derive(Clone, Debug)]
pub enum Kind {
    Menu(Vec<Node>),
    Dynamic(Source),
    Ask(Prompt),
    Run(Action),
    /// Unselectable line (section divider or notice).
    Note,
    Back,
    Exit,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub label: String,
    pub hint: String,
    pub shape: &'static str,
    pub kind: Kind,
}

impl Node {
    pub fn new(label: &str, hint: &str, shape: &'static str, kind: Kind) -> Self {
        Self { label: label.into(), hint: hint.into(), shape, kind }
    }
    pub fn run(label: &str, hint: &str, a: Action) -> Self {
        Self::new(label, hint, "", Kind::Run(a))
    }
    pub fn note(label: &str) -> Self {
        Self::new(label, "", "", Kind::Note)
    }
    pub fn selectable(&self) -> bool {
        !matches!(self.kind, Kind::Note)
    }
    /// Count shown on the slab: children for static menus, '?' for dynamic/prompt.
    pub fn badge(&self) -> String {
        match &self.kind {
            Kind::Menu(c) => format!("▸ {}", c.len()),
            Kind::Dynamic(_) => "▸ ··".into(),
            Kind::Ask(_) => "▸ >_".into(),
            Kind::Exit => "⏎".into(),
            _ => String::new(),
        }
    }
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map_or_else(|| PathBuf::from("/"), PathBuf::from)
}

const SYSTEMD_REPORT: &str = "printf 'SYSTEM  %s\\n' \"$(systemctl is-system-running)\"; \
systemctl --failed --no-pager; \
printf '\\nUSER    %s\\n' \"$(systemctl --user is-system-running)\"; \
systemctl --user --failed --no-pager";

pub fn root() -> Vec<Node> {
    let h = home();
    let panhandler = h.join("Code/lowcache-git/thePanhandler");
    let nixcfg = h.join(".nix-config");
    let ai = |name: &str, bin: &str| Node::run(name, bin, Action::cmd([bin]));
    vec![
        Node::new("NETWORK", "thePanhandler // make", "globe", Kind::Run(Action::cmd(["make"]).in_dir(panhandler))),
        Node::new(
            "SYSTEM",
            "disks · units · load",
            "torus",
            Kind::Menu(vec![
                Node::new("S.M.A.R.T.", "smartctl -a", "", Kind::Dynamic(Source::Disks)),
                Node::run("SYSTEMD", "failed units", Action::cmd(["sh", "-c", SYSTEMD_REPORT])),
                Node::run("MONITOR", "htop", Action::cmd(["htop"])),
            ]),
        ),
        Node::new(
            "CODE",
            "repos · git",
            "nested_cubes",
            Kind::Menu(vec![
                Node::new("REPO", "~/Code → lazygit", "", Kind::Ask(Prompt::Repo)),
                Node::new(
                    "GIT",
                    "skills · keys",
                    "",
                    Kind::Menu(vec![
                        Node::new("SKILL SEARCH", "gh skill search", "", Kind::Ask(Prompt::SkillSearch)),
                        Node::new("SSH-ADD", "load an identity", "", Kind::Dynamic(Source::SshKeys)),
                    ]),
                ),
            ]),
        ),
        Node::new(
            "AI",
            "agents · models",
            "icosphere",
            Kind::Menu(vec![
                ai("CLAUDE", "claude"),
                ai("MUSE", "muse"),
                ai("CODEX", "codex"),
                ai("OPENCODE", "opencode"),
                ai("ANTIGRAVITY", "antigravity"),
                ai("NODECODE", "nodecode"),
                Node::new("OLLAMA", "local models", "", Kind::Dynamic(Source::OllamaModels)),
            ]),
        ),
        Node::new(
            "POWER",
            "session · machine",
            "hyperboloid",
            Kind::Menu(vec![
                Node::run("REBOOT", "systemctl reboot", Action::cmd(["systemctl", "reboot"]).confirmed("REBOOT THE MACHINE")),
                Node::run("SHUTDOWN", "systemctl poweroff", Action::cmd(["systemctl", "poweroff"]).confirmed("POWER OFF THE MACHINE")),
                Node::run(
                    "LOGOUT",
                    "niri // quit",
                    Action::cmd(["niri", "msg", "action", "quit", "--skip-confirmation"]).confirmed("END THE SESSION"),
                ),
            ]),
        ),
        Node::new(
            "NIX",
            "volnix · nixpkgs",
            "hex_lattice",
            Kind::Menu(vec![
                Node::run("VOLNIX CONFIG", "~/.nix-config // make", Action::cmd(["make"]).in_dir(nixcfg)),
                Node::new("SEARCH NIXPKGS", "nix search", "", Kind::Ask(Prompt::NixSearch)),
                Node::new("NIX-SHELL", "nix-shell -p", "", Kind::Ask(Prompt::NixShell)),
            ]),
        ),
        Node::new("TERM", "open prompt", "terrain", Kind::Exit),
    ]
}
