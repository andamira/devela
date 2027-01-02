//
//! Whether the machine has what a project needs.
//

use crate::config::Find;
use devela::{Env, Path, PathBuf};
use std::{cell::OnceCell, process::Command};

/// What was found out about a need.
#[derive(Debug, PartialEq)]
pub enum State {
    /// It's there. Holds where, or its full name.
    Found(String),
    /// It isn't there. Holds what was looked for.
    Missing(String),
    /// It couldn't be told. Holds why.
    Unknown(String),
}
impl State {
    pub fn is_found(&self) -> bool {
        matches!(self, Self::Found(_))
    }
}

/// Lines printed by a program, or why they couldn't be read.
pub type Lines = Result<Vec<String>, String>;

/// Looks for needs, asking rustup at most once for each list.
pub struct Detector<'a> {
    /// The root of the project, where relative paths start.
    root: &'a Path,
    targets: OnceCell<Lines>,
    toolchains: OnceCell<Lines>,
}
impl<'a> Detector<'a> {
    pub fn new(root: &'a Path) -> Self {
        Self {
            root,
            targets: OnceCell::new(),
            toolchains: OnceCell::new(),
        }
    }

    /// Looks for a need.
    pub fn detect(&self, find: Option<&Find>) -> State {
        match find {
            None => State::Unknown("the file doesn't say how to detect it".into()),
            Some(Find::Command(name)) => match command(name) {
                Some(path) => State::Found(path.display().to_string()),
                None => State::Missing(format!("command {name}")),
            },
            Some(Find::Path(written)) => self.path(written),
            Some(Find::Target(name)) => {
                let lines = self
                    .targets
                    .get_or_init(|| rustup(self.root, &["target", "list", "--installed"]));
                listed(lines, "target", name, |line| line == name)
            }
            Some(Find::Toolchain(name)) => {
                let lines =
                    self.toolchains.get_or_init(|| rustup(self.root, &["toolchain", "list"]));
                listed(lines, "toolchain", name, |line| is_toolchain(line, name))
            }
        }
    }

    fn path(&self, written: &str) -> State {
        match expand(written, |name| Env::var(name).ok(), Env::home_dir()) {
            Ok(path) => {
                let path = self.root.join(path);
                let text = path.display().to_string();
                if path.exists() {
                    State::Found(text)
                } else {
                    State::Missing(format!("path {text}"))
                }
            }
            Err(why) => State::Missing(format!("path {written} ({why})")),
        }
    }
}

/// Runs rustup in a project, where its toolchain applies, and returns the lines it prints.
pub fn rustup(root: &Path, args: &[&str]) -> Lines {
    let out = Command::new("rustup").args(args).current_dir(root).output();
    let out = out.map_err(|e| format!("can't run rustup: {e}"))?;
    if !out.status.success() {
        let text = String::from_utf8_lossy(&out.stderr);
        return Err(format!("rustup: {}", text.lines().next().unwrap_or("it failed")));
    }
    Ok(String::from_utf8_lossy(&out.stdout).lines().map(String::from).collect())
}

fn listed(lines: &Lines, what: &str, name: &str, is: impl Fn(&str) -> bool) -> State {
    match lines {
        Err(why) => State::Unknown(why.clone()),
        Ok(lines) => {
            // rustup marks some toolchains after their name, like `(active, default)`
            let mut names = lines.iter().filter_map(|line| line.split_whitespace().next());
            match names.find(|line| is(line)) {
                Some(line) => State::Found(line.into()),
                None => State::Missing(format!("{what} {name}")),
            }
        }
    }
}

/// Whether an installed toolchain is the one with this name, which may leave out the host.
fn is_toolchain(installed: &str, name: &str) -> bool {
    match installed.strip_prefix(name) {
        Some("") => true,
        // `nightly` isn't `nightly-2026-12-01-HOST`, nor `rust` is `rust-z80`
        Some(rest) => rest.strip_prefix('-').is_some_and(|host| {
            host.starts_with(|c: char| c.is_ascii_alphabetic()) && host.matches('-').count() >= 2
        }),
        None => false,
    }
}

/// Finds a program in the folders of `PATH`.
pub fn command(name: &str) -> Option<PathBuf> {
    let name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let dirs = Env::var_os("PATH")?;
    std::env::split_paths(&dirs).map(|dir| dir.join(&name)).find(|path| is_program(path))
}
#[cfg(unix)]
fn is_program(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
#[cfg(not(unix))]
fn is_program(path: &Path) -> bool {
    path.is_file()
}

/// Replaces a first part of `~` or `$NAME`.
fn expand(
    written: &str,
    var: impl Fn(&str) -> Option<String>,
    home: Option<PathBuf>,
) -> Result<PathBuf, String> {
    let (first, rest) = written.split_once('/').unwrap_or((written, ""));
    let base = if first == "~" {
        home.ok_or("there's no home folder")?
    } else if let Some(name) = first.strip_prefix('$') {
        var(name).filter(|s| !s.is_empty()).ok_or(format!("${name} isn't set"))?.into()
    } else {
        return Ok(written.into());
    };
    Ok(if rest.is_empty() { base } else { base.join(rest) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toolchain_names() {
        let host = "x86_64-unknown-linux-gnu";
        for (installed, name, is) in [
            ("rust-z80", "rust-z80", true),
            ("rust-z80", "rust", false),
            (&format!("nightly-{host}"), "nightly", true),
            (&format!("nightly-{host}"), &format!("nightly-{host}"), true),
            (&format!("nightly-2026-12-01-{host}"), "nightly", false),
            (&format!("nightly-2026-12-01-{host}"), "nightly-2026-12-01", true),
            (&format!("1.100.1-{host}"), "1.100", false),
        ] {
            assert_eq!(is_toolchain(installed, name), is, "{installed} {name}");
        }
    }
    #[test]
    fn rustup_lists() {
        let lines = Ok(vec!["stable-x86_64-unknown-linux-gnu (active, default)".into()]);
        let state = listed(&lines, "toolchain", "stable", |line| is_toolchain(line, "stable"));
        assert_eq!(state, State::Found("stable-x86_64-unknown-linux-gnu".into()));
        let state = listed(&lines, "toolchain", "esp", |line| is_toolchain(line, "esp"));
        assert_eq!(state, State::Missing("toolchain esp".into()));
        let state = listed(&Err("no".into()), "toolchain", "esp", |_| true);
        assert_eq!(state, State::Unknown("no".into()));
    }
    #[test]
    fn paths() {
        let var = |name: &str| (name == "NDK").then(|| "/opt/ndk".to_string());
        let expand = |text| expand(text, var, Some("/home/me".into()));
        assert_eq!(expand("a/b"), Ok("a/b".into()));
        assert_eq!(expand("~/a"), Ok("/home/me/a".into()));
        assert_eq!(expand("$NDK"), Ok("/opt/ndk".into()));
        assert_eq!(expand("$NDK/a/b"), Ok("/opt/ndk/a/b".into()));
        assert_eq!(expand("$SDK/a"), Err("$SDK isn't set".into()));
    }
}
