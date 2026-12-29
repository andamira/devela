//
//! The menu of the emulator: its settings, and what it can do.
//!
//! The rows are data, made by [`Info`][super::info::Info] each time that they are needed.
//! The session does what is chosen, the same as with the keys that do it directly.
//

use super::{
    host::prelude::*,
    session::Spectrum48Change,
    tapes::{cut_end, shown_part},
};
use devela::{EventKey, Key, KeyPad, KeyState, is};

/// Everything that can be changed or done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Style,
    Scale,
    Border,
    Status,
    Volume,
    Sound,
    Tape,
    TapeSpeed,
    TapeStart,
    Save,
    Reset,
    Quit,
}
impl Item {
    /// Returns the one that a function key changes or does without the menu.
    pub(super) const fn from_key(key: Key) -> Option<Self> {
        Some(match key {
            Key::Fn(2) => Self::Status,
            Key::Fn(3) => Self::Scale,
            Key::Fn(4) => Self::Border,
            Key::Fn(7) => Self::TapeStart,
            Key::Fn(8) => Self::TapeSpeed,
            Key::Fn(9) => Self::Style,
            Key::Fn(10) => Self::Quit,
            Key::Fn(11) => Self::Save,
            Key::Fn(12) => Self::Tape,
            _ => return None,
        })
    }
    const fn label(self) -> &'static str {
        match self {
            Self::Style => "Style",
            Self::Scale => "Scale",
            Self::Border => "Border",
            Self::Status => "Status",
            Self::Volume => "Volume",
            Self::Sound => "Sound",
            Self::Tape => "Tape",
            Self::TapeSpeed => "Tape speed",
            Self::TapeStart => "Tape starts",
            Self::Save => "Save the picture",
            Self::Reset => "Reset the machine",
            Self::Quit => "Quit",
        }
    }
    const fn key(self) -> &'static str {
        match self {
            Self::Style => "F9",
            Self::Scale => "F3",
            Self::Border => "F4",
            Self::Status => "F2",
            Self::Volume => "PgUp PgDn",
            Self::Tape => "F12",
            Self::TapeSpeed => "F8",
            Self::TapeStart => "F7",
            Self::Save => "F11",
            Self::Quit => "F10",
            Self::Sound | Self::Reset => "",
        }
    }
    /// Returns what a frontend has to do after its value changes.
    pub(super) const fn effect(self) -> Spectrum48Change {
        match self {
            Self::Style | Self::Scale | Self::Border | Self::Status => Spectrum48Change::Layout,
            _ => Spectrum48Change::Picture,
        }
    }
    /// Whether it has a value to change, besides what `Enter` does.
    const fn has_values(self) -> bool {
        matches!(
            self,
            Self::Style
                | Self::Scale
                | Self::Border
                | Self::Status
                | Self::Volume
                | Self::TapeSpeed
                | Self::TapeStart
        )
    }
}

