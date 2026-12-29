//
//! The menu of the emulator: its settings, and what it can do.
//!
//! The rows are data, made by [`Info`][super::info::Info] each time that they are needed.
//! The session does what is chosen, the same as with the keys that do it directly.
//

use super::{host::prelude::*, session::Spectrum48Change, tapes::cut_end};
use devela::{EventKey, Key, KeyPad, KeyState, RouteList, UiChoice, UiId, UiKey, UiScope, is};

/// Everything that can be changed or done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Style,
    Scale,
    Border,
    Status,
    Volume,
    Sound,
    Joystick,
    Tape,
    TapeSpeed,
    TapeStart,
    /// The state of the machine, to come back to it.
    Snapshot,
    Restore,
    /// The picture.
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
    /// The menu identifies its rows by their items, as they aren't always the same.
    const fn ui_key(self) -> UiKey {
        UiKey::new(self as u64 + 1)
    }
    const fn id(self) -> UiId {
        UiScope::ROOT.resolve(self.ui_key())
    }
    /// Returns the control for its options, with the one that is chosen.
    pub(super) const fn choice<'a>(self, options: &'a [&'a str], index: usize) -> UiChoice<'a> {
        UiChoice::new(self.ui_key(), self.label(), options, index)
    }
    const fn label(self) -> &'static str {
        match self {
            Self::Style => "Style",
            Self::Scale => "Scale",
            Self::Border => "Border",
            Self::Status => "Status",
            Self::Volume => "Volume",
            Self::Sound => "Sound",
            Self::Joystick => "Joystick",
            Self::Tape => "Tape",
            Self::TapeSpeed => "Tape speed",
            Self::TapeStart => "Tape starts",
            Self::Snapshot => "Save the game",
            Self::Restore => "Restore the game",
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
            Self::Sound | Self::Joystick | Self::Snapshot | Self::Restore | Self::Reset => "",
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
                | Self::Joystick
                | Self::TapeSpeed
                | Self::TapeStart
        )
    }
}

/// Returns the choice with the next option, or with the previous one.
pub(super) const fn turn(choice: UiChoice<'_>, forward: bool) -> UiChoice<'_> {
    is![forward, choice.next(), choice.prev()]
}
/// Returns the position of the `value` given in the command line to an option.
pub(super) fn position(choice: &UiChoice<'_>, name: &str, value: &str) -> Result<usize, String> {
    let error = || format!("expected {name} with one of: {}", choice.options().join(", "));
    choice.position(value).ok_or_else(error)
}
/// Writes the options that are possible, with the chosen one between brackets.
fn describe(choice: &UiChoice<'_>) -> String {
    let options = choice.options().iter().enumerate();
    let options = options.filter_map(|(i, name)| match i == choice.index() {
        true => Some(format!("[{name}]")),
        false => choice.is_enabled(i).then(|| name.to_string()),
    });
    options.collect::<Vec<_>>().join("  ")
}
/// Writes the options that aren't possible, or nothing.
pub(super) fn describe_disabled(choice: &UiChoice<'_>) -> String {
    let options = choice.options().iter().enumerate();
    let missing: Vec<_> =
        options.filter(|(i, _)| !choice.is_enabled(*i)).map(|(_, name)| *name).collect();
    is![missing.is_empty(), String::new(), format!("Not here: {}", missing.join(", "))]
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
    pub(super) fn choice(item: Item, choice: UiChoice<'_>, note: &str) -> Self {
        Self::new(item, choice.value(), [&describe(&choice), note])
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
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Menu {
    list: RouteList,
    /// Whether it shows the keys instead.
    pub(super) keys: bool,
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

    /// Returns which row is selected: the first one, if the one that was isn't there.
    fn at(&self, rows: &[Row]) -> usize {
        self.list.position(&ids(rows)).unwrap_or(0)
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
        let step = match event.semantic {
            Key::Up => -1,
            Key::Down => 1,
            Key::Left | Key::Right if item.has_values() => {
                return Action::Change(item, event.semantic == Key::Right);
            }
            Key::Enter | Key::Pad(KeyPad::Enter) if once => return Action::Do(item),
            _ => return Action::None,
        };
        // What fits is only known when it's drawn.
        let (ids, all) = (ids(rows), rows.len());
        self.list.set_focus(&ids, at, all);
        self.list.cycle_focus(&ids, step, all);
        Action::Show
    }

    /// Returns the lines to show, that fit in some columns and rows if there are enough.
    pub(super) fn page(&self, title: &str, rows: &[Row], room: [usize; 2]) -> Vec<String> {
        let width = room[0].min(Self::WIDTH);
        let at = self.at(rows);
        let fit = room[1].saturating_sub(Self::OTHERS).max(3);
        let shown = RouteList::visible_around(at, rows.len(), fit);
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

fn ids(rows: &[Row]) -> Vec<UiId> {
    rows.iter().map(|row| row.item.id()).collect()
}

#[cfg(test)]
mod _test {
    use super::*;

    #[test]
    fn described_choices() {
        let choice = Item::Style.choice(&["a", "b", "c"], 1).with_enabled(0, false);
        assert_eq!(
            (describe(&choice), describe_disabled(&choice)),
            ("[b]  c".into(), "Not here: a".into())
        );
        // the chosen one is there even if it isn't possible
        let choice = choice.with_enabled(1, false);
        assert_eq!(
            (describe(&choice), describe_disabled(&choice)),
            ("[b]  c".into(), "Not here: a, b".into())
        );
        assert_eq!(turn(choice, false).value(), "c");
        assert_eq!(describe_disabled(&Item::Style.choice(&["a"], 0)), "");
        assert_eq!(position(&choice, "--style", "c"), Ok(2));
        let error = "expected --style with one of: a, b, c";
        assert_eq!(position(&choice, "--style", "d").unwrap_err(), error);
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
            Item::Joystick,
            Item::Tape,
            Item::TapeSpeed,
            Item::TapeStart,
            Item::Snapshot,
            Item::Restore,
            Item::Save,
            Item::Reset,
            Item::Quit,
        ]
        .map(|item| Row::new(item, &"ñ".repeat(60), [&"é".repeat(70), ""]));
        let mut menu = Menu::default();
        for room in [[80, 40], [60, 23], [40, 16], [20, 11]] {
            for (i, row) in rows.iter().enumerate() {
                menu.list.set_focus(&ids(&rows), i, rows.len());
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
