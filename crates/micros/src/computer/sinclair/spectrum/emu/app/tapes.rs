//
//! The tapes and snapshots that are opened while the machine runs, and the menu to choose them.
//

use super::{
    host::{self, prelude::*},
    volume::Volume,
};
use core::cell::OnceCell;
use devela::{EventKey, Key, KeyPad, KeyState, RouteList, is};
use devela_micros::SpectrumSnapshot;

/// The extension of the tapes.
const TAP: &str = "tap";

/// Returns whether the file is a tape, by its extension.
pub(super) fn is_tape(path: &str) -> bool {
    host::extension(path).is_some_and(|ext| ext.eq_ignore_ascii_case(TAP))
}

/// Returns the format of the snapshot, if the file is one, by its extension.
pub(super) fn snapshot_format(path: &str) -> Option<SpectrumSnapshot> {
    SpectrumSnapshot::from_extension(host::extension(path)?)
}

/// Keeps the contents of every tape that is opened.
///
/// The machine borrows them, so they can't be forgotten before it.
#[derive(Default)]
pub(super) struct Shelf(OnceCell<Box<(Vec<u8>, Self)>>);
impl Shelf {
    pub(super) fn put(&self, data: Vec<u8>) -> &[u8] {
        let mut shelf = self;
        while let Some(taken) = shelf.0.get() {
            shelf = &taken.1;
        }
        &shelf.0.get_or_init(|| Box::new((data, Self::default()))).0
    }
}

/// What a machine has besides itself.
pub(super) struct Media<'a> {
    /// What runs without a tape.
    pub(super) name: &'a str,
    /// Where the inserted tape is from.
    pub(super) tape: Option<&'a str>,
    /// The snapshot that is running.
    pub(super) snapshot: Option<&'a str>,
    /// Where to keep the next ones.
    pub(super) shelf: &'a Shelf,
    pub(super) volume: Volume,
}

/// What is done with a menu after pressing a key.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Choice {
    None,
    /// The menu has changed.
    Show,
    Close,
    /// Insert a tape, and also start again and load it. Or open a snapshot.
    Insert {
        path: String,
        load: bool,
    },
    Remove,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Entry {
    /// Take out the tape that is inserted.
    Remove,
    Parent,
    Directory(String),
    /// A tape or a snapshot.
    File(String),
}

/// A menu to choose a file, by going around the directories or by writing its path.
pub(super) struct Menu {
    /// The path. What goes after the last slash filters the entries.
    text: String,
    /// Everything in the directory of the path.
    files: Vec<Entry>,
    /// The ones to show.
    entries: Vec<Entry>,
    selected: usize,
    inserted: bool,
    note: Option<String>,
}

impl Menu {
    /// The most characters in a line.
    const WIDTH: usize = 56;
    /// The most entries at the same time.
    const ENTRIES: usize = 14;
    const HELP: [&str; 4] = [
        "Enter   Open it. A tape is only inserted",
        "F5      Start the machine again, and load the tape",
        "Tab     Complete what is written",
        "Escape  Close",
    ];

    /// Shows the directory of the last tape. `inserted` tells if it's in the machine.
    pub(super) fn new(last: Option<&str>, inserted: bool) -> Self {
        let mut text = last.unwrap_or_default().to_owned();
        let name = text.split_off(text.rfind('/').map_or(0, |i| i + 1));
        let mut menu = Self {
            text,
            files: vec![],
            entries: vec![],
            selected: 0,
            inserted,
            note: None,
        };
        menu.read();
        if let Some(at) = menu.entries.iter().position(|e| *e == Entry::File(name.clone())) {
            menu.selected = at;
        }
        menu
    }
    /// Tells something until another key is pressed.
    pub(super) fn tell(&mut self, note: String) {
        self.note = Some(note);
    }

