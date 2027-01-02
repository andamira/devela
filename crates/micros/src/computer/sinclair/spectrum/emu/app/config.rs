//
//! The configuration file: the settings that don't have to be given every time.
//!
//! Each setting has the name of its option without the hyphens, and is applied
//! before the arguments.
//

use super::{
    args::{Group, Spectrum48Option as Opt},
    host::{self, prelude::*},
};
use devela::{TextLineColumn, TomlError, TomlEvent, TomlEvents, TomlKey, TomlScalar, TomlSlot, is};

/// The folder of the file, shared by every frontend.
const FOLDER: &str = "devela-spectrum";
/// The options that can also be set in the file, besides those of each frontend.
const SETTINGS: &[&str] =
    &["--rom", "--turbo-tape", "--volume", "--joystick", "--border", "--scale", "--no-status"];
/// The tables of the known frontends. Each one ignores those of the others.
const TABLES: &[&str] = &["terminal"];

/// How many different keys and tables the file can have.
const SLOTS: usize = 128;

/// A configuration file that was read.
pub(super) struct File {
    pub(super) path: String,
    pub(super) text: String,
}

/// Reads the given file, or the one in its usual place, if there is one.
pub(super) fn find(given: Option<&str>) -> Result<Option<File>, String> {
    let path = match given {
        Some(path) => path.into(),
        None => match usual_path() {
            Some(path) if host::exists(&path) => path,
            _ => return Ok(None),
        },
    };
    let bytes = host::read(&path).map_err(|e| format!("{path}: {e}"))?;
    match String::from_utf8(bytes) {
        Ok(text) => Ok(Some(File { path, text })),
        Err(_) => Err(format!("{path}: it isn't UTF-8")),
    }
}

/// Returns where the file is looked for, if the system tells.
fn usual_path() -> Option<String> {
    let absolute = |name| host::variable(name).filter(|path| is_absolute(path));
    let folder = if cfg!(windows) {
        absolute("APPDATA")?
    } else {
        absolute("XDG_CONFIG_HOME").or_else(|| Some(home()? + "/.config"))?
    };
    Some(format!("{folder}/{FOLDER}/config.toml"))
}
fn home() -> Option<String> {
    let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    host::variable(name).filter(|path| is_absolute(path))
}
fn is_absolute(path: &str) -> bool {
    match cfg!(windows) {
        true => path.starts_with(['/', '\\']) || path.get(1..2) == Some(":"),
        false => path.starts_with('/'),
    }
}

/// Returns a path that was written in the file at `config`.
///
/// A leading `~` is the home directory, and relative paths start where the file is.
pub(super) fn path_in(config: &str, path: &str) -> String {
    if let Some(rest) = path.strip_prefix("~/")
        && let Some(home) = home()
    {
        return format!("{home}/{rest}");
    }
    let separators: &[char] = if cfg!(windows) { &['/', '\\'] } else { &['/'] };
    match config.rfind(separators) {
        Some(end) if !is_absolute(path) => format!("{}{path}", &config[..=end]),
        _ => path.into(),
    }
}

