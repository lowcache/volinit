//! Endpoints: a working directory plus argv, handed to the parent shell or run directly.
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    pub cwd: Option<PathBuf>,
    pub argv: Vec<String>,
    /// Some(prompt) = require a confirm modal before engaging.
    pub confirm: Option<String>,
}

impl Action {
    pub fn cmd<I, S>(argv: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self { cwd: None, argv: argv.into_iter().map(Into::into).collect(), confirm: None }
    }
    pub fn in_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.cwd = Some(dir.into());
        self
    }
    pub fn confirmed(mut self, prompt: &str) -> Self {
        self.confirm = Some(prompt.to_string());
        self
    }

    /// NUL-separated record: cwd ("." = stay), then argv (empty = cd only).
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let cwd = self.cwd.as_ref().map_or(".".into(), |p| p.to_string_lossy().into_owned());
        out.extend_from_slice(cwd.as_bytes());
        for a in &self.argv {
            out.push(0);
            out.extend_from_slice(a.as_bytes());
        }
        out
    }

    pub fn write_handoff(&self, path: &Path) -> io::Result<()> {
        let mut f = std::fs::File::create(path)?;
        f.write_all(&self.encode())
    }

    /// Fallback when no shell wrapper is present: run in the foreground.
    pub fn run_direct(&self) -> io::Result<Option<ExitStatus>> {
        let Some((prog, args)) = self.argv.split_first() else {
            if let Some(d) = &self.cwd {
                println!("{}", d.display());
            }
            return Ok(None);
        };
        let mut c = Command::new(prog);
        c.args(args);
        if let Some(d) = &self.cwd {
            c.current_dir(d);
        }
        c.status().map(Some)
    }
}

pub const FISH_INIT: &str = r#"function volinit --description 'volnix admin panel'
    set -l f (mktemp -t volinit.XXXXXX)
    command volinit --handoff $f $argv
    if test -s $f
        set -l parts (string split0 < $f)
        rm -f $f
        cd $parts[1]; or return 1
        if test (count $parts) -gt 1
            $parts[2..-1]
        end
    else
        rm -f $f
    end
end
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_cwd_and_argv() {
        let a = Action::cmd(["make", "switch"]).in_dir("/x y");
        assert_eq!(a.encode(), b"/x y\0make\0switch".to_vec());
    }

    #[test]
    fn encode_cd_only_and_no_cwd() {
        assert_eq!(Action::cmd(Vec::<String>::new()).in_dir("/r").encode(), b"/r".to_vec());
        assert_eq!(Action::cmd(["htop"]).encode(), b".\0htop".to_vec());
    }
}
