//
//! What happens between opening the emulator and closing it, the same in every frontend.
//!
//! They only have to give it the keys, and show what it has.
//

use super::{args::Opt, export::Screen, info::Info, layout::Framing};
use devela::{Duration, EventKey, Key, KeyState, SystemInstant, TimeDeadline, is};
use devela_micros::{
    ComputerSpectrum48 as S, Spectrum48BorderFrame, Spectrum48Host, Spectrum48Picture,
    SpectrumAttribute, SpectrumColor,
};
use std::mem;

/// How long a message is shown.
const MESSAGE: Duration = Duration::from_secs(3);

/// The options of every session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Options {
    framing: Framing,
    no_status: bool,
}
impl Options {
    pub(super) const BORDER: Opt =
        Opt::value("--border", "SIZE", "auto, full, thin or none. By default auto, what is left");
    pub(super) const SCALE: Opt = Opt::value(
        "--scale",
        "KIND",
        "integer, by default, for equal pixels\nfill, to use all the space",
    );
    pub(super) const NO_STATUS: Opt = Opt::flag("--no-status", "Hide the status");

    /// Sets one of them, like [`Frontend::option`][super::cli::Frontend::option].
    pub(super) fn option(&mut self, name: &str, value: &str) -> Result<(), String> {
        is! { name != "--no-status", return self.framing.option(name, value) }
        self.no_status = true;
        Ok(())
    }
}

/// What the frontend has to do after something happens. Each one includes the ones before.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Change {
    None,
    /// Draw again.
    Picture,
    /// Decide again the place of everything.
    Layout,
    /// Finish.
    Quit,
}

/// Returns when a wait ends, or never without one.
pub(super) fn deadline(wait: Option<Duration>) -> TimeDeadline<SystemInstant> {
    wait.and_then(TimeDeadline::after::<SystemInstant>).unwrap_or(TimeDeadline::Never)
}

/// What is shown over the picture, with the machine stopped until it's closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Overlay {
    None,
    Help,
    Quit,
}

enum Guest<'a> {
    Live(Box<Spectrum48Host<'a>>),
    Still(Box<Still<'a>>),
}

/// A display that doesn't run.
struct Still<'a> {
    screen: &'a Screen,
    border: Spectrum48BorderFrame,
    picture: Spectrum48Picture,
    time: Duration,
    flashes: bool,
}
impl Still<'_> {
    /// Half of the FLASH cycle.
    const HALF: u64 = Spectrum48Host::FRAME.as_nanos() as u64 * 16;

    /// Draws it for the current time, returning whether it has changed.
    fn draw(&mut self) -> bool {
        let flash = self.time.as_nanos() / u128::from(Self::HALF) % 2 == 1;
        self.picture.draw(self.screen, &self.border, flash)
    }
    /// How long until the next change.
    fn wait(&self) -> Option<Duration> {
        let past = (self.time.as_nanos() % u128::from(Self::HALF)) as u64;
        self.flashes.then(|| Duration::from_nanos(Self::HALF - past))
    }
}

pub(super) struct Session<'a> {
    guest: Guest<'a>,
    name: &'a str,
    framing: Framing,
    /// Whether the status is always shown.
    status: bool,
    overlay: Overlay,
    message: Option<(String, SystemInstant)>,
    releases: bool,
    /// When it advanced.
    last: SystemInstant,
    /// The second where the tape was.
    second: u64,
}

impl<'a> Session<'a> {
    /// What is asked before closing a machine that is running.
    pub(super) const QUESTION: &'static str = "Quit? y/n";

    /// Runs a machine.
    pub(super) fn live(host: Spectrum48Host<'a>, name: &'a str, options: Options) -> Self {
        let mut session = Self::new(Guest::Live(Box::new(host)), name, options);
        is! { let Some(host) = session.host_mut(), host.keyboard.set_symbols(true) }
        session
    }
    /// Shows a display.
    pub(super) fn still(
        screen: &'a Screen,
        border: SpectrumColor,
        name: &'a str,
        options: Options,
    ) -> Self {
        let attrs = &screen[usize::from(S::SCREEN_BITMAP_LEN)..];
        let mut still = Still {
            screen,
            border: Spectrum48BorderFrame::new(border),
            picture: Spectrum48Picture::new(),
            time: Duration::ZERO,
            flashes: attrs.iter().any(|&attr| SpectrumAttribute::from_u8(attr).is_flash()),
        };
        still.draw();
        Self::new(Guest::Still(Box::new(still)), name, options)
    }
    fn new(guest: Guest<'a>, name: &'a str, options: Options) -> Self {
        Self {
            guest,
            name,
            framing: options.framing,
            status: !options.no_status,
            overlay: Overlay::None,
            message: None,
            releases: true,
            last: SystemInstant::now(),
            second: 0,
        }
    }

