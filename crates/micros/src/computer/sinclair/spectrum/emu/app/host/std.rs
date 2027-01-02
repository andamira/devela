//
//! The system, through the standard library.
//

use super::prelude::*;
use devela::Duration;
use std::{
    env, fs,
    io::{self, IsTerminal, Write},
    path::Path,
    sync::OnceLock,
    time::Instant,
};

/// Returns the arguments, without the name of the program.
pub(crate) fn args() -> Result<Vec<String>, String> {
    let text = |arg: std::ffi::OsString| {
        arg.into_string().map_err(|arg| format!("{} isn't UTF-8", arg.display()))
    };
    env::args_os().skip(1).map(text).collect()
}
/// Returns the value of an environment variable.
pub(crate) fn variable(name: &str) -> Option<String> {
    env::var(name).ok()
}

pub(crate) fn read(path: &str) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| e.to_string())
}
/// Returns whether there's something at the path.
pub(crate) fn exists(path: &str) -> bool {
    Path::new(path).exists()
}
/// Writes a file, replacing the one that is there.
pub(crate) fn write(path: &str, data: &[u8]) -> Result<(), String> {
    fs::write(path, data).map_err(|e| e.to_string())
}
/// Returns whether both paths are of the same file, that exists.
pub(crate) fn is_same_file(a: &str, b: &str) -> bool {
    let real = |path| fs::canonicalize(path).ok();
    real(a).is_some_and(|a| Some(a) == real(b))
}
/// Gives the name of everything in a directory, and whether it's another one.
pub(crate) fn visit_directory(
    path: &str,
    mut visit: impl FnMut(String, bool),
) -> Result<(), String> {
    for file in fs::read_dir(path).map_err(|e| e.to_string())?.flatten() {
        if let Ok(name) = file.file_name().into_string() {
            let is_dir = Path::new(path).join(&name).is_dir();
            visit(name, is_dir);
        }
    }
    Ok(())
}

/// Returns whether the standard output is a terminal.
pub(crate) fn is_terminal() -> bool {
    io::stdout().is_terminal()
}
/// Writes in the standard output. It doesn't matter if whoever reads it has left.
pub(crate) fn print(text: &str) {
    let _ = io::stdout().write_all(text.as_bytes());
}
pub(crate) fn write_error(text: &str) {
    let _ = io::stderr().write_all(text.as_bytes());
}

/// Returns the time since some moment, always the same, with a clock that never goes back.
pub(crate) fn now() -> Duration {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed()
}

/// The clock of the waits of the frontends.
pub(crate) type Point = Instant;
/// Returns when a wait ends, or never without one.
pub(crate) fn deadline(wait: Option<Duration>) -> devela::TimeDeadline<Point> {
    use devela::TimeDeadline;
    wait.and_then(TimeDeadline::after::<Instant>).unwrap_or(TimeDeadline::Never)
}
