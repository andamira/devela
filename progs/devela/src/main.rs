//
//! The `devela` binary.
//

#![forbid(unsafe_code)]

mod config;
mod detect;

use config::{Config, Find, Need, Note};
use detect::{Detector, State};
use devela::{
    AppInfo, AppPaths, AppPathsNative, BuildInfo, Env, ExitCode, Path, PathBuf, build_info,
};
use std::{fmt::Write, fs};

const HELP: &str = include_str!("help.txt");
const BUILD: BuildInfo = build_info!();

fn main() -> ExitCode {
    let args: Vec<String> = Env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match words.as_slice() {
        [] | ["-h" | "--help" | "help"] => Ok((HELP.into(), true)),
        ["-V" | "--version"] => Ok((format!("{BUILD}\n"), true)),
        ["--paths"] => Ok((paths(), true)),
        ["needs"] => project().map(|(_, config)| (list(&config), true)),
        ["status", goals @ ..] if !goals.iter().any(|g| g.starts_with('-')) => {
            project().and_then(|(path, config)| status(&path, &config, goals))
        }
        ["needs" | "status", word, ..] | [word, ..] => {
            eprintln!("devela: unexpected `{word}`. See `devela --help`.");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok((text, good)) => {
            print!("{text}");
            if good { ExitCode::SUCCESS } else { ExitCode::FAILURE }
        }
        Err(error) => {
            eprintln!("devela: {error}");
            ExitCode::from(2)
        }
    }
}

/// Finds and reads the file of the current project.
fn project() -> Result<(PathBuf, Config), String> {
    let dir = Env::current_dir().map_err(|e| format!("can't read the current folder: {e}"))?;
    let path = config::find(&dir).ok_or(format!("no {} in this project", config::FILE))?;
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let config = Config::read(&text).map_err(|note| place(&path, &note))?;
    for note in &config.ignored {
        eprintln!("devela: ignored, {}", place(&path, note));
    }
    Ok((path, config))
}

/// Shows where the files and the tools are.
fn paths() -> String {
    let mut out = String::new();
    let mut line = |name: &str, path: Option<PathBuf>, none: &str| {
        _ = match path {
            Some(path) if path.exists() => writeln!(out, "{name}: {}", path.display()),
            Some(path) => writeln!(out, "{name}: {} (doesn't exist)", path.display()),
            None => writeln!(out, "{name}: {none}"),
        };
    };
    let home = |var: &str, dir: &str| {
        let set = Env::var_os(var).filter(|s| !s.is_empty()).map(PathBuf::from);
        set.or_else(|| Some(Env::home_dir()?.join(dir)))
    };
    let info = AppInfo::new("net.andamira", "devela", "devela");
    let user = AppPathsNative::new(info).map(|p| p.app_in_config("config.toml".as_ref()));

    line("Project config", Env::current_dir().ok().and_then(|d| config::find(&d)), "none here");
    line("User config, not used yet", user, "there's no home folder");
    line("Program", Env::current_exe().ok(), "unknown");
    line("Rustup", detect::command("rustup"), "not on PATH");
    line("Toolchains", home("RUSTUP_HOME", ".rustup").map(|p| p.join("toolchains")), "unknown");
    line("Cargo", home("CARGO_HOME", ".cargo"), "unknown");
    out
}

/// Shows which goals are ready, and what the others miss.
///
/// With names, it shows all that those goals need, and whether all of them are ready.
fn status(path: &Path, config: &Config, names: &[&str]) -> Result<(String, bool), String> {
    if let Some(name) = names.iter().find(|n| !config.goals.iter().any(|g| g.name == **n)) {
        return Err(format!("there's no goal `{name}` in {}", path.display()));
    }
    let detector = Detector::new(path.parent().expect("a file is in a folder"));
    // only what's asked for, and each need only once
    let asked = |goal: &str| names.is_empty() || names.contains(&goal);
    let goals: Vec<_> = config.goals.iter().filter(|g| asked(&g.name)).collect();
    let states: Vec<(&Need, State)> = config
        .needs
        .iter()
        .filter(|need| names.is_empty() || goals.iter().any(|g| g.needs.contains(&need.name)))
        .map(|need| (need, detector.detect(need.find.as_ref())))
        .collect();

    let (mut out, mut ready) = (String::new(), true);
    for goal in goals {
        let needs: Vec<_> = states.iter().filter(|(n, _)| goal.needs.contains(&n.name)).collect();
        let found = needs.iter().filter(|(_, state)| state.is_found()).count();
        if found == needs.len() {
            _ = writeln!(out, "{}: ready", goal.name);
        } else {
            ready = false;
            _ = writeln!(out, "{}: {found} of {}", goal.name, needs.len());
        }
        for (need, state) in needs {
            show(&mut out, need, state, !names.is_empty());
        }
    }
    let alone: Vec<_> = states
        .iter()
        .filter(|(n, state)| {
            !state.is_found() && !config.goals.iter().any(|g| g.needs.contains(&n.name))
        })
        .collect();
    if !alone.is_empty() {
        out.push_str("without a goal:\n");
        alone.iter().for_each(|(need, state)| show(&mut out, need, state, false));
    }
    Ok((out, ready || names.is_empty()))
}

/// Writes the state of a need. The ones found are only written if `all`.
fn show(out: &mut String, need: &Need, state: &State, all: bool) {
    let (word, text) = match state {
        State::Found(_) if !all => return,
        State::Found(text) => ("found", text),
        State::Missing(text) => ("missing", text),
        State::Unknown(text) => ("unknown", text),
    };
    _ = writeln!(out, "  {}: {word}, {text}", need.name);
    if let (false, Some(get)) = (state.is_found(), need.get()) {
        _ = writeln!(out, "    get: {get}");
    }
}

/// Writes a note after its place, as `path:line:column`.
fn place(path: &Path, Note { at, text }: &Note) -> String {
    format!("{}:{at}: {text}", path.display())
}

fn list(config: &Config) -> String {
    let mut out = String::new();
    for goal in &config.goals {
        _ = writeln!(out, "{}: {}", goal.name, goal.needs.join(", "));
    }
    if !config.goals.is_empty() && !config.needs.is_empty() {
        out.push('\n');
    }
    for need in &config.needs {
        let (kind, value) = match &need.find {
            Some(Find::Command(s)) => ("command ", s.as_str()),
            Some(Find::Target(s)) => ("target ", s.as_str()),
            Some(Find::Toolchain(s)) => ("toolchain ", s.as_str()),
            Some(Find::Path(s)) => ("path ", s.as_str()),
            None => ("no way to detect it", ""),
        };
        _ = writeln!(out, "{}: {kind}{value}", need.name);
        if let Some(get) = need.get() {
            _ = writeln!(out, "  get: {get}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "
        [goal.good]\nneeds = ['here']
        [goal.bad]\nneeds = ['here', 'gone', 'vague']
        [need.here]\npath = 'Cargo.toml'\nget = 'unused'
        [need.gone]\npath = 'gone'\nget = 'make it'
        [need.vague]
        [need.alone]\npath = 'alone'";

    fn run(names: &[&str]) -> Result<(String, bool), String> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(config::FILE);
        let root = format!("{}/", env!("CARGO_MANIFEST_DIR"));
        let (text, good) = status(&path, &Config::read(TEXT).unwrap(), names)?;
        Ok((text.replace(&root, ""), good))
    }

    #[test]
    fn status_of_all() {
        let text = "good: ready\nbad: 1 of 3\n  gone: missing, path gone\n    get: make it\n  \
            vague: unknown, the file doesn't say how to detect it\n\
            without a goal:\n  alone: missing, path alone\n";
        assert_eq!(run(&[]), Ok((text.into(), true)));
    }
    #[test]
    fn status_of_some() {
        assert_eq!(run(&["good"]), Ok(("good: ready\n  here: found, Cargo.toml\n".into(), true)));
        assert!(!run(&["good", "bad"]).unwrap().1);
        assert!(run(&["ugly"]).is_err());
    }
}
