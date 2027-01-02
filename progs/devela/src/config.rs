//
//! What a project declares in its `.devela.toml`.
//

use devela::{
    Path, PathBuf, TextIndex, TextLineColumn, TomlEvent, TomlEvents, TomlKey, TomlScalar, TomlSlot,
};

/// The name of the file, at the root of a project.
pub const FILE: &str = ".devela.toml";

/// Something the project wants to do, and the needs it has.
#[derive(Debug, PartialEq)]
pub struct Goal {
    pub name: String,
    pub needs: Vec<String>,
}

/// Something that must exist on the machine.
#[derive(Debug, PartialEq)]
pub struct Need {
    pub name: String,
    /// How to detect it, if the file says so.
    pub find: Option<Find>,
    /// The command that gets it.
    pub get: Option<String>,
    /// Anything else to know, like where it's explained.
    pub note: Option<String>,
}
impl Need {
    fn new(name: String) -> Self {
        Self { name, find: None, get: None, note: None }
    }
    /// Returns how to get it, which for a Rust target doesn't have to be written.
    pub fn get(&self) -> Option<String> {
        match (&self.get, &self.find) {
            (Some(get), _) => Some(get.clone()),
            (None, Some(Find::Target(target))) => Some(format!("rustup target add {target}")),
            _ => None,
        }
    }
}

/// How to detect a need.
#[derive(Debug, PartialEq)]
pub enum Find {
    /// A program on `PATH`.
    Command(String),
    /// A target of the Rust toolchain.
    Target(String),
    /// A toolchain known by rustup.
    Toolchain(String),
    /// A file or a folder.
    Path(String),
}
impl Find {
    /// Returns the kind of thing, and which one.
    pub fn parts(&self) -> (&'static str, &str) {
        match self {
            Self::Command(s) => ("command", s),
            Self::Target(s) => ("target", s),
            Self::Toolchain(s) => ("toolchain", s),
            Self::Path(s) => ("path", s),
        }
    }
}

/// A message about a place of the file.
#[derive(Debug, PartialEq)]
pub struct Note {
    pub at: TextLineColumn,
    pub text: String,
}

/// The contents of the file, in the order they're written.
#[derive(Debug, Default)]
pub struct Config {
    pub goals: Vec<Goal>,
    pub needs: Vec<Need>,
    /// What was ignored because it isn't known.
    pub ignored: Vec<Note>,
}

/// Finds the file in `dir` or above it, without leaving its git repository.
pub fn find(dir: &Path) -> Option<PathBuf> {
    for dir in dir.ancestors() {
        let file = dir.join(FILE);
        if file.is_file() {
            return Some(file);
        }
        if dir.join(".git").exists() {
            break;
        }
    }
    None
}

/// The table being read.
enum Table {
    /// Before the first header.
    Top,
    Goal,
    Need,
    /// Unknown, and already noted.
    Other,
}

/// A value, as far as this file needs it.
enum Value {
    Text(String),
    List(Vec<(String, TextIndex)>),
    Other,
}

