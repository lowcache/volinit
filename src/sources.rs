//! Dynamic submenu contents and prompt handling, read at the moment a menu opens.
use crate::action::Action;
use crate::menu::{home, Node, Prompt, Source};
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn expand(src: &Source) -> Vec<Node> {
    let nodes = match src {
        Source::SshKeys => ssh_keys(),
        Source::OllamaModels => ollama_models(),
        Source::Disks => disks(),
    };
    if nodes.iter().any(Node::selectable) { nodes } else { vec![Node::note("NOTHING FOUND")] }
}

fn ssh_keys() -> Vec<Node> {
    let dir = home().join(".ssh");
    let mut keys: Vec<PathBuf> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && is_private_key(p))
        .collect();
    keys.sort();
    keys.iter()
        .map(|p| {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            Node::run(&name.to_uppercase(), "ssh-add", Action::cmd(["ssh-add".to_string(), p.to_string_lossy().into_owned()]))
        })
        .collect()
}

fn is_private_key(p: &Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 64];
    let n = std::fs::File::open(p).and_then(|mut f| f.read(&mut head)).unwrap_or(0);
    String::from_utf8_lossy(&head[..n]).contains("PRIVATE KEY")
}

fn ollama_models() -> Vec<Node> {
    let mut nodes = vec![Node::run("OPEN WEBUI", "127.0.0.1:8080", Action::cmd(["xdg-open", "http://127.0.0.1:8080"]))];
    let out = Command::new("ollama").arg("list").output();
    let names: Vec<String> = match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout)
            .lines()
            .skip(1)
            .filter_map(|l| l.split_whitespace().next().map(str::to_string))
            .collect(),
        Err(_) => vec![],
    };
    if names.is_empty() {
        nodes.push(Node::note("NO MODELS PULLED"));
    }
    for n in names {
        nodes.push(Node::run(&n.to_uppercase(), "ollama run", Action::cmd(["ollama".to_string(), "run".into(), n])));
    }
    nodes
}

fn disks() -> Vec<Node> {
    let out = Command::new("lsblk").args(["-dno", "NAME,TYPE,SIZE,MODEL"]).output();
    let Ok(o) = out else { return vec![] };
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter_map(|l| {
            let mut f = l.split_whitespace();
            let (name, kind, size) = (f.next()?, f.next()?, f.next()?);
            let model: Vec<&str> = f.collect();
            (kind == "disk" && !name.starts_with("zram") && !name.starts_with("loop")).then(|| {
                Node::run(
                    &name.to_uppercase(),
                    &format!("{size} {}", model.join(" ")),
                    Action::cmd(["sudo".to_string(), "smartctl".into(), "-a".into(), format!("/dev/{name}")]),
                )
            })
        })
        .collect()
}

// ── prompts ──────────────────────────────────────────────────────────────

pub fn prompt_title(p: Prompt) -> &'static str {
    match p {
        Prompt::Repo => "CODE // SELECT REPO",
        Prompt::SkillSearch => "GIT // SKILL SEARCH",
        Prompt::NixSearch => "NIX // SEARCH NIXPKGS",
        Prompt::NixShell => "NIX // NIX-SHELL -P",
    }
}

pub fn prompt_hint(p: Prompt) -> &'static str {
    match p {
        Prompt::Repo => "path under ~/Code",
        Prompt::SkillSearch => "query",
        Prompt::NixSearch => "package or regex",
        Prompt::NixShell => "packages, space separated",
    }
}

/// Git repos under ~/Code (depth ≤ 4), as paths relative to ~/Code.
pub fn repo_candidates() -> Vec<String> {
    let root = home().join("Code");
    let mut out = Vec::new();
    walk(&root, &root, 0, &mut out);
    out.sort_by_key(|s| (s.len(), s.clone()));
    out
}

fn walk(root: &Path, dir: &Path, depth: usize, out: &mut Vec<String>) {
    if depth > 4 {
        return;
    }
    if dir != root && dir.join(".git").exists() {
        if let Ok(r) = dir.strip_prefix(root) {
            out.push(r.display().to_string());
        }
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name();
        if p.is_dir() && !name.to_string_lossy().starts_with('.') {
            walk(root, &p, depth + 1, out);
        }
    }
}

/// Case-insensitive subsequence-aware filter: substring hits first, then subsequence hits.
pub fn filter(cands: &[String], q: &str) -> Vec<String> {
    let q = q.trim().trim_start_matches("~/Code/").to_lowercase();
    if q.is_empty() {
        return cands.iter().take(64).cloned().collect();
    }
    let (mut sub, mut seq) = (vec![], vec![]);
    for c in cands {
        let l = c.to_lowercase();
        if l.contains(&q) {
            sub.push(c.clone());
        } else if is_subseq(&q, &l) {
            seq.push(c.clone());
        }
    }
    sub.extend(seq);
    sub
}

fn is_subseq(q: &str, s: &str) -> bool {
    let mut it = s.chars();
    q.chars().all(|c| it.any(|x| x == c))
}

/// Resolves typed repo input to a directory inside ~/Code, or None.
pub fn resolve_repo(input: &str) -> Option<PathBuf> {
    let root = home().join("Code");
    let t = input.trim();
    if t.is_empty() {
        return None;
    }
    let p = if let Some(r) = t.strip_prefix("~/") {
        home().join(r)
    } else if t.starts_with('/') {
        PathBuf::from(t)
    } else {
        root.join(t)
    };
    let p = p.canonicalize().ok()?;
    (p.is_dir() && p.starts_with(root.canonicalize().ok()?)).then_some(p)
}

/// Converts accepted prompt input into the endpoint; Err carries the message to flash.
pub fn prompt_action(p: Prompt, input: &str) -> Result<Action, &'static str> {
    let t = input.trim();
    match p {
        Prompt::Repo => resolve_repo(t).map(|d| Action::cmd(["lazygit"]).in_dir(d)).ok_or("NO SUCH DIRECTORY UNDER ~/Code"),
        _ if t.is_empty() => Err("INPUT REQUIRED"),
        Prompt::SkillSearch => Ok(Action::cmd(["gh", "skill", "search", t, "-L", "100"])),
        Prompt::NixSearch => Ok(Action::cmd(["nix", "search", "nixpkgs", t])),
        Prompt::NixShell => {
            let mut argv = vec!["nix-shell".to_string(), "-p".into()];
            argv.extend(t.split_whitespace().map(str::to_string));
            Ok(Action::cmd(argv))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_orders_substring_before_subsequence() {
        let c = vec!["lowcache/volinit".to_string(), "x/vxoxl".into(), "other".into()];
        assert_eq!(filter(&c, "vol"), vec!["lowcache/volinit".to_string(), "x/vxoxl".into()]);
    }

    #[test]
    fn prompt_validation() {
        assert!(prompt_action(Prompt::SkillSearch, "  ").is_err());
        let a = prompt_action(Prompt::NixShell, "jq  ripgrep").unwrap();
        assert_eq!(a.argv, vec!["nix-shell", "-p", "jq", "ripgrep"]);
        assert!(prompt_action(Prompt::Repo, "/etc").is_err());
    }
}
