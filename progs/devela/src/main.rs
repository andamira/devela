//
//! The `devela` binary.
//

#![forbid(unsafe_code)]

mod config;

use config::{Config, Find, Note};
use devela::{BuildInfo, Env, ExitCode, Path, build_info};
use std::{fmt::Write, fs};

const HELP: &str = include_str!("help.txt");
const BUILD: BuildInfo = build_info!();

fn main() -> ExitCode {
    let args: Vec<String> = Env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["-h" | "--help" | "help"] => print!("{HELP}"),
        ["-V" | "--version"] => println!("{BUILD}"),
        ["needs"] => match needs() {
            Ok(text) => print!("{text}"),
            Err(error) => {
                eprintln!("devela: {error}");
                return ExitCode::FAILURE;
            }
        },
        ["needs", word, ..] | [word, ..] => {
            eprintln!("devela: unexpected `{word}`. See `devela --help`.");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

/// Lists what the project declares. It doesn't detect anything yet.
fn needs() -> Result<String, String> {
    let dir = Env::current_dir().map_err(|e| format!("can't read the current folder: {e}"))?;
    let path = config::find(&dir).ok_or(format!("no {} in this project", config::FILE))?;
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let config = Config::read(&text).map_err(|note| place(&path, &note))?;
    for note in &config.ignored {
        eprintln!("devela: ignored, {}", place(&path, note));
    }
    Ok(list(&config))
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
        if let Some(get) = &need.get {
            _ = writeln!(out, "  get: {get}");
        }
    }
    out
}