impl Config {
    /// Reads the text of the file.
    ///
    /// What isn't known is ignored, and noted. Anything else unexpected is an error.
    pub fn read(text: &str) -> Result<Self, Note> {
        let mut reader = Reader { text, events: TomlEvents::new(text) };
        let mut config = Self::default();
        // first, that it's valid and nothing is defined twice
        let mut slots = vec![TomlSlot::EMPTY; 1024];
        TomlEvents::validate(text, &mut slots)
            .map_err(|e| reader.note(e.at.index, e.kind.to_string()))?;
        let mut table = Table::Top;
        // the needs that the goals name, to look for them at the end
        let mut named = Vec::new();
        // the Rust targets that the goals name, which are needs without a table
        let mut targets = Vec::new();

        while let Some(event) = reader.next()? {
            let at = reader.at();
            match event {
                TomlEvent::Table(key) => {
                    let parts: Vec<String> = key.parts().map(|p| p.to_cow().into_owned()).collect();
                    table = match parts.as_slice() {
                        [kind, name] if kind == "goal" => {
                            config.goals.push(Goal { name: name.clone(), needs: Vec::new() });
                            Table::Goal
                        }
                        [kind, name] if kind == "need" => {
                            config.needs.push(Need::new(name.clone()));
                            Table::Need
                        }
                        _ => {
                            config.ignored.push(reader.unknown(at, "table", key));
                            Table::Other
                        }
                    };
                }
                TomlEvent::ArrayTable(key) => {
                    config.ignored.push(reader.unknown(at, "table", key));
                    table = Table::Other;
                }
                TomlEvent::Key(key) => {
                    let value = reader.value()?;
                    match table {
                        Table::Goal
                            if key.decoded_eq(&["needs"]) || key.decoded_eq(&["targets"]) =>
                        {
                            let Value::List(list) = value else {
                                let text =
                                    format!("`{}` must be a list of names", key.as_written());
                                return Err(reader.note(at, text));
                            };
                            let goal = config.goals.last_mut().expect("inside a goal");
                            goal.needs.extend(list.iter().map(|(name, _)| name.clone()));
                            if key.decoded_eq(&["needs"]) {
                                named.extend(list);
                            } else {
                                targets.extend(list.into_iter().map(|(name, _)| name));
                            }
                        }
                        Table::Need => {
                            let need = config.needs.last_mut().expect("inside a need");
                            let find = match key.as_written() {
                                "command" => Some(Find::Command as fn(String) -> Find),
                                "target" => Some(Find::Target as _),
                                "toolchain" => Some(Find::Toolchain as _),
                                "path" => Some(Find::Path as _),
                                "get" | "note" => None,
                                _ => {
                                    config.ignored.push(reader.unknown(at, "key", key));
                                    continue;
                                }
                            };
                            let Value::Text(value) = value else {
                                let text = format!("`{}` must be a string", key.as_written());
                                return Err(reader.note(at, text));
                            };
                            match find {
                                None if key.decoded_eq(&["get"]) => need.get = Some(value),
                                None => need.note = Some(value),
                                Some(_) if need.find.is_some() => {
                                    let text = "a need is detected in only one way";
                                    return Err(reader.note(at, text));
                                }
                                Some(find) => need.find = Some(find(value)),
                            }
                        }
                        Table::Other => {}
                        _ => config.ignored.push(reader.unknown(at, "key", key)),
                    }
                }
                // `value` takes the rest, after their key
                _ => {}
            }
        }
        for name in targets {
            if !config.needs.iter().any(|n| n.name == name) {
                let find = Some(Find::Target(name.clone()));
                config.needs.push(Need { find, ..Need::new(name) });
            }
        }
        for (name, at) in named {
            if !config.needs.iter().any(|n| n.name == name) {
                return Err(reader.note(at, format!("there's no `[need.{name}]`")));
            }
        }
        Ok(config)
    }
}