    /// Divides the path in the directory, with its slash, and the filter.
    fn parts(&self) -> (&str, &str) {
        self.text.split_at(self.text.rfind('/').map_or(0, |i| i + 1))
    }
    /// Reads the directory.
    fn read(&mut self) {
        let directory = expand(self.parts().0);
        let directory = is![directory.is_empty(), ".", &directory];
        self.files.clear();
        let visited = host::visit_directory(directory, |name, is_directory| {
            if is_directory {
                self.files.push(Entry::Directory(name));
            } else if is_tape(&name) || snapshot_format(&name).is_some() {
                self.files.push(Entry::File(name));
            }
        });
        self.note = visited.err();
        self.files.sort_by_cached_key(|entry| match entry {
            Entry::Directory(name) => (0, name.to_lowercase()),
            Entry::File(name) => (1, name.to_lowercase()),
            _ => (2, String::new()),
        });
        self.filter();
    }
    /// Chooses the entries that have what is written.
    fn filter(&mut self) {
        let filter = self.parts().1.to_lowercase();
        self.entries.clear();
        if filter.is_empty() {
            is! { self.inserted, self.entries.push(Entry::Remove) }
            is! { self.parts().0 != "/", self.entries.push(Entry::Parent) }
        }
        let first = self.entries.len();
        let shown = self.files.iter().filter(|entry| match entry {
            Entry::Directory(name) | Entry::File(name) => {
                name.to_lowercase().contains(&filter)
                    && (!name.starts_with('.') || filter.starts_with('.'))
            }
            _ => false,
        });
        self.entries.extend(shown.cloned());
        self.selected = first.min(self.entries.len().saturating_sub(1));
    }

    /// Handles a key.
    pub(super) fn key(&mut self, event: EventKey) -> Choice {
        is! { event.state == KeyState::Release, return Choice::None }
        self.note = None;
        let last = self.entries.len().saturating_sub(1);
        // For the keys that are repeated.
        let up = |n: usize| Some(self.selected.saturating_sub(n));
        let down = |n: usize| Some((self.selected + n).min(last));
        let selected = match event.semantic {
            Key::Up => up(1),
            Key::Down => down(1),
            Key::PageUp => up(Self::ENTRIES / 2),
            Key::PageDown => down(Self::ENTRIES / 2),
            Key::Home => up(last),
            Key::End => down(last),
            _ => None,
        };
        let writes = !event.mods.has_control() && !event.mods.has_alt();
        if let Some(selected) = selected {
            self.selected = selected;
        } else {
            match event.semantic {
                Key::Char(c) if writes && !c.is_control() => self.write(c),
                Key::Space => self.write(' '),
                Key::Backspace => {
                    is! { self.text.pop() == Some('/'), self.read(), self.filter() }
                }
                Key::Left => self.open_parent(),
                Key::Right | Key::Tab => self.complete(),
                // These aren't repeated, so as not to do more than what is wanted.
                _ if event.state == KeyState::Repeat => return Choice::None,
                Key::Enter | Key::Pad(KeyPad::Enter) => return self.choose(false),
                Key::Fn(5) => return self.choose(true),
                Key::Escape | Key::Insert | Key::Fn(12) => return Choice::Close,
                _ => return Choice::None,
            }
        }
        Choice::Show
    }
    fn write(&mut self, c: char) {
        self.text.push(c);
        is! { c == '/', self.read(), self.filter() }
    }
    /// Writes the selected entry, opening it if it's a directory.
    fn complete(&mut self) {
        match self.entries.get(self.selected).cloned() {
            Some(Entry::Parent) => self.open_parent(),
            Some(Entry::Directory(name)) => {
                self.text.truncate(self.parts().0.len());
                self.text += &name;
                self.write('/');
            }
            Some(Entry::File(name)) => {
                self.text.truncate(self.parts().0.len());
                self.text += &name;
                self.filter();
            }
            Some(Entry::Remove) | None => {}
        }
    }
    /// Opens the directory above, with the one that is left selected.
    fn open_parent(&mut self) {
        let mut text = expand(self.parts().0);
        text.truncate(text.trim_end_matches('/').len());
        let at = text.rfind('/').map_or(0, |i| i + 1);
        let left = match &text[at..] {
            "" if self.parts().0.starts_with('/') => return, // there's nothing above
            "" | "." | ".." => {
                text += is![text.is_empty(), "../", "/../"];
                None
            }
            _ => Some(Entry::Directory(text.split_off(at))),
        };
        self.text = text;
        self.read();
        if let Some(at) = self.entries.iter().position(|entry| Some(entry) == left.as_ref()) {
            self.selected = at;
        }
    }
    fn choose(&mut self, load: bool) -> Choice {
        match self.entries.get(self.selected) {
            Some(Entry::Remove) => return Choice::Remove,
            Some(Entry::Parent) => self.open_parent(),
            Some(Entry::Directory(_)) => self.complete(),
            Some(Entry::File(name)) => {
                let path = expand(self.parts().0) + name;
                return Choice::Insert { path, load };
            }
            // It can have another extension.
            None if !self.parts().1.is_empty() => {
                return Choice::Insert { path: expand(&self.text), load };
            }
            None => return Choice::None,
        }
        Choice::Show
    }