    fn host(&self) -> Option<&Spectrum48Host<'a>> {
        is![let Guest::Live(host) = &self.guest, Some(host), None]
    }
    fn host_mut(&mut self) -> Option<&mut Spectrum48Host<'a>> {
        is![let Guest::Live(host) = &mut self.guest, Some(host), None]
    }

    /* what to show */

    pub(super) fn picture(&self) -> &Spectrum48Picture {
        match &self.guest {
            Guest::Live(host) => host.picture(),
            Guest::Still(still) => &still.picture,
        }
    }
    pub(super) const fn framing(&self) -> Framing {
        self.framing
    }
    /// Whether [`QUESTION`][Self::QUESTION] waits for an answer.
    pub(super) fn is_asking(&self) -> bool {
        self.overlay == Overlay::Quit
    }
    /// Whether the machine is stopped, with something over the picture that has the keys.
    #[allow(dead_code, reason = "only for the frontends with keys of their own")]
    pub(super) fn is_stopped(&self) -> bool {
        self.overlay != Overlay::None
    }
    /// Returns what is told for a while instead of the status.
    pub(super) fn message(&self) -> Option<&str> {
        self.message.as_ref().map(|(message, _)| message.as_str())
    }
    /// Returns the status, empty if it's hidden.
    ///
    /// The frontend describes how the `picture` is shown.
    pub(super) fn status(&self, picture: &str) -> String {
        let shown = self.status || self.message.is_some();
        is![shown, self.info(picture, None).status(), String::new()]
    }
    /// Returns the lines of the help, instead of the picture, if they were asked for.
    pub(super) fn help(&self, picture: &str, style: Option<&str>) -> Option<Vec<String>> {
        (self.overlay == Overlay::Help).then(|| self.info(picture, style).help())
    }
    fn info<'b>(&'b self, picture: &'b str, style: Option<&'b str>) -> Info<'b, 'a> {
        let Self { name, framing, releases, .. } = *self;
        Info {
            name,
            picture,
            framing,
            style,
            host: self.host(),
            releases,
        }
    }

    /* what happens */

    /// Sets whether it's known when the keys are released.
    #[allow(dead_code, reason = "windows always know it")]
    pub(super) fn set_releases(&mut self, releases: bool) {
        self.releases = releases;
    }
    /// Shows a message for a while.
    pub(super) fn tell(&mut self, message: impl Into<String>) -> Change {
        let shown = self.status || self.message.is_some();
        self.message = Some((message.into(), SystemInstant::now() + MESSAGE));
        is![shown, Change::Picture, Change::Layout]
    }

    /// Runs until now.
    pub(super) fn advance(&mut self) -> Result<Change, String> {
        let now = SystemInstant::now();
        let elapsed = now - mem::replace(&mut self.last, now);
        let mut change = Change::None;
        if self.message.as_ref().is_some_and(|(_, end)| now >= *end) {
            self.message = None;
            change = is![self.status, Change::Picture, Change::Layout];
        }
        // The time that it's stopped doesn't count.
        is! { self.overlay != Overlay::None, return Ok(change) }
        let changed = match &mut self.guest {
            Guest::Live(host) => {
                host.advance(elapsed).map_err(|e| e.to_string())?;
                let tape = host.machine.bus.tape.as_ref().filter(|tape| tape.is_playing());
                let second = tape.map_or(self.second, |tape| tape.position().as_secs());
                let ticked = mem::replace(&mut self.second, second) != second;
                host.refresh() || ticked
            }
            Guest::Still(still) => {
                still.time += elapsed;
                still.draw()
            }
        };
        Ok(change.max(is![changed, Change::Picture, Change::None]))
    }
    /// Returns how long it can wait to advance, or `None` if only for something else to happen.
    pub(super) fn wait(&self) -> Option<Duration> {
        let guest = match &self.guest {
            _ if self.overlay != Overlay::None => None,
            Guest::Live(host) => host.wait(),
            Guest::Still(still) => still.wait(),
        };
        let left = |end: &SystemInstant| end.saturating_duration_since(SystemInstant::now());
        let message = self.message.as_ref().map(|(_, end)| left(end));
        guest.into_iter().chain(message).min()
    }

    /// Handles that the frontend has lost the focus.
    pub(super) fn focus_lost(&mut self) {
        // It won't know when they are released.
        is! { let Some(host) = self.host_mut(), host.keyboard.release_all() }
    }
    /// Handles a key.
    pub(super) fn key(&mut self, key: EventKey) -> Change {
        let pressed = key.state == KeyState::Press;
        match self.overlay {
            Overlay::None => {}
            Overlay::Help => {
                is! { !pressed, return Change::None }
                self.overlay = Overlay::None;
                return Change::Layout;
            }
            Overlay::Quit => {
                match key.semantic {
                    Key::Char('y' | 'Y') if pressed => return Change::Quit,
                    Key::Char('n' | 'N') | Key::Escape if pressed => self.overlay = Overlay::None,
                    _ => return Change::None,
                }
                return Change::Layout;
            }
        }
        let function = is![let Key::Fn(_) = key.physical, key.physical, key.semantic];
        if pressed {
            match function {
                Key::Fn(1) => return self.stop(Overlay::Help),
                Key::Fn(2) => {
                    self.status = !self.status;
                    self.message = None;
                    return Change::Layout;
                }
                Key::Fn(3 | 4) => {
                    self.framing.key(function);
                    let Framing { scale, border } = self.framing;
                    self.tell(match function {
                        Key::Fn(3) => format!("Scale {}", scale.name()),
                        _ => format!("Border {}", border.name()),
                    });
                    return Change::Layout;
                }
                Key::Fn(10) if self.host().is_some() => return self.stop(Overlay::Quit),
                Key::Fn(10) => return Change::Quit,
                Key::Escape | Key::Char('q') if self.host().is_none() => return Change::Quit,
                _ => {}
            }
        }
        let releases = self.releases;
        let Some(host) = self.host_mut() else { return Change::None };
        if pressed && let Some(message) = host.tape_key(function) {
            return self.tell(message);
        }
        is![releases, host.keyboard.update(key), host.keyboard.tap(key)];
        Change::None
    }
    fn stop(&mut self, overlay: Overlay) -> Change {
        self.focus_lost();
        self.message = None;
        self.overlay = overlay;
        Change::Layout
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use devela_micros::{Spectrum48Machine, SpectrumKey, SpectrumKeys, SpectrumTape};

    fn press(session: &mut Session<'_>, key: Key) -> Change {
        session.key(EventKey::press(key))
    }

    #[test]
    fn overlays_stop_the_machine() {
        let (rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
        let host = Spectrum48Host::new(Spectrum48Machine::boot(&rom, &mut ram));
        let mut session = Session::live(host, "BASIC", Options::default());
        let keys = |s: &Session<'_>| s.host().unwrap().keyboard.keys();
        assert!(session.wait().is_some());
        for overlay in [Key::Fn(1), Key::Fn(10)] {
            press(&mut session, Key::Char('a'));
            assert_eq!(keys(&session), SpectrumKeys::NONE.with(SpectrumKey::A));
            assert_eq!(press(&mut session, overlay), Change::Layout);
            assert_eq!((session.wait(), keys(&session)), (None, SpectrumKeys::NONE));
            let frames = session.host().unwrap().frames();
            session.last = SystemInstant::now() - Duration::from_secs(1);
            assert_eq!(session.advance(), Ok(Change::None));
            assert_eq!(session.host().unwrap().frames(), frames);
            assert_eq!(session.is_asking(), session.help("", None).is_none());
            assert_eq!(press(&mut session, Key::Fn(10)) == Change::None, session.is_asking());
            is! { session.is_asking(), { press(&mut session, Key::Char('n')); } }
            assert!(!session.is_asking() && session.help("", None).is_none());
        }
        press(&mut session, Key::Fn(10));
        assert_eq!(press(&mut session, Key::Char('y')), Change::Quit);
    }
    #[test]
    fn messages_and_status() {
        let (rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
        let mut machine = Spectrum48Machine::boot(&rom, &mut ram);
        machine.bus.tape = Some(SpectrumTape::new(&[2, 0, 0, 0]).unwrap());
        let mut session = Session::live(Spectrum48Host::new(machine), "a.tap", Options::default());
        assert!(session.status("1x").starts_with("a.tap"));
        assert_eq!(press(&mut session, Key::Fn(8)), Change::Picture);
        assert_eq!(session.message(), Some("Tape turbo on"));
        assert_eq!(press(&mut session, Key::Fn(2)), Change::Layout);
        assert_eq!((session.message(), session.status("1x").as_str()), (None, ""));
        // the status is there while there's a message
        assert_eq!(press(&mut session, Key::Fn(3)), Change::Layout);
        assert_eq!(session.message(), Some("Scale fill"));
        assert!(!session.status("1x").is_empty());
        session.message.as_mut().unwrap().1 = SystemInstant::now();
        assert_eq!(session.advance(), Ok(Change::Layout));
        assert_eq!((session.message(), session.status("1x").as_str()), (None, ""));
    }
    #[test]
    fn still_displays() {
        let mut screen = [0; S::SCREEN_LEN as usize];
        let options = Options::default();
        let border = SpectrumColor::Blue;
        assert_eq!(Session::still(&screen, border, "a", options).wait(), None);
        screen[6144] = 0x80 | 7; // FLASH
        let mut session = Session::still(&screen, border, "a", options);
        let Guest::Still(still) = &mut session.guest else { unreachable!() };
        let (half, tick) = (Duration::from_nanos(Still::HALF), Duration::from_nanos(1));
        assert_eq!(half, Duration::from_micros(319_488));
        for (time, changes, wait) in [
            (Duration::ZERO, false, half),
            (half - tick, false, tick),
            (half, true, half),
            (half * 10 + tick, true, half - tick),
        ] {
            still.time = time;
            assert_eq!((still.draw(), still.wait()), (changes, Some(wait)));
        }
        // it closes without asking
        for key in [Key::Escape, Key::Char('q'), Key::Fn(10)] {
            assert_eq!(press(&mut session, key), Change::Quit);
        }
        assert_eq!(press(&mut session, Key::Char('y')), Change::None);
    }
}