/// Reads the settings, giving to `each` the name of their option with its value.
///
/// A frontend with its `own` options has them in its `table`.
/// Returns what should be warned about, like the unknown settings.
pub(super) fn read(
    file: &File,
    groups: &[Group],
    table: &str,
    own: &[Opt],
    mut each: impl FnMut(&'static str, &str) -> Result<(), String>,
) -> Result<Vec<String>, String> {
    let File { path, text } = file;
    let mut events = TomlEvents::new(text);
    let (mut warnings, mut header) = (vec![], vec![]);
    let located = |start, what: &str| {
        format!("{path}:{}: {what}", TextLineColumn::locate(text.as_bytes(), start))
    };
    let broken = |error: TomlError| located(error.at.index, &error.kind.to_string());
    TomlEvents::validate(text, &mut [TomlSlot::EMPTY; SLOTS]).map_err(broken)?;
    while let Some(event) = events.next_event().map_err(broken)? {
        let key = match event {
            TomlEvent::Table(key) | TomlEvent::ArrayTable(key) => {
                header = parts(key);
                continue;
            }
            TomlEvent::Key(key) => key,
            _ => continue,
        };
        let at = events.range().start;
        let mut full: Vec<String> = header.clone();
        full.extend(parts(key));
        let (of, name) = match &full[..] {
            [name] => ("", name.as_str()),
            [of, name] => (of.as_str(), name.as_str()),
            _ => ("?", ""),
        };
        let long = format!("--{name}");
        let opt = if of.is_empty() {
            let mut all = groups.iter().flat_map(|(_, opts)| *opts);
            all.find(|opt| opt.name == long && SETTINGS.contains(&opt.name))
        } else {
            own.iter().find(|opt| of == table && opt.name == long)
        };
        let Some(opt) = opt else {
            if of == table || !TABLES.contains(&of) {
                warnings.push(located(at, &format!("unknown setting `{}`", full.join("."))));
            }
            events.skip_value().map_err(broken)?;
            continue;
        };
        let value = events.next_event().map_err(broken)?;
        let fail = |what: &str| located(events.range().start, what);
        let value = match value {
            Some(TomlEvent::Value(TomlScalar::Bool(on))) if opt.is_flag() => {
                is! { on, each(opt.name, "").map_err(|e| fail(&e))? }
                continue;
            }
            Some(TomlEvent::Value(TomlScalar::String(string))) if !opt.is_flag() => string.to_cow(),
            Some(TomlEvent::Value(TomlScalar::Integer(number) | TomlScalar::Float(number)))
                if !opt.is_flag() =>
            {
                number.into()
            }
            _ => return Err(fail(&expected(opt))),
        };
        each(opt.name, &value).map_err(|e| fail(&e))?;
    }
    Ok(warnings)
}

/// Returns the decoded parts of a key.
fn parts(key: TomlKey) -> Vec<String> {
    key.parts().map(|part| part.to_cow().into_owned()).collect()
}

fn expected(opt: &Opt) -> String {
    let name = opt.name.trim_start_matches('-');
    is![
        opt.is_flag(),
        format!("expected true or false for `{name}`"),
        format!("expected a string for `{name}`")
    ]
}

#[cfg(test)]
mod _test {
    use super::*;

    const GROUPS: &[Group] = &[(
        "",
        &[
            Opt::value("--rom", "FILE", ""),
            Opt::value("--volume", "DB", ""),
            Opt::flag("--no-status", ""),
            Opt::flag("--help", ""),
        ],
    )];
    const OWN: &[Opt] = &[Opt::value("--style", "NAME", "")];

    /// Returns the settings and the warnings, as text.
    fn settings(text: &str, table: &str) -> Result<(String, Vec<String>), String> {
        let file = File { path: "c".into(), text: text.into() };
        let mut found = String::new();
        let warnings = read(&file, GROUPS, table, OWN, |name, value| {
            found += &format!("{name}[{value}] ");
            is![value == "bad", Err("a bad one".into()), Ok(())]
        })?;
        Ok((found.trim_end().into(), warnings))
    }

    #[test]
    fn read_settings() {
        let text = "# mine\nrom = '~/48.rom'\nvolume = -20\nno-status = true\n\
            [terminal]\n\"style\" = \"oct\\u0061nt\"\n";
        let all = "--rom[~/48.rom] --volume[-20] --no-status[] --style[octant]";
        assert_eq!(settings(text, "terminal"), Ok((all.into(), vec![])));
        // others ignore the table of the terminal
        let shared = "--rom[~/48.rom] --volume[-20] --no-status[]";
        assert_eq!(settings(text, ""), Ok((shared.into(), vec![])));
        let dotted = settings("terminal.style = 'x'\nno-status = false", "terminal");
        assert_eq!(dotted, Ok(("--style[x]".into(), vec![])));
    }
    #[test]
    fn warned_settings() {
        let text = "help = true\nlist = [1, [2]]\n[other]\nrom = 'a'\n[terminal]\nrom = 'b'";
        let (found, warnings) = settings(text, "terminal").unwrap();
        assert_eq!(found, "");
        let expected = [
            "c:1:1: unknown setting `help`",
            "c:2:1: unknown setting `list`",
            "c:4:1: unknown setting `other.rom`",
            "c:6:1: unknown setting `terminal.rom`",
        ];
        assert_eq!(warnings, expected);
    }
    #[test]
    fn wrong_settings() {
        for (text, expected) in [
            ("rom = true", "c:1:7: expected a string for `rom`"),
            ("rom = ['a']", "c:1:7: expected a string for `rom`"),
            ("no-status = 'yes'", "c:1:13: expected true or false for `no-status`"),
            ("\nvolume = 'bad'", "c:2:10: a bad one"),
            ("rom = 'a'\nrom = 'b'", "c:2:1: repeated or redefined key or table"),
            ("rom =", "c:1:6: expected a value"),
        ] {
            assert_eq!(settings(text, "").unwrap_err(), expected, "{text}");
        }
    }
    #[test]
    fn written_paths() {
        assert_eq!(path_in("/a/config.toml", "/b/48.rom"), "/b/48.rom");
        assert_eq!(path_in("/a/config.toml", "roms/48.rom"), "/a/roms/48.rom");
        assert_eq!(path_in("config.toml", "48.rom"), "48.rom");
        if let Some(home) = home() {
            assert_eq!(path_in("/a/c", "~/48.rom"), format!("{home}/48.rom"));
        }
    }
}