    /// Returns the lines to show, that fit in some columns and rows if there are enough.
    pub(super) fn page(&self, [cols, rows]: [usize; 2]) -> Vec<String> {
        let width = cols.min(Self::WIDTH);
        // with everything there are 9 lines more
        let shown = rows.saturating_sub(5 + Self::HELP.len()).clamp(3, Self::ENTRIES);
        let first = RouteList::visible_around(self.selected, self.entries.len(), shown).start;

        let of = is![self.entries.is_empty(), 0, self.selected + 1];
        let title = format!("Open a tape or a snapshot ({of} of {})", self.entries.len());
        // Always as wide, so that it doesn't move.
        let mut lines = vec![format!("{:<width$}", cut_end(&title, width))];
        lines.push(String::new());
        lines.push(format!("{}_", cut_start(&self.text, width.saturating_sub(1))));
        lines.push(String::new());
        for i in first..first + shown {
            let text = match self.entries.get(i) {
                Some(Entry::Remove) => "(take out the tape)",
                Some(Entry::Parent) => "../",
                Some(Entry::Directory(name)) => &format!("{name}/"),
                Some(Entry::File(name)) => name,
                None if i == 0 => "(nothing)",
                None => "",
            };
            let mark = is![i == self.selected && !self.entries.is_empty(), ">", " "];
            lines.push(format!("{mark} {}", cut_end(text, width.saturating_sub(2))));
        }
        lines.push(cut_end(self.note.as_deref().unwrap_or_default(), width));
        lines.extend(Self::HELP.map(|line| cut_end(line, width)));
        lines
    }
}

/// Returns the path with the home directory instead of `~`.
fn expand(text: &str) -> String {
    if let Some(rest) = text.strip_prefix("~/")
        && let Some(home) = host::variable("HOME")
    {
        return format!("{}/{rest}", home.trim_end_matches('/'));
    }
    text.into()
}
/// Leaves only what fits of a text, without its end.
pub(super) fn cut_end(text: &str, width: usize) -> String {
    is! { text.chars().count() <= width, return text.into() }
    let start: String = text.chars().take(width.saturating_sub(3)).collect();
    start + "..."
}
/// Leaves only what fits of a text, without its start.
fn cut_start(text: &str, width: usize) -> String {
    let len = text.chars().count();
    is! { len <= width, return text.into() }
    let end: String = text.chars().skip(len - width.saturating_sub(3)).collect();
    "...".to_owned() + &end
}

#[cfg(test)]
mod _test {
    use super::*;
    use std::{env, fs, process};

    #[test]
    fn shelf_keeps_everything() {
        let shelf = Shelf::default();
        let kept: Vec<_> = (0..9).map(|i| shelf.put(vec![i; 3])).collect();
        assert!(kept.iter().enumerate().all(|(i, data)| **data == [i as u8; 3]));
    }