/// The events of a file, with errors that say where they are.
struct Reader<'a> {
    text: &'a str,
    events: TomlEvents<'a>,
}
impl<'a> Reader<'a> {
    fn next(&mut self) -> Result<Option<TomlEvent<'a>>, Note> {
        self.events.next_event().map_err(|e| self.note(e.at.index, e.kind.to_string()))
    }
    /// Where the last event starts.
    fn at(&self) -> TextIndex {
        self.events.range().start
    }
    fn note(&self, at: TextIndex, text: impl Into<String>) -> Note {
        Note {
            at: TextLineColumn::locate(self.text.as_bytes(), at),
            text: text.into(),
        }
    }
    fn unknown(&self, at: TextIndex, what: &str, key: TomlKey) -> Note {
        self.note(at, format!("unknown {what} `{}`", key.as_written()))
    }
    /// Reads the whole value that follows a key.
    fn value(&mut self) -> Result<Value, Note> {
        let (mut depth, mut list, mut only_text) = (0, Vec::new(), true);
        while let Some(event) = self.next()? {
            match event {
                TomlEvent::ArrayStart | TomlEvent::InlineStart => {
                    only_text &= depth == 0 && event == TomlEvent::ArrayStart;
                    depth += 1;
                }
                TomlEvent::ArrayEnd | TomlEvent::InlineEnd => depth -= 1,
                TomlEvent::Value(TomlScalar::String(s)) if depth == 0 => {
                    return Ok(Value::Text(s.to_cow().into_owned()));
                }
                TomlEvent::Value(TomlScalar::String(s)) => {
                    list.push((s.to_cow().into_owned(), self.at()));
                }
                _ => only_text = false,
            }
            if depth == 0 {
                break;
            }
        }
        Ok(if only_text { Value::List(list) } else { Value::Other })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(text: &str) -> (u32, u32, String) {
        let Note { at, text } = Config::read(text).unwrap_err();
        (at.line, at.column, text)
    }

    #[test]
    fn goals_and_needs() {
        let c = Config::read(
            "[goal.spectrum]\nneeds = [\"z80\", 'fuse'] # two\n\n\
             [need.z80]\ntoolchain = \"rust-z80\"\nget = \"see \\\"README\\\"\"\n\
             [need.fuse]\ncommand = \"fuse\"\n",
        )
        .unwrap();
        assert_eq!(
            c.goals,
            [Goal {
                name: "spectrum".into(),
                needs: vec!["z80".into(), "fuse".into()]
            }]
        );
        assert_eq!(c.needs[0].find, Some(Find::Toolchain("rust-z80".into())));
        assert_eq!(c.needs[0].get.as_deref(), Some("see \"README\""));
        assert_eq!(
            c.needs[1],
            Need {
                name: "fuse".into(),
                find: Some(Find::Command("fuse".into())),
                get: None,
                note: None
            }
        );
        assert!(c.ignored.is_empty());
    }
    #[test]
    fn errors_say_where() {
        assert_eq!(error("[goal.a]\nneeds = [\"b\"]"), (2, 10, "there's no `[need.b]`".into()));
        assert_eq!(error("[goal.a]\nneeds = \"b\"").2, "`needs` must be a list of names");
        assert_eq!(error("[goal.a]\nneeds = [\"b\", 3]").2, "`needs` must be a list of names");
        assert_eq!(
            error("[need.a]\n[need.a]"),
            (2, 7, "repeated or redefined key or table".into())
        );
        assert_eq!(error("[need.a]\npath = true").2, "`path` must be a string");
        assert_eq!(error("[need.a]\npath = \"a\"\ncommand = \"a\"").0, 3);
        assert_eq!(error("[need.a]\npath \"a\"").2, "expected `=`");
    }
    #[test]
    fn unknown_is_noted() {
        let c = Config::read("x = [1, [2]]\nz = 1\n[need.a]\ncolor = \"red\"\n[other]\ny = 1\n")
            .unwrap();
        let notes: Vec<_> = c.ignored.iter().map(|n| (n.at.line, n.text.as_str())).collect();
        assert_eq!(
            notes,
            [
                (1, "unknown key `x`"),
                (2, "unknown key `z`"),
                (4, "unknown key `color`"),
                (5, "unknown table `other`")
            ]
        );
    }
    #[test]
    fn targets_know_how_to_be_gotten() {
        let c = Config::read("[need.a]\ntarget = 't'\n[need.b]\ncommand = 'b'").unwrap();
        assert_eq!(c.needs[0].get().as_deref(), Some("rustup target add t"));
        assert_eq!(c.needs[1].get(), None);
    }
    #[test]
    fn goals_name_targets() {
        let c = Config::read(
            "[goal.a]\nneeds = ['x']\ntargets = ['t', 'x']\n[goal.b]\ntargets = ['t']\n\
             [need.x]\ncommand = 'x'\nnote = 'n'",
        )
        .unwrap();
        assert_eq!(c.goals[0].needs, ["x", "t", "x"]);
        assert_eq!(c.needs.len(), 2);
        assert_eq!(c.needs[0].note.as_deref(), Some("n"));
        assert_eq!(c.needs[1].find, Some(Find::Target("t".into())));
    }
    #[test]
    fn empty() {
        assert!(Config::read("").unwrap().goals.is_empty());
    }
}
