//
//! The `devela` binary.
//

#![forbid(unsafe_code)]

mod config;
mod detect;
mod msrv;
mod report;

use config::{Config, Goal, Need, Note};
use detect::Detector;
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
        ["needs", goals @ ..] if !goals.iter().any(|g| g.starts_with('-')) => project()
            .and_then(|(path, config)| needs(&path, &config, goals))
            .map(|text| (text, true)),
        ["msrv"] => project().and_then(|(path, config)| {
            let root = path.parent().expect("a file is in a folder");
            Ok((msrv::show(root, &config)?, true))
        }),
        ["status", goals @ ..] if !goals.iter().any(|g| g.starts_with('-')) => {
            project().and_then(|(path, config)| status(&path, &config, goals))
        }
        ["needs" | "status" | "msrv", word, ..] | [word, ..] => {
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

/// Finds the goals with these names.
fn goals<'a>(path: &Path, config: &'a Config, names: &[&str]) -> Result<Vec<&'a Goal>, String> {
    let find = |name: &&str| {
        config.goals.iter().find(|g| g.name == **name).ok_or_else(|| {
            let all: Vec<&str> = config.goals.iter().map(|g| g.name.as_str()).collect();
            format!("there's no goal `{name}` in {}. It has: {}", path.display(), all.join(", "))
        })
    };
    names.iter().map(find).collect()
}

/// Shows the goals and the needs of the project, without looking for them.
fn needs(path: &Path, config: &Config, names: &[&str]) -> Result<String, String> {
    if names.is_empty() {
        return Ok(report::needs(config));
    }
    let goals = goals(path, config, names)?;
    Ok(report::needs_of(&goals, &needed(config, &goals)))
}

/// Shows which goals are ready, and what the others miss.
///
/// With names, it shows all that those goals need, and returns whether they have it.
fn status(path: &Path, config: &Config, names: &[&str]) -> Result<(String, bool), String> {
    let goals = goals(path, config, names)?;
    let detector = Detector::new(path.parent().expect("a file is in a folder"));
    let needs = if names.is_empty() {
        config.needs.iter().collect()
    } else {
        needed(config, &goals)
    };
    let seen: Vec<_> = needs.iter().map(|n| (*n, detector.detect(n.find.as_ref()))).collect();
    if names.is_empty() {
        return Ok((report::status(config, &seen), true));
    }
    Ok((report::status_of(&goals, &seen), seen.iter().all(|(_, state)| state.is_found())))
}

/// The needs of some goals, once each.
fn needed<'a>(config: &'a Config, goals: &[&Goal]) -> Vec<&'a Need> {
    let needed = |need: &&Need| goals.iter().any(|g| g.needs.contains(&need.name));
    config.needs.iter().filter(needed).collect()
}

/// Writes a note after its place, as `path:line:column`.
fn place(path: &Path, Note { at, text }: &Note) -> String {
    format!("{}:{at}: {text}", path.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "
        [goal.good]\nneeds = ['here']
        [goal.bad]\nneeds = ['gone', 'here', 'vague']
        [need.here]\npath = 'Cargo.toml'\nget = 'unused'
        [need.gone]\npath = 'nowhere'\nget = 'make it'\nnote = 'see it'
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
        let text = "\
Ready:
  good

Missing:
  bad  1 of 3  gone, vague?

Missing, without a goal:
  alone

Unknown (?):
  the file doesn't say how to detect it

To get them:
  make it

Notes:
  gone  see it
";
        assert_eq!(run(&[]), Ok((text.into(), true)));
    }
    #[test]
    fn status_of_some() {
        let text = "good: ready\n  found    here  Cargo.toml\n";
        assert_eq!(run(&["good"]), Ok((text.into(), true)));
        let (text, good) = run(&["bad"]).unwrap();
        assert!(!good);
        assert!(text.starts_with(
            "bad: 1 of 3\n  missing  gone   path nowhere\n  found    here   Cargo.toml\n"
        ));
        assert!(run(&["ugly"]).is_err());
    }
}
