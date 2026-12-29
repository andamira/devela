//
//! What happens between opening the emulator and closing it, the same in every frontend.
//!
//! They only have to give it the keys, and show what it has.
//

use super::{
    args::Spectrum48Option as Opt,
    export::{Screen, save_picture},
    host::{self, file_name, prelude::*},
    info::{Info, describe_new_tape},
    layout::{Border, Framing},
    sound::{self, Player},
    tapes::{Choice, Media, Menu},
    volume::Volume,
};
use core::mem;
use devela::{Duration, EventKey, Key, KeyState, is};
use devela_micros::{
    ComputerSpectrum48 as S, Spectrum48BorderFrame, Spectrum48Host, Spectrum48Picture,
    SpectrumAttribute, SpectrumColor, SpectrumSound, SpectrumTape,
};

/// How long a message is shown.
const MESSAGE: Duration = Duration::from_secs(3);

use Spectrum48Change as Change;

/// The options of every session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Options {
    framing: Framing,
    no_status: bool,
}
impl Options {
    pub(super) const ALL: &[Opt] = &[
        Opt::value("--border", "SIZE", "auto, full, thin or none. By default auto, what is left"),
        Opt::value(
            "--scale",
            "KIND",
            "integer, by default, for equal pixels\nfill, to use all the space",
        ),
        Opt::flag("--no-status", "Hide the status"),
    ];

    /// Sets one of them, or returns `false` if it's another one.
    pub(super) fn option(&mut self, name: &str, value: &str) -> Result<bool, String> {
        match name {
            "--border" | "--scale" => self.framing.option(name, value)?,
            "--no-status" => self.no_status = true,
            _ => return Ok(false),
        }
        Ok(true)
    }
}

#[doc = crate::_tags!(event)]
/// What a frontend has to do after something happens. Each one includes the ones before.
#[doc = crate::_doc_meta!{ location("computer/sinclair/spectrum/emu", enum Spectrum48Change) }]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Spectrum48Change {
    /// Nothing.
    None,
    /// Draw again.
    Picture,
    /// Decide again the place of everything.
    Layout,
    /// Finish.
    Quit,
}

/// What is shown over the picture, with the machine stopped until it's closed.
enum Overlay {
    None,
    Help,
    Tape(Box<Menu>),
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

#[doc = crate::_tags!(runtime state)]
/// What happens in the emulator until it's closed, the same in every frontend.
#[doc = crate::_doc_meta!{ location("computer/sinclair/spectrum/emu", struct Spectrum48Session) }]
///
/// It has the machine, or a still picture, and everything around it: the keys of the
/// emulator, the status, the help, the menu of the tapes and the sound.
///
/// A [frontend][crate::Spectrum48Frontend] repeats this:
/// 1. [`advance`][Self::advance] it.
/// 2. Show it, if anything has changed.
/// 3. Give it the events, until it has to [advance again][Self::wait].
pub struct Spectrum48Session<'a> {
    guest: Guest<'a>,
    media: Option<Media<'a>>,
    /// What is running.
    name: String,
    /// The last tape.
    tape: Option<String>,
    framing: Framing,
    /// Whether the status is always shown.
    status: bool,
    overlay: Overlay,
    /// Whether it's stopped with the picture at sight.
    paused: bool,
    volume: Volume,
    /// Where it's heard, if there's any way.
    player: Option<Player>,
    /// What is told, and until when.
    message: Option<(String, Duration)>,
    releases: bool,
    /// When it advanced.
    last: Duration,
    /// The second where the tape was.
    second: u64,
}

impl<'a> Spectrum48Session<'a> {
    /// What is asked before closing a machine that is running.
    pub const QUESTION: &'static str = "Quit? y/n";

