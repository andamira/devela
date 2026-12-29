//
//! What is told to the user, the same in every frontend: the status, the menu and the keys.
//

use super::{
    fit::Scale,
    host::prelude::*,
    joystick,
    layout::{Border, Framing, Layout},
    menu::{Item, Row, describe_disabled},
    volume::Volume,
};
use devela::{Duration, PrefixBi, UiChoice, is};
use devela_micros::{Spectrum48Host, SpectrumTape};

/// What separates the parts of the status. It can be divided there.
pub(super) const SEPARATOR: &str = " · ";
/// The most rows for the status.
const STATUS_ROWS: usize = 3;

/// What is known about a session.
pub(super) struct Info<'a, 'h> {
    /// What is running or shown.
    pub(super) name: &'a str,
    /// How the picture is shown, from the frontend.
    pub(super) picture: &'a str,
    pub(super) framing: Framing,
    /// The ways of drawing it, if there's more than one.
    pub(super) styles: Option<UiChoice<'a>>,
    /// Whether the status is always shown.
    pub(super) status: bool,
    /// The machine, if it's running.
    pub(super) host: Option<&'a Spectrum48Host<'h>>,
    /// The name of the last snapshot, if there's any.
    pub(super) snapshot: Option<&'a str>,
    /// Whether it's stopped with the picture at sight.
    pub(super) paused: bool,
    /// The volume, if there's sound.
    pub(super) volume: Option<Volume>,
    /// Why it isn't heard, if it was lost, and whether it will be tried again.
    pub(super) lost: Option<(&'a str, bool)>,
    /// Whether it's known when the keys are released.
    pub(super) releases: bool,
}
impl Info<'_, '_> {
    /// Returns the status. What matters most goes first, as it can be cut.
    pub(super) fn status(&self) -> String {
        let mut parts = vec![self.name.to_owned()];
        is! { self.paused, parts.push("paused, Home continues".into()) }
        parts.push("F1 menu".into());
        if let Some(tape) = self.host.and_then(|host| host.machine.bus.tape.as_ref()) {
            let [at, end] = [tape.position(), tape.duration()].map(clock);
            let playing = is![tape.is_playing(), " playing", ""];
            let turbo = is![self.host.is_some_and(Spectrum48Host::is_tape_turbo), " turbo", ""];
            parts.push(format!("tape {at}/{end}{playing}{turbo}"));
        }
        parts.push(self.picture.into());
        parts.join(SEPARATOR)
    }