    #[test]
    fn menu() {
        let dir = env::temp_dir().join(format!("devela-tapes-{}", process::id()));
        fs::create_dir_all(dir.join("Games")).unwrap();
        for name in ["b.tap", "A.TAP", ".hidden.tap", "other.txt", "Games/chase.tap", "Games/x.tap"]
        {
            fs::write(dir.join(name), []).unwrap();
        }
        let root = format!("{}/", dir.display());
        let mut menu = Menu::new(dir.join("b.tap").to_str(), true);
        /// Returns the marked line and how many entries there are.
        fn state(menu: &Menu) -> (String, usize) {
            let page = menu.page([200, 40]);
            let line = page.iter().find_map(|line| line.strip_prefix("> "));
            (line.unwrap_or_default().into(), menu.entries.len())
        }
        let press = |menu: &mut Menu, key| menu.key(EventKey::press(key));
        let write = |menu: &mut Menu, text: &str| {
            text.chars().for_each(|c| assert_eq!(press(menu, Key::Char(c)), Choice::Show));
        };
        // the last tape is selected, after the other options and the directories
        assert_eq!((state(&menu), &menu.text), (("b.tap".into(), 5), &root));
        let path = format!("{root}{}", "b.tap");
        assert_eq!(press(&mut menu, Key::Enter), Choice::Insert { path, load: false });
        assert_eq!(press(&mut menu, Key::Up), Choice::Show);
        assert_eq!(state(&menu).0, "A.TAP");
        press(&mut menu, Key::Home);
        assert_eq!(press(&mut menu, Key::Enter), Choice::Remove);
        // what is written filters, without distinguishing the case
        write(&mut menu, "AM");
        assert_eq!(state(&menu), ("Games/".into(), 1));
        assert_eq!(press(&mut menu, Key::Enter), Choice::Show);
        assert_eq!((state(&menu), &menu.text), (("chase.tap".into(), 4), &format!("{root}Games/")));
        write(&mut menu, "x");
        press(&mut menu, Key::Tab);
        assert_eq!((state(&menu).1, menu.text.ends_with("Games/x.tap")), (1, true));
        let path = format!("{root}{}", "Games/x.tap");
        assert_eq!(press(&mut menu, Key::Fn(5)), Choice::Insert { path, load: true });
        // back to where it was
        press(&mut menu, Key::Left);
        assert_eq!((state(&menu), &menu.text), (("Games/".into(), 5), &root));
        press(&mut menu, Key::Backspace);
        assert_eq!(menu.text, root.trim_end_matches('/'));
        write(&mut menu, "/.h");
        assert_eq!(state(&menu), (".hidden.tap".into(), 1));
        // any other file, by its whole name
        press(&mut menu, Key::Backspace);
        press(&mut menu, Key::Backspace);
        write(&mut menu, "other.txt");
        assert_eq!(state(&menu), (String::new(), 0));
        let path = format!("{root}{}", "other.txt");
        assert_eq!(press(&mut menu, Key::Enter), Choice::Insert { path, load: false });
        // a directory that doesn't exist
        write(&mut menu, "/");
        assert!(menu.note.is_some());
        assert_eq!(press(&mut menu, Key::Enter), Choice::Show);
        assert_eq!((menu.note.is_some(), &menu.text), (false, &root));
        assert_eq!(press(&mut menu, Key::Escape), Choice::Close);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn parents() {
        for (text, expected) in [
            ("/", "/"),
            ("/tmp/", "/"),
            ("/tmp/a", "/"),
            ("/usr/lib/", "/usr/"),
            ("", "../"),
            ("../", "../../"),
            ("a/", ""),
            ("a/b/", "a/"),
        ] {
            let mut menu = Menu::new(Some(text), false);
            menu.open_parent();
            assert_eq!(menu.text, expected, "{text}");
        }
    }

    #[test]
    fn page_fits() {
        let mut menu = Menu::new(None, false);
        menu.files = (0..99).map(|i| Entry::File(format!("{i}{}", "ñ".repeat(90)))).collect();
        menu.text = "é".repeat(90);
        menu.tell("no".repeat(90));
        menu.text += "/";
        menu.filter();
        for room in [[80, 40], [30, 18], [20, 12]] {
            for _ in 0..30 {
                let page = menu.page(room);
                assert_eq!(page.len(), (room[1]).min(9 + Menu::ENTRIES));
                assert!(page.iter().all(|line| line.chars().count() <= room[0].min(Menu::WIDTH)));
                assert_eq!(page.iter().filter(|line| line.starts_with('>')).count(), 1);
                menu.selected += 1;
            }
            menu.selected = 0;
        }
        menu.page([0, 0]);
    }
}
