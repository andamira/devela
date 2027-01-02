//
//! The system, through devela's functions for Linux, without `std`.
//

use super::prelude::*;
use devela::{CString, Duration, TimeSource, is};
use devela::{Linux, LinuxError, LinuxInstant, LinuxOpenOptions};

/// The file descriptors of the standard output and error.
const OUTPUT: i32 = 1;
const ERROR: i32 = 2;
/// The most bytes in the value of a variable.
const VARIABLE: usize = 4096;

fn c_string(path: &str) -> Result<CString, String> {
    CString::new(path).map_err(|_| "the path has a null character".into())
}
fn to_text(error: LinuxError) -> String {
    error.to_string()
}

/// Returns the arguments, without the name of the program.
pub(crate) fn args() -> Result<Vec<String>, String> {
    let line = read("/proc/self/cmdline").map_err(|e| format!("/proc/self/cmdline: {e}"))?;
    let args = line.strip_suffix(b"\0").unwrap_or(&line).split(|&byte| byte == 0);
    let text = |arg: &[u8]| {
        let error = |_| format!("{} isn't UTF-8", String::from_utf8_lossy(arg));
        String::from_utf8(arg.into()).map_err(error)
    };
    args.skip(1).map(text).collect()
}
/// Returns the value of an environment variable.
pub(crate) fn variable(name: &str) -> Option<String> {
    let mut buf = [0; VARIABLE];
    let value = Linux::initial_env(name.as_bytes(), &mut buf).ok()??;
    String::from_utf8(value.into()).ok()
}

pub(crate) fn read(path: &str) -> Result<Vec<u8>, String> {
    let mut file =
        Linux::open_fd(&c_string(path)?, LinuxOpenOptions::read_only()).map_err(to_text)?;
    // Not every file knows its size, like the ones of the system or a pipe.
    let (mut data, mut len) = (vec![], 0);
    loop {
        is! { data.len() - len < 0x8000, data.resize((data.len() * 2).max(0x1_0000), 0) }
        let read = file.read_raw(&mut data[len..]).map_err(to_text)?;
        len += read;
        if read == 0 {
            data.truncate(len);
            return Ok(data);
        }
    }
}
/// Returns whether there's something at the path.
pub(crate) fn exists(path: &str) -> bool {
    c_string(path).is_ok_and(|path| Linux::path_exists(&path))
}
/// Writes a file, replacing the one that is there.
pub(crate) fn write(path: &str, data: &[u8]) -> Result<(), String> {
    Linux::write_file(&c_string(path)?, data).map_err(to_text)
}
/// Returns whether both paths are of the same file, that exists.
pub(crate) fn is_same_file(a: &str, b: &str) -> bool {
    let id = |path: &str| {
        let stat = Linux::stat_path(&c_string(path).ok()?).ok()?;
        Some((stat.dev(), stat.ino()))
    };
    id(a).is_some_and(|a| Some(a) == id(b))
}
/// Gives the name of everything in a directory, and whether it's another one.
pub(crate) fn visit_directory(
    path: &str,
    mut visit: impl FnMut(String, bool),
) -> Result<(), String> {
    let mut names = vec![];
    let each = |name: &[u8]| names.extend(String::from_utf8(name.into()));
    Linux::visit_dir(&c_string(path)?, each).map_err(to_text)?;
    for name in names {
        let is_dir = c_string(&format!("{path}/{name}"))
            .is_ok_and(|path| Linux::path_is_dir(&path).unwrap_or(false));
        visit(name, is_dir);
    }
    Ok(())
}

/// Returns whether the standard output is a terminal.
pub(crate) fn is_terminal() -> bool {
    Linux::is_terminal_fd(OUTPUT)
}
/// Writes in the standard output. It doesn't matter if whoever reads it has left.
pub(crate) fn print(text: &str) {
    let _ = Linux::write_fd_all(OUTPUT, text.as_bytes());
}
pub(crate) fn write_error(text: &str) {
    let _ = Linux::write_fd_all(ERROR, text.as_bytes());
}

/// Returns the time since some moment, always the same, with a clock that never goes back.
pub(crate) fn now() -> Duration {
    Duration::from_nanos(LinuxInstant::time_now())
}

/// The clock of the waits of the frontends, in nanoseconds.
pub(crate) type Point = u64;
/// Returns when a wait ends, or never without one.
pub(crate) fn deadline(wait: Option<Duration>) -> devela::TimeDeadline<Point> {
    use devela::TimeDeadline;
    let nanos = wait.and_then(|wait| u64::try_from(wait.as_nanos()).ok());
    nanos.and_then(TimeDeadline::after::<LinuxInstant>).unwrap_or(TimeDeadline::Never)
}