    /// Returns the rows of the menu, without the ones that don't make sense now.
    pub(super) fn rows(&self) -> Vec<Row> {
        let mut rows = vec![];
        if let Some(styles) = self.styles {
            rows.push(Row::choice(Item::Style, styles, &describe_disabled(&styles)));
        }
        let Framing { scale, border } = self.framing;
        let note = match scale {
            Scale::Integer => "Every pixel is equal",
            Scale::Fill => "It uses all the space",
        };
        rows.push(Row::choice(Item::Scale, self.framing.scales(), note));
        let note = match border {
            Border::Auto => "What is left around the screen, as big as possible",
            Border::Full => "The one of a television",
            Border::Thin => "The least that is well visible",
            Border::None => "",
        };
        rows.push(Row::choice(Item::Border, self.framing.borders(), note));
        let note = "It also appears when there's something to tell";
        let status = Item::Status.choice(&["shown", "hidden"], usize::from(!self.status));
        rows.push(Row::choice(Item::Status, status, note));
        if let Some(host) = self.host {
            self.machine_rows(host, &mut rows);
            let note = "In a new .z80 file of the current directory";
            rows.push(Row::new(Item::Snapshot, "", [note, "F12 can open it at any time"]));
        }
        if let Some(snapshot) = self.snapshot {
            let note = "What is running now is lost. The tape stays";
            rows.push(Row::new(Item::Restore, snapshot, ["The last one saved or opened", note]));
        }
        let note = "In the current directory, with a new name each time";
        rows.push(Row::new(Item::Save, "", [note, ""]));
        if self.host.is_some() {
            let note = "What is running is lost. The tape stays";
            rows.push(Row::new(Item::Reset, "", [note, ""]));
        }
        rows.push(Row::new(Item::Quit, "", [""; 2]));
        rows
    }
    /// Adds the ones that need a machine.
    fn machine_rows(&self, host: &Spectrum48Host<'_>, rows: &mut Vec<Row>) {
        if let Some(volume) = self.volume {
            let notes = [&volume.bar(), "Enter mutes it"];
            rows.push(Row::new(Item::Volume, &volume.describe(), notes));
        }
        let (value, notes) = match self.lost {
            _ if self.volume.is_none() => ("none", ["This version doesn't have it", ""]),
            None => ("on", [""; 2]),
            Some((error, true)) => ("trying again", [error, "Enter tries now"]),
            Some((error, false)) => ("none", [error, "Enter tries again"]),
        };
        rows.push(Row::new(Item::Sound, value, notes));
        let joystick = host.keyboard.joystick();
        let note = joystick::describe(joystick, host.keyboard.has_gamepad());
        rows.push(Row::choice(Item::Joystick, joystick::choice(joystick), note));
        let Some(tape) = &host.machine.bus.tape else {
            rows.push(Row::new(Item::Tape, "none", ["Enter inserts one", ""]));
            return;
        };
        let notes = [&describe_tape(tape), "Enter changes it, or takes it out"];
        rows.push(Row::new(Item::Tape, self.name, notes));
        let turbo = usize::from(host.is_tape_turbo());
        let speeds = Item::TapeSpeed.choice(&["normal", "full"], turbo);
        rows.push(Row::choice(Item::TapeSpeed, speeds, "Of the machine, while it plays"));
        let by_hand = usize::from(!tape.is_auto_play());
        let starts = Item::TapeStart.choice(&["by itself", "by hand"], by_hand);
        let note = is![tape.is_auto_play(), "When the machine reads it", "With F5"];
        rows.push(Row::choice(Item::TapeStart, starts, note));
    }
    /// Returns the lines of the keys.
    pub(super) fn keys(&self) -> Vec<String> {
        let mut lines = vec!["The keys".to_owned(), String::new()];
        let mut key = |key: &str, text: &str| lines.push(format!("{key:<13}{text}"));
        key("F1", "The menu");
        key("F2", "Show or hide the status");
        key("F3, F4", "Scale, border");
        is! { self.styles.is_some(), key("F9", "Style") }
        key("F10", "Quit");
        key("F11", "Save the picture");
        if let Some(host) = self.host {
            key("Home", "Pause, or go on");
            key("F5, F6", "Play or pause the tape, rewind it");
            key("F7, F8", "How the tape starts, its speed");
            key("F12, Insert", "Open a tape or a snapshot");
            if self.volume.is_some() {
                key("PgUp, PgDn", "Louder, softer");
                key("End", "Mute");
            }
            key("", "");
            key("Shift", "Caps Shift");
            key("Ctrl", "Symbol Shift");
            key(is![self.releases, "Shift+Space", "Ctrl+C"], "Break");
            match host.keyboard.joystick() {
                None => key("Tab", "Extended mode"),
                Some(_) => key("Arrows, Tab", "Move the joystick, and fire"),
            }
            key("Escape", "Edit");
            is! { host.keyboard.has_gamepad(), key("Gamepad", "Joystick. Start: pause, Back: menu") }
        } else {
            key("Escape", "Quit");
        }
        lines.push(String::new());
        lines.push("Here, Tab shows the menu and Escape closes it".into());
        lines
    }
}

/// Describes the size of a tape, its duration and where it is.
fn describe_tape(tape: &SpectrumTape<'_>) -> String {
    format!("{}, at {} of {}", tape_size(tape), clock(tape.position()), clock(tape.duration()))
}
/// Describes the size of a tape.
fn tape_size(tape: &SpectrumTape<'_>) -> String {
    let (len, blocks) = (tape.image().len(), tape.block_count());
    let size = PrefixBi::amount(len as u64, 1);
    let plural = is![blocks == 1, "", "s"];
    format!("{size}B, {blocks} block{plural}")
}
/// Describes a tape that has just been inserted.
pub(super) fn describe_new_tape(name: &str, tape: &SpectrumTape<'_>) -> String {
    format!("Inserted {name}: {}, {}", tape_size(tape), clock(tape.duration()))
}

/// Writes some time as minutes and seconds.
fn clock(time: Duration) -> String {
    let seconds = time.as_secs();
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// Decides the rows of a status and the layout of the picture above it.
///
/// It has as many rows as it needs, if they don't make the screen smaller.
/// `layout` returns how the picture is without some rows, or `None` if it's not possible.
pub(super) fn place_status(
    status: &str,
    width: usize,
    layout: impl Fn(usize) -> Option<Layout>,
) -> (usize, Layout) {
    if !status.is_empty()
        && let Some(one) = layout(1)
    {
        for rows in (2..=divide(status, width).len().min(STATUS_ROWS)).rev() {
            if let Some(layout) = layout(rows)
                && layout.screen == one.screen
            {
                return (rows, layout);
            }
        }
        return (1, one);
    }
    (0, layout(0).expect("without a status it's always possible"))
}

/// Divides a status in some rows, as equal to `width` as possible, by its separators.
///
/// The last one can be longer.
pub(super) fn divide_in(status: &str, width: usize, rows: usize) -> Vec<String> {
    let mut lines = divide(status, width);
    while lines.len() > rows.max(1) {
        let last = lines.pop().unwrap();
        let line = lines.last_mut().unwrap();
        *line = [line, last.as_str()].join(SEPARATOR);
    }
    lines.resize(rows, String::new());
    lines
}
fn divide(status: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    for part in status.split(SEPARATOR) {
        let len = |text: &str| text.chars().count();
        match lines.last_mut() {
            Some(line) if len(line) + len(SEPARATOR) + len(part) <= width => {
                line.push_str(SEPARATOR);
                line.push_str(part);
            }
            _ => lines.push(part.into()),
        }
    }
    lines
}

#[cfg(test)]
mod _test {
    use super::*;
    use devela_micros::Spectrum48Machine;

    #[test]
    fn divided_status() {
        assert_eq!(divide("ab · cd · ef", 20), ["ab · cd · ef"]);
        assert_eq!(divide("ab · cd · ef", 7), ["ab · cd", "ef"]);
        assert_eq!(divide("ab · cd · ef", 6), ["ab", "cd", "ef"]);
        assert_eq!(divide("long name · b", 4), ["long name", "b"]);
        assert_eq!(divide_in("ab · cd · ef", 6, 2), ["ab", "cd · ef"]);
        assert_eq!(divide_in("ab · cd · ef", 20, 2), ["ab · cd · ef", ""]);
        assert_eq!(divide_in("ab", 20, 0), [""; 0]);
    }
    #[test]
    fn told_about_a_tape() {
        let (rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
        let mut machine = Spectrum48Machine::boot(&rom, &mut ram);
        machine.bus.tape = Some(SpectrumTape::new(&[2, 0, 0, 0, 2, 0, 0xFF, 0xFF]).unwrap());
        let mut host = Spectrum48Host::new(machine);
        fn info<'a, 'h>(host: &'a Spectrum48Host<'h>) -> Info<'a, 'h> {
            Info {
                name: "a.tap",
                picture: "2x",
                framing: Framing::default(),
                styles: None,
                status: true,
                host: Some(host),
                snapshot: None,
                paused: false,
                volume: Some(Volume::default()),
                lost: None,
                releases: true,
            }
        }
        assert_eq!(info(&host).status(), "a.tap · F1 menu · tape 0:00/0:09 · 2x");
        let row = |info: &Info<'_, '_>, item| {
            let row = info.rows().into_iter().find(|row| row.item == item);
            row.map(|row| [&row.value, &row.notes[0], &row.notes[1]].map(String::from).join("|"))
        };
        let about = "a.tap|8 B, 2 blocks, at 0:00 of 0:09|Enter changes it, or takes it out";
        assert_eq!(row(&info(&host), Item::Tape).as_deref(), Some(about));
        host = host.with_tape_turbo(true);
        let tape = host.machine.bus.tape.as_mut().unwrap();
        tape.play();
        tape.advance(3_500_000 * 3);
        assert_eq!(info(&host).status(), "a.tap · F1 menu · tape 0:03/0:09 playing turbo · 2x");
        let speed = "full|normal  [full]|Of the machine, while it plays";
        assert_eq!(row(&info(&host), Item::TapeSpeed).as_deref(), Some(speed));

        // what can't be changed isn't there, or it's told why
        assert_eq!(row(&info(&host), Item::Style), None);
        let styles = Item::Style.choice(&["kitty", "octant"], 1).with_enabled(0, false);
        let lost = Info {
            styles: Some(styles),
            lost: Some(("why", true)),
            ..info(&host)
        };
        assert_eq!(row(&lost, Item::Style).as_deref(), Some("octant|[octant]|Not here: kitty"));
        assert_eq!(row(&lost, Item::Sound).as_deref(), Some("trying again|why|Enter tries now"));
        let mute = Info { volume: None, ..info(&host) };
        assert_eq!(row(&mute, Item::Sound).unwrap(), "none|This version doesn't have it|");
        assert_eq!(row(&mute, Item::Volume), None);

        let still = Info { host: None, styles: Some(styles), ..info(&host) };
        assert_eq!(still.status(), "a.tap · F1 menu · 2x");
        let items: Vec<_> = still.rows().iter().map(|row| row.item).collect();
        let expected = [Item::Style, Item::Scale, Item::Border, Item::Status, Item::Save];
        assert_eq!(items.split_last(), Some((&Item::Quit, &expected[..])));

        // they fit in the usual terminal, with the status
        let has = |lines: &[String], text: &str| lines.iter().any(|line| line.contains(text));
        assert!(has(&lost.keys(), "Shift+Space") && !has(&still.keys(), "tape"));
        for lines in [lost.keys(), still.keys()] {
            assert!(lines.len() < 24 && lines.iter().all(|line| line.len() <= 50));
        }
    }
}
