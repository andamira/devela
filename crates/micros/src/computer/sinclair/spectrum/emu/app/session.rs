//
//! What happens between opening the emulator and closing it, the same in every frontend.
//!
//! They only have to give it the keys, and show what it has.
//

use super::{
    args::Spectrum48Option as Opt,
    export::{Screen, save_picture, save_snapshot},
    host::{self, file_name, prelude::*},
    info::{Info, describe_new_tape},
    joystick,
    layout::{Border, Framing},
    menu::{self, Item, turn},
    sound::{self, Player},
    tapes::{self, Choice, Media, snapshot_format},
    volume::Volume,
};
use core::mem;
use devela::{Duration, EventGamepad, EventKey, GamepadButton, GamepadState};
use devela::{Key, KeyState, UiChoice, is};
use devela_micros::{
    ComputerSpectrum48 as S, Spectrum48BorderFrame, Spectrum48Host, Spectrum48Picture,
    SpectrumAttribute, SpectrumColor, SpectrumJoystick, SpectrumSound, SpectrumTape,
};

/// How long a message is shown.
const MESSAGE: Duration = Duration::from_secs(3);

use Spectrum48Change as Change;

/// The options of every session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Options {
    framing: Framing,
    no_status: bool,
    /// It's described with the ones of the machine.
    pub(super) joystick: Option<SpectrumJoystick>,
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
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", enum Spectrum48Change),
    test_size_of(Spectrum48Change = 1|8; niche Option),
}]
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
    Menu,
    Tape(Box<tapes::Menu>),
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
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", struct Spectrum48Session),
    #[cfg(target_pointer_width = "32")]
    test_size_of(Spectrum48Session<'_> = 288|2304; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(Spectrum48Session<'_> = 448|3584; niche Option),
}]
/// It has the machine, or a still picture, and everything around it: the keys of the
/// emulator, the status, the menus and the sound.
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
    /// The last snapshot.
    snapshot: Option<String>,
    framing: Framing,
    /// Whether the status is always shown.
    status: bool,
    /// The ways of drawing it, if the frontend has more than one.
    styles: Option<UiChoice<'static>>,
    overlay: Overlay,
    menu: menu::Menu,
    /// Whether it's stopped with the picture at sight.
    paused: bool,
    volume: Volume,
    /// Where it's heard, if there's any way.
    player: Option<Player>,
    /// What is told, and until when.
    message: Option<(String, Duration)>,
    releases: bool,
    /// Every gamepad, as if they were only one.
    pad: GamepadState,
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
        let name = media.snapshot.or(media.tape).map_or(media.name, file_name).into();
        let joystick = options.joystick;
        let mut session = Self::new(Guest::Live(Box::new(host)), name, options);
        session.tape = media.tape.map(String::from);
        session.snapshot = media.snapshot.map(String::from);
        session.volume = media.volume;
        session.media = Some(media);
        session.player = player;
        if let Some(host) = session.host_mut() {
            host.keyboard.set_symbols(true);
            host.keyboard.set_joystick(joystick);
        }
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
            snapshot: None,
            framing: options.framing,
            status: !options.no_status,
            styles: None,
            overlay: Overlay::None,
            menu: menu::Menu::default(),
            paused: false,
            volume: Volume::default(),
            player: None,
            message: None,
            releases: true,
            pad: GamepadState::new(),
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
        is![shown, self.info(picture).status(), String::new()]
    }
    /// Returns the lines of the menu to show instead of the picture, if there's any open.
    ///
    /// They should fit in a `room` with some columns and rows.
    #[must_use]
    pub fn page(&self, room: [usize; 2]) -> Option<Vec<String>> {
        match &self.overlay {
            Overlay::Menu if self.menu.keys => Some(self.info("").keys()),
            Overlay::Menu => Some(self.menu.page(&self.name, &self.info("").rows(), room)),
            Overlay::Tape(menu) => Some(menu.page(room)),
            Overlay::None | Overlay::Quit => None,
        }
    }
    fn is_status_shown(&self) -> bool {
        self.status || self.paused || self.message.is_some()
    }
    fn info<'b>(&'b self, picture: &'b str) -> Info<'b, 'a> {
        let Self { ref name, framing, status, releases, .. } = *self;
        Info {
            name,
            picture,
            framing,
            styles: self.styles,
            status,
            host: self.host(),
            snapshot: self.snapshot.as_deref().map(file_name),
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
    /// Sets the ways that the frontend has of drawing the picture, with the ones that aren't
    /// possible disabled. They can be changed with F9 or in the menu.
    pub(super) fn set_styles(&mut self, styles: UiChoice<'static>) {
        self.styles = Some(styles);
    }
    /// Returns the position of the style that is used, if there's more than one.
    pub(super) fn style(&self) -> Option<usize> {
        self.styles.map(|styles| styles.index())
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
            Overlay::Menu => return self.menu_key(key),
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
                Key::Fn(1) => {
                    self.menu.keys = false;
                    return self.stop(Overlay::Menu);
                }
                Key::Escape | Key::Char('q') if self.host().is_none() => return Change::Quit,
                _ => {}
            }
            if let Some(change) = Item::from_key(function).and_then(|item| self.shortcut(item)) {
                return change;
            }
        }
        // The ones of the keypad are digits of the Spectrum, also without Num Lock.
        let keypad = matches!(key.physical, Key::Pad(_));
        if !keypad && pressed && key.semantic == Key::Home && self.host().is_some() {
            return self.pause(!self.paused);
        }
        if !keypad && key.state != KeyState::Release && self.player.is_some() {
            if self.volume_key(key) {
                return self.tell(format!("Volume: {}", self.volume.describe()));
            }
        }
        self.machine_key(key, function)
    }
    /// Handles a change of a gamepad. If there are several they act like a single one.
    ///
    /// It moves the joystick, and also the menus. Start pauses the machine, and Back opens the menu.
    pub fn gamepad(&mut self, event: EventGamepad) -> Change {
        use {EventGamepad as Pad, GamepadButton as Button};
        is! { self.host().is_none(), return Change::None }
        self.pad.apply(event);
        let change = match (event, &self.overlay) {
            (Pad::Connected, _) => self.tell("Gamepad connected"),
            (Pad::Disconnected, _) => self.tell("Gamepad disconnected"),
            (Pad::Pressed(Button::Start), Overlay::None) => self.pause(!self.paused),
            (Pad::Pressed(Button::Back), Overlay::None) => self.key(EventKey::press(Key::Fn(1))),
            (Pad::Pressed(button), overlay) if self.is_stopped() => {
                let asking = matches!(overlay, Overlay::Quit);
                let key = match button {
                    Button::DPadUp => Key::Up,
                    Button::DPadDown => Key::Down,
                    Button::DPadLeft => Key::Left,
                    Button::DPadRight => Key::Right,
                    Button::South => is![asking, Key::Char('y'), Key::Enter],
                    Button::East | Button::Back | Button::Start => Key::Escape,
                    _ => return Change::None,
                };
                let change = self.key(EventKey::press(key));
                // The one that closes a menu shouldn't also fire.
                self.pad.clear();
                change
            }
            _ => Change::None,
        };
        let bits = is![self.is_stopped() || self.paused, 0, joystick::from_gamepad(&self.pad)];
        let bits = (event != Pad::Disconnected).then_some(bits);
        is! { let Some(host) = self.host_mut(), host.keyboard.set_gamepad(bits) }
        change
    }
    /// Changes the volume, if it's one of its keys.
    fn volume_key(&mut self, key: EventKey) -> bool {
        match key.semantic {
            Key::PageUp | Key::PageDown => self.volume.change(key.semantic == Key::PageUp),
            Key::End if key.state == KeyState::Press => self.volume.mute(),
            _ => return false,
        }
        true
    }
    /// Handles a key while the menu is open.
    fn menu_key(&mut self, key: EventKey) -> Change {
        use menu::Action;
        let pressed = key.state == KeyState::Press;
        // The keys that do the same without the menu also work there.
        let item = Item::from_key(is![let Key::Fn(_) = key.physical, key.physical, key.semantic]);
        let rows = self.info("").rows();
        let item = item.filter(|item| pressed && rows.iter().any(|row| row.item == *item));
        let action = match item {
            Some(item @ (Item::Save | Item::Tape | Item::Quit)) => Action::Do(item),
            Some(item) => Action::Change(item, true),
            None => self.menu.key(key, &rows),
        };
        match action {
            Action::None => {
                let changes = key.state != KeyState::Release && self.player.is_some();
                is![changes && self.volume_key(key), Change::Picture, Change::None]
            }
            Action::Show => Change::Picture,
            Action::Close => {
                self.overlay = Overlay::None;
                Change::Layout
            }
            // The menu already shows how they are.
            Action::Change(item, forward) => {
                self.change(item, forward);
                item.effect()
            }
            Action::Do(item) => self.act(item),
        }
    }
    /// Does what a function key does without the menu, if it's possible.
    fn shortcut(&mut self, item: Item) -> Option<Change> {
        match item {
            Item::Save | Item::Tape | Item::Quit => {
                is! { item == Item::Tape && self.media.is_none(), return None }
                Some(self.act(item))
            }
            Item::Status => {
                self.change(item, true);
                self.message = None;
                Some(Change::Layout)
            }
            _ => {
                let message = self.change(item, true)?;
                Some(self.tell(message).max(item.effect()))
            }
        }
    }
    /// Changes a value to the next one, or to the previous one, returning what to tell.
    ///
    /// Without doing anything, it returns `None` if there isn't such a value.
    fn change(&mut self, item: Item, forward: bool) -> Option<String> {
        Some(match item {
            Item::Style => {
                let styles = turn(self.styles?, forward);
                self.styles = Some(styles);
                format!("Style {}", styles.value())
            }
            Item::Scale => {
                self.framing.change_scale(forward);
                format!("Scale {}", self.framing.scale.name())
            }
            Item::Border => {
                self.framing.change_border(forward);
                format!("Border {}", self.framing.border.name())
            }
            Item::Status => {
                self.status = !self.status;
                is![self.status, "Status shown", "Status hidden"].into()
            }
            Item::Volume => {
                self.volume.change(forward);
                format!("Volume: {}", self.volume.describe())
            }
            Item::Joystick => {
                let keyboard = &mut self.host_mut()?.keyboard;
                let choice = turn(joystick::choice(keyboard.joystick()), forward);
                keyboard.set_joystick(joystick::chosen(&choice));
                format!("Joystick {}", choice.value())
            }
            Item::TapeSpeed => self.host_mut()?.tape_key(Key::Fn(8))?.into(),
            Item::TapeStart => self.host_mut()?.tape_key(Key::Fn(7))?.into(),
            _ => return None,
        })
    }
    /// Does an item of the menu. For a value it's the same as changing it.
    fn act(&mut self, item: Item) -> Change {
        match item {
            Item::Volume => self.volume.mute(),
            Item::Sound => {
                is! { let Some(player) = &mut self.player, player.retry() }
            }
            Item::Tape => {
                let inserted = self.host().is_some_and(|host| host.machine.bus.tape.is_some());
                let menu = tapes::Menu::new(self.tape.as_deref(), inserted);
                return self.stop(Overlay::Tape(Box::new(menu)));
            }
            Item::Save => {
                return self.tell(match self.save_picture() {
                    Ok(path) => format!("Saved {path}"),
                    Err(error) => format!("Not saved: {error}"),
                });
            }
            Item::Snapshot => {
                let Some(host) = self.host() else { return Change::None };
                return match save_snapshot(&self.name, &host.machine) {
                    Ok(path) => {
                        let message = format!("Saved {path}");
                        self.snapshot = Some(path);
                        self.tell(message)
                    }
                    Err(error) => self.tell(format!("Not saved: {error}")),
                };
            }
            Item::Restore => {
                let Some(path) = self.snapshot.clone() else { return Change::None };
                match self.open_snapshot(path) {
                    Ok(message) => {
                        self.overlay = Overlay::None;
                        self.tell(message);
                    }
                    Err(error) => {
                        self.tell(format!("Not restored: {error}"));
                    }
                }
                return Change::Layout;
            }
            Item::Reset => {
                is! { let Some(host) = self.host_mut(), host.reset() }
                (self.overlay, self.paused) = (Overlay::None, false);
                self.name = self.media_name();
                self.tell("The machine starts again");
                return Change::Layout;
            }
            Item::Quit => {
                is! { self.host().is_none(), return Change::Quit }
                return self.stop(Overlay::Quit);
            }
            _ => {
                self.change(item, true);
            }
        }
        item.effect()
    }
    /// Handles a key that isn't for the session.
    fn machine_key(&mut self, key: EventKey, function: Key) -> Change {
        let pressed = key.state == KeyState::Press;
        let insert = key.semantic == Key::Insert && !matches!(key.physical, Key::Pad(_));
        is! { pressed && insert && self.media.is_some(), return self.act(Item::Tape) }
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
            Choice::Insert { path, load } => match self.open(path, load) {
                Ok(message) => Some(message),
                Err(error) => {
                    is! { let Overlay::Tape(menu) = &mut self.overlay, menu.tell(error) }
                    return Change::Picture;
                }
            },
            Choice::Remove => {
                let named = self.name == self.media_name();
                is! { let Some(host) = self.host_mut(), host.machine.bus.tape = None }
                // It could be the one of a snapshot.
                is! { named, self.name = self.media_name() }
                Some("The tape is out".into())
            }
        };
        self.overlay = Overlay::None;
        is! { let Some(message) = message, { self.tell(message); } }
        Change::Layout
    }
    /// Returns the name of the tape that is inserted, or of what runs without one.
    fn media_name(&self) -> String {
        let inserted = self.host().is_some_and(|host| host.machine.bus.tape.is_some());
        let tape = self.tape.as_deref().filter(|_| inserted).map(file_name);
        tape.or(self.media.as_ref().map(|media| media.name)).unwrap_or_default().into()
    }
    /// Opens a snapshot, or inserts a tape, returning what to tell about it.
    fn open(&mut self, path: String, load: bool) -> Result<String, String> {
        is![snapshot_format(&path).is_some(), self.open_snapshot(path), self.insert(path, load)]
    }
    /// Leaves the machine as in a snapshot, returning what to tell about it.
    fn open_snapshot(&mut self, path: String) -> Result<String, String> {
        let format = snapshot_format(&path).ok_or("It isn't a snapshot")?;
        let data = host::read(&path)?;
        let host = self.host_mut().ok_or("There isn't a machine")?;
        host.load_snapshot(format, &data).map_err(|e| e.to_string())?;
        self.name = file_name(&path).into();
        let message = format!("Now in {}", self.name);
        (self.snapshot, self.paused) = (Some(path), false);
        Ok(message)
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
            snapshot: None,
            shelf: &shelf,
            volume: Volume::default(),
        };
        let mut session = Session::live(host, media, None, options);
        let keys = |s: &Session<'_>| s.host().unwrap().keyboard.keys();
        assert!(session.wait().is_some());
        for overlay in [Key::Fn(1), Key::Fn(12), Key::Fn(10)] {
            press(&mut session, Key::Char('a'));
            assert_eq!(keys(&session), SpectrumKeys::NONE.with(SpectrumKey::A));
            assert_eq!(press(&mut session, overlay), Change::Layout);
            assert_eq!((session.wait(), keys(&session)), (None, SpectrumKeys::NONE));
            let frames = session.host().unwrap().frames();
            thread::sleep(Spectrum48Host::FRAME * 2);
            assert_eq!(session.advance(), Ok(Change::None));
            assert_eq!(session.host().unwrap().frames(), frames);
            assert_eq!(session.is_asking(), session.page([80, 25]).is_none());
            assert_eq!(press(&mut session, Key::Char('x')) == Change::None, overlay != Key::Fn(12));
            assert_eq!(press(&mut session, Key::Escape), Change::Layout);
            assert!(!session.is_stopped() && session.page([80, 25]).is_none());
        }
        press(&mut session, Key::Fn(10));
        assert_eq!(press(&mut session, Key::Char('y')), Change::Quit);
    }
    #[test]
    fn changed_from_the_menu() {
        let (rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
        let mut machine = Spectrum48Machine::boot(&rom, &mut ram);
        machine.bus.tape = Some(SpectrumTape::new(&[2, 0, 0, 0]).unwrap());
        let shelf = Shelf::default();
        let media = Media {
            name: "BASIC",
            tape: Some("a.tap"),
            snapshot: None,
            shelf: &shelf,
            volume: Volume::default(),
        };
        // the sound doesn't work the first time
        let player = Player::new(|queue| {
            use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
            static WORKS: AtomicBool = AtomicBool::new(false);
            is! { !WORKS.swap(true, Relaxed), queue.fail("no server") }
            true
        });
        let options = Options::default();
        let mut session = Session::live(Spectrum48Host::new(machine), media, player, options);
        session.set_styles(Item::Style.choice(&["a", "b", "c"], 1).with_enabled(0, false));
        session.advance().unwrap();
        assert_eq!(session.message(), Some("No sound: no server"));

        /// Selects an item from the top, and returns its value and how it's explained.
        fn select(session: &mut Session<'_>, item: &str) -> String {
            for _ in 0..20 {
                let page = session.page([80, 40]).unwrap();
                let at = page.iter().position(|line| line.starts_with('>')).unwrap();
                let end = at + page[at..].iter().position(String::is_empty).unwrap();
                if page[at][2..].starts_with(item) {
                    let value = page[at].get(20..).unwrap_or_default().split("  ").next().unwrap();
                    return format!("{value}|{}|{}", page[end + 1], page[end + 2]);
                }
                press(session, Key::Down);
            }
            panic!("{item} isn't there");
        }
        assert_eq!(press(&mut session, Key::Fn(1)), Change::Layout);
        assert_eq!(select(&mut session, "Style"), "b|[b]  c|Not here: a");
        assert_eq!(press(&mut session, Key::Right), Change::Layout);
        assert_eq!((session.style(), session.message()), (Some(2), None));
        assert_eq!(
            select(&mut session, "Border"),
            "auto|[auto]  full  thin  none|What is left around the screen, as big as possible"
        );
        press(&mut session, Key::Left);
        assert_eq!((session.framing().border, session.is_stopped()), (Border::None, true));
        // the keys of always work too, and everything stays in sight
        press(&mut session, Key::Fn(8));
        assert!(session.host().unwrap().is_tape_turbo());
        assert_eq!(
            select(&mut session, "Tape speed"),
            "full|normal  [full]|Of the machine, while it plays"
        );
        press(&mut session, Key::PageUp);
        assert_eq!(
            select(&mut session, "Volume"),
            "-28 dB|[#################--------------]|Enter mutes it"
        );
        press(&mut session, Key::Enter);
        assert!(select(&mut session, "Volume").starts_with("muted|"));
        assert_eq!(select(&mut session, "Sound"), "none|no server|Enter tries again");
        press(&mut session, Key::Enter);
        assert_eq!(select(&mut session, "Sound"), "on||");
        // the arrows are the joystick, but not here
        let none = "none|[none]  kempston  sinclair  cursor|The arrows move the cursor";
        assert_eq!(select(&mut session, "Joystick"), none);
        press(&mut session, Key::Right);
        let kempston =
            "kempston|none  [kempston]  sinclair  cursor|The arrows move it, and Tab fires";
        assert_eq!(select(&mut session, "Joystick"), kempston);
        assert_eq!(session.host().unwrap().keyboard.kempston(), Some(0));
        press(&mut session, Key::Escape);
        press(&mut session, Key::Up);
        press(&mut session, Key::Tab);
        assert_eq!(session.host().unwrap().keyboard.kempston(), Some(0x18));
        press(&mut session, Key::Fn(1));
        assert_eq!(session.host().unwrap().keyboard.kempston(), Some(0));
        // the other page
        press(&mut session, Key::Tab);
        assert!(session.page([80, 40]).unwrap().iter().any(|line| line.contains("Caps Shift")));
        press(&mut session, Key::Tab);
        // it starts again, with its tape
        thread::sleep(Spectrum48Host::FRAME * 2);
        select(&mut session, "Reset");
        press(&mut session, Key::Enter);
        let host = session.host().unwrap();
        assert!(!session.is_stopped() && host.machine.bus.tape.is_some());
        assert_eq!(session.message(), Some("The machine starts again"));
        // the menu is where it was, and it takes to the others
        press(&mut session, Key::Fn(1));
        assert!(session.page([80, 40]).unwrap().iter().any(|line| line.starts_with("> Reset")));
        press(&mut session, Key::Fn(10));
        assert!(session.is_asking());
    }
    #[test]
    fn gamepads() {
        use {EventGamepad as Pad, GamepadButton as Button};
        let (rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
        let shelf = Shelf::default();
        let media = Media {
            name: "BASIC",
            tape: None,
            snapshot: None,
            shelf: &shelf,
            volume: Volume::default(),
        };
        let host = Spectrum48Host::new(Spectrum48Machine::boot(&rom, &mut ram));
        let mut session = Session::live(host, media, None, Options::default());
        let kempston = |s: &Session<'_>| s.host().unwrap().keyboard.kempston();
        assert_eq!(kempston(&session), None);
        session.gamepad(Pad::Connected);
        assert_eq!((session.message(), kempston(&session)), (Some("Gamepad connected"), Some(0)));
        for (event, bits) in [
            (Pad::Pressed(Button::DPadLeft), 0x02),
            (Pad::Pressed(Button::South), 0x12),
            (Pad::Axis(devela::GamepadAxis::LeftY, i16::MIN), 0x1A),
            (Pad::Axis(devela::GamepadAxis::LeftX, 9_000), 0x1A),
            (Pad::Released(Button::DPadLeft), 0x18),
            (Pad::Axis(devela::GamepadAxis::LeftY, 0), 0x10),
        ] {
            assert_eq!(session.gamepad(event), Change::None);
            assert_eq!(kempston(&session), Some(bits), "{event:?}");
        }
        // the menu is moved with it, and what closes it doesn't fire
        let mut button = |button| {
            let change = session.gamepad(Pad::Pressed(button));
            session.gamepad(Pad::Released(button));
            let page = session.page([80, 40]).unwrap_or_default();
            let row = page.into_iter().find(|line| line.starts_with('>')).unwrap_or_default();
            (change, row.get(2..7).unwrap_or_default().trim().to_owned(), kempston(&session))
        };
        let row = |change, row: &str| (change, row.to_owned(), Some(0));
        assert_eq!(button(Button::Back), row(Change::Layout, "Scale"));
        assert_eq!(button(Button::DPadUp), row(Change::Picture, "Quit"));
        assert_eq!(button(Button::South), row(Change::Layout, ""));
        assert_eq!(button(Button::East), row(Change::Layout, ""));
        assert_eq!(button(Button::Start), row(Change::Layout, ""));
        assert!(session.paused);
        session.gamepad(Pad::Pressed(Button::Start));
        assert!(!session.paused);
        session.gamepad(Pad::Disconnected);
        assert_eq!(kempston(&session), None);
        // and it can also close it
        session.key(EventKey::press(Key::Fn(10)));
        assert_eq!(session.gamepad(Pad::Pressed(Button::South)), Change::Quit);
    }
    #[test]
    fn snapshots() {
        let dir = env::temp_dir().join(format!("devela-snapshots-{}", process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();

        let (rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
        let mut machine = Spectrum48Machine::boot(&rom, &mut ram);
        machine.bus.tape = Some(SpectrumTape::new(&[2, 0, 0, 0]).unwrap());
        let shelf = Shelf::default();
        let media = Media {
            name: "BASIC",
            tape: Some("a.tap"),
            snapshot: None,
            shelf: &shelf,
            volume: Volume::default(),
        };
        let host = Spectrum48Host::new(machine);
        let mut session = Session::live(host, media, None, Options::default());
        let has = |session: &Session<'_>, item| {
            session.info("").rows().iter().find(|row| row.item == item).map(|row| row.value.clone())
        };
        assert_eq!(has(&session, Item::Restore), None);

        // it's saved with the machine stopped by the menu
        session.name = path("a.tap");
        press(&mut session, Key::Fn(1));
        session.host_mut().unwrap().machine.bus.ram[0x5000] = 7;
        session.act(Item::Snapshot);
        assert!(session.message().unwrap().ends_with("a-001.z80") && session.is_stopped());
        assert_eq!(has(&session, Item::Restore).as_deref(), Some("a-001.z80"));
        session.host_mut().unwrap().machine.bus.ram[0x5000] = 8;
        session.act(Item::Restore);
        assert_eq!(session.message(), Some("Now in a-001.z80"));
        assert_eq!((session.name(), session.is_stopped()), ("a-001.z80", false));
        assert_eq!(session.host().unwrap().machine.bus.ram[0x5000], 7);
        // the next one has the next number, although it comes from another one
        session.name = path("a-001.z80");
        session.act(Item::Snapshot);
        assert_eq!(session.snapshot, Some(path("a-002.z80")));

        // taking out the tape doesn't change what is running, and a reset does
        session.name = "a-001.z80".into();
        session.choose(Choice::Remove);
        assert_eq!(session.name(), "a-001.z80");
        session.act(Item::Reset);
        assert_eq!(session.name(), "BASIC");

        // it's opened with the menu of the tapes, that tells what is wrong
        fs::write(path("bad.z80"), "nothing").unwrap();
        press(&mut session, Key::Fn(12));
        session.choose(Choice::Insert { path: path("bad.z80"), load: false });
        assert!(session.is_stopped() && session.name() == "BASIC");
        let page = session.page([80, 40]).unwrap();
        assert!(page.iter().any(|line| line.contains("the snapshot is damaged")));
        session.choose(Choice::Insert { path: path("a-002.z80"), load: true });
        assert_eq!((session.name(), session.is_stopped()), ("a-002.z80", false));
        // when it isn't there anymore everything stays as it is
        fs::remove_dir_all(dir).unwrap();
        session.act(Item::Restore);
        assert!(session.message().unwrap().starts_with("Not restored: "));
        assert_eq!(session.host().unwrap().machine.bus.ram[0x5000], 7);
    }
    #[test]
    fn paused_machine() {
        let (rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
        let host = Spectrum48Host::new(Spectrum48Machine::boot(&rom, &mut ram));
        let shelf = Shelf::default();
        let media = Media {
            name: "BASIC",
            tape: None,
            snapshot: None,
            shelf: &shelf,
            volume: Volume::default(),
        };
        let mut options = Options::default();
        options.option("--no-status", "").unwrap();
        let mut session = Session::live(host, media, None, options);
        assert_eq!(session.status("1x"), "");
        assert_eq!(press(&mut session, Key::Home), Change::Layout);
        // it's told, although the status is hidden
        assert_eq!(session.status("1x"), "BASIC · paused, Home continues · F1 menu · 1x");
        assert_eq!((session.wait(), session.is_stopped()), (None, false));
        press(&mut session, Key::Char('a'));
        thread::sleep(Spectrum48Host::FRAME * 2);
        assert_eq!(session.advance(), Ok(Change::None));
        let host = session.host().unwrap();
        assert_eq!((host.frames(), host.keyboard.keys()), (0, SpectrumKeys::NONE));
        // it's still paused after the menu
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
            snapshot: None,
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
            snapshot: None,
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
