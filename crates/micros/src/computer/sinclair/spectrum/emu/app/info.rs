//
//! What is told to the user, the same in every frontend: the status and the help.
//

use super::{
    host::prelude::*,
    layout::{Framing, Layout},
    volume::Volume,
};
use devela::{Duration, is};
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
    /// How it's drawn, if there's more than one way.
    pub(super) style: Option<&'a str>,
    /// The machine, if it's running.
    pub(super) host: Option<&'a Spectrum48Host<'h>>,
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
        parts.push("F1 help".into());
        if let Some(tape) = self.host.and_then(|host| host.machine.bus.tape.as_ref()) {
            let [at, end] = [tape.position(), tape.duration()].map(clock);
            let playing = is![tape.is_playing(), " playing", ""];
            let turbo = is![self.host.is_some_and(Spectrum48Host::is_tape_turbo), " turbo", ""];
            parts.push(format!("tape {at}/{end}{playing}{turbo}"));
        }
        parts.push(self.picture.into());
        parts.join(SEPARATOR)
    }

    /// Returns the lines of the help.
    pub(super) fn help(&self) -> Vec<String> {
        let mut lines = vec![self.name.to_owned(), String::new()];
        let mut key = |key: &str, text: &str| lines.push(format!("{key:<13}{text}"));
        key("F1", "This help");
        key("F2", "Show or hide the status");
        key("F3", &format!("Scale: {}", self.framing.scale.name()));
        key("F4", &format!("Border: {}", self.framing.border.name()));
        is! { let Some(style) = self.style, key("F9", &format!("Style: {style}")) }
        key("F10", "Quit");
        key("F11", "Save the picture in a file");
        let Some(host) = self.host else {
            key("Escape", "Quit");
            return lines;
        };
        key("Home", is![self.paused, "Continue", "Pause"]);
        key("", "");
        if let Some(tape) = &host.machine.bus.tape {
            let on = |on: bool| is![on, "on", "off"];
            key("Tape", &describe_tape(tape));
            key("F5", is![tape.is_playing(), "Pause", "Play"]);
            key("F6", "Rewind");
            key("F12, Insert", "Change it");
            key("F7", &format!("Play when it's read: {}", on(tape.is_auto_play())));
            key("F8", &format!("Full speed while it plays: {}", on(host.is_tape_turbo())));
        } else {
            key("Tape", "None");
            key("F12, Insert", "Insert one");
        }
        key("", "");
        match self.volume {
            Some(volume) => {
                key("Volume", &volume.describe());
                key("PgUp, PgDn", "Louder, softer");
                key("End", "Mute");
                if let Some((error, again)) = self.lost {
                    let again = is![again, ", trying again", ""];
                    key("Sound", &format!("None: {error}{again}"));
                }
            }
            None => key("Sound", "None"),
        }
        key("", "");
        key("Shift", "Caps Shift");
        key("Ctrl", "Symbol Shift");
        key(is![self.releases, "Shift+Space", "Ctrl+C"], "Break");
        key("Tab", "Extended mode");
        key("Escape", "Edit");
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
    let size = is![len < 1024, format!("{len} bytes"), format!("{:.1} KB", len as f64 / 1024.0)];
    let plural = is![blocks == 1, "", "s"];
    format!("{size}, {blocks} block{plural}")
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
                style: None,
                host: Some(host),
                paused: false,
                volume: Some(Volume::default()),
                lost: None,
                releases: true,
            }
        }
        assert_eq!(info(&host).status(), "a.tap · F1 help · tape 0:00/0:09 · 2x");
        let has = |lines: &[String], text: &str| lines.iter().any(|line| line.contains(text));
        assert!(has(&info(&host).help(), "8 bytes, 2 blocks, at 0:00 of 0:09"));
        host = host.with_tape_turbo(true);
        let tape = host.machine.bus.tape.as_mut().unwrap();
        tape.play();
        tape.advance(3_500_000 * 3);
        assert_eq!(info(&host).status(), "a.tap · F1 help · tape 0:03/0:09 playing turbo · 2x");
        let help = info(&host).help();
        assert!(has(&help, "Pause") && has(&help, "Full speed while it plays: on"));
        assert!(has(&help, "Shift+Space") && !has(&help, "F9"));
        let still = Info { host: None, style: Some("octant"), ..info(&host) };
        assert_eq!(still.status(), "a.tap · F1 help · 2x");
        assert!(has(&still.help(), "Style: octant") && !has(&still.help(), "Tape"));
    }
}