/// Some options where one is chosen, also with the ones that can't be.
#[derive(Clone, Debug)]
pub(super) struct Choices {
    /// Their names, and whether they are possible.
    options: Vec<(&'static str, bool)>,
    at: usize,
}
impl Choices {
    pub(super) fn new(
        options: impl IntoIterator<Item = (&'static str, bool)>,
        chosen: &str,
    ) -> Self {
        let options: Vec<_> = options.into_iter().collect();
        let at = options.iter().position(|(name, _)| *name == chosen).unwrap_or(0);
        Self { options, at }
    }
    /// Creates them when everything is possible.
    pub(super) fn all<const N: usize>(names: [&'static str; N], chosen: &str) -> Self {
        Self::new(names.map(|name| (name, true)), chosen)
    }
    pub(super) fn chosen(&self) -> &'static str {
        self.options[self.at].0
    }
    /// Chooses the next possible one, or the previous one.
    pub(super) fn change(&mut self, forward: bool) {
        let len = self.options.len();
        let step = is![forward, 1, len - 1];
        let mut others = (1..=len).map(|i| (self.at + i * step) % len);
        self.at = others.find(|&at| self.options[at].1).unwrap_or(self.at);
    }
    /// Writes the possible ones, with the chosen one between brackets.
    pub(super) fn describe(&self) -> String {
        let options = self.options.iter().enumerate();
        let options = options.filter(|(at, (_, possible))| *possible || *at == self.at);
        let name = |(at, (name, _)): (usize, &(&str, bool))| {
            is![at == self.at, format!("[{name}]"), name.to_string()]
        };
        options.map(name).collect::<Vec<_>>().join("  ")
    }
    /// Writes the ones that aren't possible, or nothing.
    pub(super) fn describe_missing(&self) -> String {
        let missing = self.options.iter().filter(|(_, possible)| !possible);
        let missing: Vec<_> = missing.map(|(name, _)| *name).collect();
        is![missing.is_empty(), String::new(), format!("Not here: {}", missing.join(", "))]
    }
}

/// What the menu shows of an item.
#[derive(Debug)]
pub(super) struct Row {
    pub(super) item: Item,
    pub(super) value: String,
    /// What is told while it's selected.
    pub(super) notes: [String; 2],
}
impl Row {
    pub(super) fn new(item: Item, value: &str, notes: [&str; 2]) -> Self {
        Self {
            item,
            value: value.into(),
            notes: notes.map(String::from),
        }
    }
    /// Creates the one of some options, with something to tell about the chosen one.
    pub(super) fn choices(item: Item, choices: &Choices, note: &str) -> Self {
        Self::new(item, choices.chosen(), [&choices.describe(), note])
    }
}

/// What is done with the menu after pressing a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    None,
    /// The menu has changed.
    Show,
    Close,
    /// Change a value to the next one, or to the previous one.
    Change(Item, bool),
    Do(Item),
}

/// Where the menu is. It's the same the next time that it's opened.
#[derive(Clone, Copy, Debug)]
pub(super) struct Menu {
    selected: Item,
    /// Whether it shows the keys instead.
    pub(super) keys: bool,
}
impl Default for Menu {
    fn default() -> Self {
        Self { selected: Item::Style, keys: false }
    }
}
impl Menu {
    /// The columns, and where the values start.
    const WIDTH: usize = 50;
    const VALUES: usize = 20;
    /// The lines besides the rows.
    const OTHERS: usize = 8;
    const HELP: [&str; 2] = [
        "Arrows  Choose and change    Enter   Do it",
        "Tab     All the keys         Escape  Close",
    ];
    const SHORT_HELP: [&str; 2] = ["Arrows, Enter  Change, do", "Tab  Keys   Escape  Close"];

    /// Returns which row is selected. The items aren't always the same.
    fn at(&self, rows: &[Row]) -> usize {
        rows.iter().position(|row| row.item == self.selected).unwrap_or(0)
    }

    /// Handles a key.
    pub(super) fn key(&mut self, event: EventKey, rows: &[Row]) -> Action {
        is! { event.state == KeyState::Release, return Action::None }
        let once = event.state == KeyState::Press;
        match event.semantic {
            Key::Escape | Key::Fn(1) if once => return Action::Close,
            Key::Tab if once => {
                self.keys = !self.keys;
                return Action::Show;
            }
            _ if self.keys => return Action::None,
            _ => {}
        }
        let at = self.at(rows);
        let item = rows[at].item;
        let selected = match event.semantic {
            Key::Up => at.checked_sub(1).unwrap_or(rows.len() - 1),
            Key::Down => (at + 1) % rows.len(),
            Key::Left | Key::Right if item.has_values() => {
                return Action::Change(item, event.semantic == Key::Right);
            }
            Key::Enter | Key::Pad(KeyPad::Enter) if once => return Action::Do(item),
            _ => return Action::None,
        };
        self.selected = rows[selected].item;
        Action::Show
    }