    /// Runs a machine.
    pub(super) fn live(
        host: Spectrum48Host<'a>,
        media: Media<'a>,
        player: Option<Player>,
        options: Options,
    ) -> Self {
        let name = media.tape.map_or(media.name, file_name).into();
        let mut session = Self::new(Guest::Live(Box::new(host)), name, options);
        session.tape = media.tape.map(String::from);
        session.volume = media.volume;
        session.media = Some(media);
        session.player = player;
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
        Self::new(Guest::Still(Box::new(still)), name.into(), options)
    }
    fn new(guest: Guest<'a>, name: String, options: Options) -> Self {
        Self {
            guest,
            media: None,
            name,
            tape: None,
            framing: options.framing,
            status: !options.no_status,
            overlay: Overlay::None,
            paused: false,
            volume: Volume::default(),
            player: None,
            message: None,
            releases: true,
            last: host::now(),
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

    /// Returns the picture of the machine, with its border.
    #[must_use]
    pub fn picture(&self) -> &Spectrum48Picture {
        match &self.guest {
            Guest::Live(host) => host.picture(),
            Guest::Still(still) => &still.picture,
        }
    }
    /// Returns the name of what is running.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
    #[allow(dead_code, reason = "without a frontend")]
    pub(super) const fn framing(&self) -> Framing {
        self.framing
    }
    /// Whether [`QUESTION`][Self::QUESTION] waits for an answer.
    #[must_use]
    pub fn is_asking(&self) -> bool {
        matches!(self.overlay, Overlay::Quit)
    }
    /// Whether the machine is stopped, with something over the picture that has the keys.
    #[must_use]
    pub fn is_stopped(&self) -> bool {
        !matches!(self.overlay, Overlay::None)
    }
    /// Returns what is told for a while instead of the status.
    #[must_use]
    pub fn message(&self) -> Option<&str> {
        self.message.as_ref().map(|(message, _)| message.as_str())
    }
    /// Returns the status, empty if it's hidden.
    ///
    /// The frontend describes how the `picture` is shown.
    #[must_use]
    pub fn status(&self, picture: &str) -> String {
        let shown = self.is_status_shown();
        is![shown, self.info(picture, None).status(), String::new()]
    }
    /// Returns the lines to show instead of the picture, if any: the help or a menu.
    ///
    /// They should fit in a `room` with some columns and rows.
    #[must_use]
    pub fn page(
        &self,
        picture: &str,
        style: Option<&str>,
        room: [usize; 2],
    ) -> Option<Vec<String>> {
        match &self.overlay {
            Overlay::Help => Some(self.info(picture, style).help()),
            Overlay::Tape(menu) => Some(menu.page(room)),
            Overlay::None | Overlay::Quit => None,
        }
    }
    fn is_status_shown(&self) -> bool {
        self.status || self.paused || self.message.is_some()
    }
    fn info<'b>(&'b self, picture: &'b str, style: Option<&'b str>) -> Info<'b, 'a> {
        let Self { ref name, framing, releases, .. } = *self;
        Info {
            name,
            picture,
            framing,
            style,
            host: self.host(),
            paused: self.paused,
            volume: self.player.as_ref().map(|_| self.volume),
            lost: self.player.as_ref().and_then(Player::error),
            releases,
        }
    }

    /* what happens */

    /// Sets whether it's known when the keys are released. By default it is.
    pub fn set_releases(&mut self, releases: bool) {
        self.releases = releases;
    }
    /// Shows a message for a while.
    pub fn tell(&mut self, message: impl Into<String>) -> Change {
        let shown = self.is_status_shown();
        self.message = Some((message.into(), host::now() + MESSAGE));
        is![shown, Change::Picture, Change::Layout]
    }

    /// Keeps the sound working, and returns what there is to tell about it.
    fn update_sound(&mut self, now: Duration) -> Option<String> {
        let player = self.player.as_mut()?;
        let message = player.update(now);
        let output = player.output();
        let open = output.is_some();
        // Also while the machine is stopped, to hear how it ends.
        is! { let Some(output) = output, { output.feed(); } }
        if let Some(host) = self.host_mut()
            && host.sound.is_some() != open
        {
            host.sound = is![open, SpectrumSound::new(sound::RATE), None];
        }
        message
    }

    /// Runs until now, at the pace of the machine.
    ///
    /// # Errors
    /// Returns an error if the machine finds an unsupported instruction.
    pub fn advance(&mut self) -> Result<Change, String> {
        let now = host::now();
        let elapsed = now - mem::replace(&mut self.last, now);
        let mut change = Change::None;
        if self.message.as_ref().is_some_and(|(_, end)| now >= *end) {
            self.message = None;
            change = is![self.is_status_shown(), Change::Picture, Change::Layout];
        }
        if let Some(message) = self.update_sound(now) {
            change = change.max(self.tell(message));
        }
        // The time that it's stopped doesn't count.
        is! { self.is_stopped() || self.paused, return Ok(change) }
        let changed = match &mut self.guest {
            Guest::Live(host) => {
                host.advance(elapsed).map_err(|e| e.to_string())?;
                let output = self.player.as_mut().and_then(Player::output);
                if let (Some(sound), Some(output)) = (&mut host.sound, output)
                    && !sound.is_empty()
                {
                    let mut samples = [0; SpectrumSound::CAPACITY];
                    let count = sound.read(&mut samples);
                    sound.stretch(output.add(&samples[..count], self.volume));
                    output.feed();
                }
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
    #[must_use]
    pub fn wait(&self) -> Option<Duration> {
        let guest = match &self.guest {
            _ if self.is_stopped() || self.paused => None,
            Guest::Live(host) => host.wait(),
            Guest::Still(still) => still.wait(),
        };
        let now = host::now();
        let message = self.message.as_ref().map(|(_, end)| end.saturating_sub(now));
        let sound = self.player.as_ref().and_then(|player| player.wait(now));
        guest.into_iter().chain(message).chain(sound).min()
    }

    /// Handles that the frontend has lost the focus.
    pub fn focus_lost(&mut self) {
        // It won't know when they are released.
        is! { let Some(host) = self.host_mut(), host.keyboard.release_all() }
    }
    /// Handles a key.
    pub fn key(&mut self, key: EventKey) -> Change {
        let pressed = key.state == KeyState::Press;
        match &mut self.overlay {
            Overlay::None => {}
            Overlay::Tape(menu) => {
                let choice = menu.key(key);
                return self.choose(choice);
            }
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
                Key::Fn(11) => {
                    let message = match self.save_picture() {
                        Ok(path) => format!("Saved {path}"),
                        Err(error) => format!("Not saved: {error}"),
                    };
                    return self.tell(message);
                }
                Key::Fn(10) if self.host().is_some() => return self.stop(Overlay::Quit),
                Key::Fn(10) => return Change::Quit,
                Key::Escape | Key::Char('q') if self.host().is_none() => return Change::Quit,
                _ => {}
            }
        }
        // The ones of the keypad are digits of the Spectrum, also without Num Lock.
        let keypad = matches!(key.physical, Key::Pad(_));
        if !keypad && pressed && key.semantic == Key::Home && self.host().is_some() {
            return self.pause(!self.paused);
        }
        if !keypad && key.state != KeyState::Release && self.player.is_some() {
            match key.semantic {
                Key::PageUp | Key::PageDown => self.volume.change(key.semantic == Key::PageUp),
                Key::End if pressed => self.volume.mute(),
                _ => return self.machine_key(key, function),
            }
            return self.tell(format!("Volume: {}", self.volume.describe()));
        }
        self.machine_key(key, function)
    }
    /// Handles a key that isn't for the session.
    fn machine_key(&mut self, key: EventKey, function: Key) -> Change {
        let pressed = key.state == KeyState::Press;
        let insert = key.semantic == Key::Insert && !matches!(key.physical, Key::Pad(_));
        if pressed && (insert || function == Key::Fn(12)) && self.media.is_some() {
            let inserted = self.host().is_some_and(|host| host.machine.bus.tape.is_some());
            let menu = Menu::new(self.tape.as_deref(), inserted);
            return self.stop(Overlay::Tape(Box::new(menu)));
        }
        let (releases, paused) = (self.releases, self.paused);
        let Some(host) = self.host_mut() else { return Change::None };
        if pressed && let Some(message) = host.tape_key(function) {
            return self.tell(message);
        }
        is! { paused, return Change::None }
        is![releases, host.keyboard.update(key), host.keyboard.tap(key)];
        Change::None
    }
    /// Does what was chosen in the menu of the tapes.
    fn choose(&mut self, choice: Choice) -> Change {
        let message = match choice {
            Choice::None => return Change::None,
            Choice::Show => return Change::Picture,
            Choice::Close => None,
            Choice::Insert { path, load } => match self.insert(path, load) {
                Ok(message) => Some(message),
                Err(error) => {
                    is! { let Overlay::Tape(menu) = &mut self.overlay, menu.tell(error) }
                    return Change::Picture;
                }
            },
            Choice::Remove => {
                is! { let Some(host) = self.host_mut(), host.machine.bus.tape = None }
                self.name = self.media.as_ref().map_or_default(|media| media.name.into());
                Some("The tape is out".into())
            }
        };
        self.overlay = Overlay::None;
        is! { let Some(message) = message, { self.tell(message); } }
        Change::Layout
    }
    /// Inserts a tape, returning what to tell about it.
    fn insert(&mut self, path: String, load: bool) -> Result<String, String> {
        let shelf = self.media.as_ref().ok_or("There isn't a machine")?.shelf;
        let data = host::read(&path)?;
        let mut tape = SpectrumTape::new(shelf.put(data)).map_err(|e| e.to_string())?;
        let name = file_name(&path);
        let message = describe_new_tape(name, &tape);

        let host = self.host_mut().ok_or("There isn't a machine")?;
        let last = host.machine.bus.tape.as_ref();
        tape.set_auto_play(last.is_none_or(SpectrumTape::is_auto_play));
        host.machine.bus.tape = Some(tape);
        is! { load, host.load_tape().map_err(|e| e.to_string())? }
        self.name = name.into();
        self.tape = Some(path);
        self.paused &= !load;
        Ok(message)
    }
    /// Stops the machine with the picture at sight, or lets it go on.
    fn pause(&mut self, paused: bool) -> Change {
        self.focus_lost();
        self.message = None;
        self.paused = paused;
        // To show the status, or to hide it.
        Change::Layout
    }
    /// Saves the picture with the border of a television, or without it if it isn't shown.
    fn save_picture(&self) -> Result<String, String> {
        let border = is![self.framing.border == Border::None, [0; 2], Border::FULL];
        save_picture(&self.name, self.picture(), border)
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
    use super::{super::tapes::Shelf, Spectrum48Session as Session};
    use devela_micros::{Spectrum48Machine, SpectrumKey, SpectrumKeys};
    use std::{env, fs, process, thread};

    fn press(session: &mut Session<'_>, key: Key) -> Change {
        session.key(EventKey::press(key))
    }

    #[test]
    fn overlays_stop_the_machine() {
        let (rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
        let host = Spectrum48Host::new(Spectrum48Machine::boot(&rom, &mut ram));
        let (shelf, options) = (Shelf::default(), Options::default());
        let media = Media {
            name: "BASIC",
            tape: None,
            shelf: &shelf,
            volume: Volume::default(),
        };
        let mut session = Session::live(host, media, None, options);
        let keys = |s: &Session<'_>| s.host().unwrap().keyboard.keys();
        assert!(session.wait().is_some());
        for overlay in [Key::Fn(1), Key::Fn(10)] {
            press(&mut session, Key::Char('a'));
            assert_eq!(keys(&session), SpectrumKeys::NONE.with(SpectrumKey::A));
            assert_eq!(press(&mut session, overlay), Change::Layout);
            assert_eq!((session.wait(), keys(&session)), (None, SpectrumKeys::NONE));
            let frames = session.host().unwrap().frames();
            thread::sleep(Spectrum48Host::FRAME * 2);
            assert_eq!(session.advance(), Ok(Change::None));
            assert_eq!(session.host().unwrap().frames(), frames);
            assert_eq!(session.is_asking(), session.page("", None, [80, 25]).is_none());
            assert_eq!(press(&mut session, Key::Fn(10)) == Change::None, session.is_asking());
            is! { session.is_asking(), { press(&mut session, Key::Char('n')); } }
            assert!(!session.is_asking() && session.page("", None, [80, 25]).is_none());
        }
        press(&mut session, Key::Fn(10));
        assert_eq!(press(&mut session, Key::Char('y')), Change::Quit);
    }
    #[test]
    fn paused_machine() {
        let (rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
        let host = Spectrum48Host::new(Spectrum48Machine::boot(&rom, &mut ram));
        let shelf = Shelf::default();
        let media = Media {
            name: "BASIC",
            tape: None,
            shelf: &shelf,
            volume: Volume::default(),
        };
        let mut options = Options::default();
        options.option("--no-status", "").unwrap();
        let mut session = Session::live(host, media, None, options);
        assert_eq!(session.status("1x"), "");
        assert_eq!(press(&mut session, Key::Home), Change::Layout);
        // it's told, although the status is hidden
        assert_eq!(session.status("1x"), "BASIC · paused, Home continues · F1 help · 1x");
        assert_eq!((session.wait(), session.is_stopped()), (None, false));
        press(&mut session, Key::Char('a'));
        thread::sleep(Spectrum48Host::FRAME * 2);
        assert_eq!(session.advance(), Ok(Change::None));
        let host = session.host().unwrap();
        assert_eq!((host.frames(), host.keyboard.keys()), (0, SpectrumKeys::NONE));
        // it's still paused after the help
        press(&mut session, Key::Fn(1));
        press(&mut session, Key::Escape);
        assert_eq!(session.wait(), None);
        // and it doesn't catch up
        assert_eq!(press(&mut session, Key::Home), Change::Layout);
        assert_eq!((session.status("1x").as_str(), session.wait().is_some()), ("", true));
        session.advance().unwrap();
        assert!(session.host().unwrap().frames() <= 1);
    }
    #[test]
    fn messages_and_status() {
        let (rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
        let mut machine = Spectrum48Machine::boot(&rom, &mut ram);
        machine.bus.tape = Some(SpectrumTape::new(&[2, 0, 0, 0]).unwrap());
        let shelf = Shelf::default();
        let media = Media {
            name: "BASIC",
            tape: Some("b/a.tap"),
            shelf: &shelf,
            volume: Volume::default(),
        };
        let mut session =
            Session::live(Spectrum48Host::new(machine), media, None, Options::default());
        assert!(session.status("1x").starts_with("a.tap"));
        assert_eq!(press(&mut session, Key::Fn(8)), Change::Picture);
        assert_eq!(session.message(), Some("Tape turbo on"));
        assert_eq!(press(&mut session, Key::Fn(2)), Change::Layout);
        assert_eq!((session.message(), session.status("1x").as_str()), (None, ""));
        // the status is there while there's a message
        assert_eq!(press(&mut session, Key::Fn(3)), Change::Layout);
        assert_eq!(session.message(), Some("Scale fill"));
        assert!(!session.status("1x").is_empty());
        session.message.as_mut().unwrap().1 = host::now();
        assert_eq!(session.advance(), Ok(Change::Layout));
        assert_eq!((session.message(), session.status("1x").as_str()), (None, ""));
    }
    #[test]
    fn changed_tapes() {
        let dir = env::temp_dir().join(format!("devela-session-{}", process::id()));
        fs::create_dir_all(&dir).unwrap();
        for (name, data) in [("one.tap", &[2, 0, 0, 0][..]), ("two.tap", &[1, 0, 0])] {
            fs::write(dir.join(name), data).unwrap();
        }
        let path = dir.join("one.tap");
        let shelf = Shelf::default();
        let (rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
        let host = Spectrum48Host::new(Spectrum48Machine::boot(&rom, &mut ram));
        let media = Media {
            name: "BASIC",
            tape: path.to_str(),
            shelf: &shelf,
            volume: Volume::default(),
        };
        let mut session = Session::live(host, media, None, Options::default());
        let tape = |s: &Session<'_>| {
            s.host().unwrap().machine.bus.tape.as_ref().map(|t| (t.image().len(), t.is_auto_play()))
        };
        let mut press = |key| {
            let change = press(&mut session, key);
            (change, session.name().to_owned(), tape(&session), session.is_stopped())
        };
        // it starts in the last one
        assert_eq!(press(Key::Insert), (Change::Layout, "one.tap".into(), None, true));
        let inserted = (Change::Layout, "one.tap".into(), Some((4, true)), false);
        assert_eq!(press(Key::Enter), inserted);
        press(Key::Fn(7));
        // a bad one doesn't change anything
        press(Key::Fn(12));
        let same = (Change::Picture, "one.tap".into(), Some((4, false)), true);
        assert_eq!(press(Key::Down), same);
        assert_eq!(press(Key::Enter), same);
        press(Key::Up);
        let same = (Change::Layout, "one.tap".into(), Some((4, false)), false);
        assert_eq!(press(Key::Fn(5)), same);
        press(Key::Insert);
        press(Key::Home);
        assert_eq!(press(Key::Enter), (Change::Layout, "BASIC".into(), None, false));
        press(Key::Insert);
        assert!(!press(Key::Escape).3);
        fs::remove_dir_all(dir).unwrap();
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