    /// Returns the lines to show, that fit in some columns and rows if there are enough.
    pub(super) fn page(&self, title: &str, rows: &[Row], room: [usize; 2]) -> Vec<String> {
        let width = room[0].min(Self::WIDTH);
        let at = self.at(rows);
        let shown = shown_part(at, rows.len(), room[1].saturating_sub(Self::OTHERS).max(3));
        // Always as wide, so that it doesn't move.
        let mut lines = vec![format!("{:<width$}", cut_end(title, width)), String::new()];
        for (i, Row { item, value, .. }) in
            rows.iter().enumerate().take(shown.end).skip(shown.start)
        {
            let mark = is![i == at, ">", " "];
            let start = format!("{mark} {:<1$}", item.label(), Self::VALUES - 2);
            let room = width.saturating_sub(Self::VALUES + item.key().len() + 1);
            let line = format!("{start}{:<room$} {}", cut_end(value, room), item.key());
            lines.push(cut_end(line.trim_end(), width));
        }
        lines.push(String::new());
        lines.extend(rows[at].notes.each_ref().map(|note| cut_end(note, width)));
        lines.push(String::new());
        let help = is![width < Self::WIDTH, Self::SHORT_HELP, Self::HELP];
        lines.extend(help.map(|line| cut_end(line, width)));
        lines
    }
}

#[cfg(test)]
mod _test {
    use super::*;

    #[test]
    fn choices() {
        let mut choices = Choices::new([("a", false), ("b", true), ("c", false), ("d", true)], "d");
        assert_eq!((choices.chosen(), choices.describe().as_str()), ("d", "b  [d]"));
        assert_eq!(choices.describe_missing(), "Not here: a, c");
        for (forward, chosen) in [(true, "b"), (true, "d"), (false, "b"), (false, "d")] {
            choices.change(forward);
            assert_eq!(choices.chosen(), chosen);
        }
        // one that isn't possible can be there from the beginning
        let mut choices = Choices::new([("a", true), ("b", false)], "b");
        assert_eq!(choices.describe(), "a  [b]");
        choices.change(true);
        assert_eq!(
            (choices.describe(), choices.describe_missing()),
            ("[a]".into(), "Not here: b".into())
        );
        choices.change(false);
        assert_eq!(choices.chosen(), "a");
        assert_eq!(Choices::all(["a", "b"], "a").describe_missing(), "");
    }
    #[test]
    fn menu() {
        let rows =
            [Item::Scale, Item::Volume, Item::Quit].map(|item| Row::new(item, "x", ["n", ""]));
        let mut menu = Menu::default();
        let mut key = |key| menu.key(EventKey::press(key), &rows);
        // the first one, when the one that was selected isn't there
        assert_eq!(key(Key::Right), Action::Change(Item::Scale, true));
        assert_eq!((key(Key::Up), key(Key::Enter)), (Action::Show, Action::Do(Item::Quit)));
        assert_eq!(key(Key::Left), Action::None);
        assert_eq!((key(Key::Down), key(Key::Down)), (Action::Show, Action::Show));
        assert_eq!(key(Key::Left), Action::Change(Item::Volume, false));
        // the keys don't change anything
        assert_eq!(
            (key(Key::Tab), key(Key::Down), key(Key::Enter)),
            (Action::Show, Action::None, Action::None)
        );
        assert_eq!((key(Key::Tab), key(Key::Escape)), (Action::Show, Action::Close));
    }
    #[test]
    fn page_fits() {
        let rows = [
            Item::Style,
            Item::Scale,
            Item::Border,
            Item::Status,
            Item::Volume,
            Item::Sound,
            Item::Tape,
            Item::TapeSpeed,
            Item::TapeStart,
            Item::Save,
            Item::Reset,
            Item::Quit,
        ]
        .map(|item| Row::new(item, &"ñ".repeat(60), [&"é".repeat(70), ""]));
        let mut menu = Menu::default();
        for room in [[80, 40], [60, 23], [40, 16], [20, 11]] {
            for row in &rows {
                menu.selected = row.item;
                let page = menu.page(&"a".repeat(90), &rows, room);
                assert_eq!(page.len(), (rows.len() + Menu::OTHERS).min(room[1]));
                assert!(page.iter().all(|line| line.chars().count() <= room[0].min(Menu::WIDTH)));
                let marked: Vec<_> = page.iter().filter(|line| line.starts_with('>')).collect();
                assert!(marked.len() == 1 && marked[0].contains(&row.item.label()[..4]));
            }
        }
        menu.page("", &rows, [0, 0]);
    }
}
