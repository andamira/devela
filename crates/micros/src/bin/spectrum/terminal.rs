//
//! The emulator inside a terminal.
//

mod fit;
mod layout;
mod style;
mod view;

use self::{
    fit::Scale,
    layout::Border,
    style::Style,
    view::{SEPARATOR, Shape, View},
};
use super::{
    cli::{Frontend, QUIT_QUESTION, quit_answer},
    export::Screen,
};
use devela::{AppControlSet, Error, EventKey, EventKind, EventWindow, Key, KeyState, RunWait};
use devela::{Duration, SystemInstant, TermCap, TermCaps, TermLinux, TermMode, TimeDeadline, is};
use devela_micros::{Spectrum48BorderFrame, Spectrum48Host, Spectrum48Picture, SpectrumColor};

/// How long a message is shown.
const MESSAGE: Duration = Duration::from_secs(3);
/// The frames it can be late. A picture can take long to reach the terminal.
const LATE_FRAMES: u32 = 12;

/// The terminal frontend, with its options.
pub(super) struct Terminal {
    style: Option<Style>,
    border: Border,
    scale: Scale,
}
impl Default for Terminal {
    fn default() -> Self {
        Self {
            style: None,
            border: Border::Auto,
            scale: Scale::Integer,
        }
    }
}

impl Frontend for Terminal {
    const OPTIONS: &str = "\n\
        options: --style kitty|sixel|octant|sextant|quadrant|half, \
        --border auto|full|thin|none, --scale integer|fill";

    fn option(&mut self, flag: &str, value: Option<&str>) -> Result<usize, String> {
        match flag {
            "--style" => {
                let style = value.and_then(Style::from_name);
                self.style = Some(style.ok_or_else(|| {
                    let names = Style::ALL.map(Style::name).join(", ");
                    format!("expected --style with one of: {names}")
                })?);
                Ok(2)
            }
            "--border" => {
                let border = value.and_then(Border::from_name);
                self.border = border.ok_or_else(|| {
                    let names = Border::ALL.map(Border::name).join(", ");
                    format!("expected --border with one of: {names}")
                })?;
                Ok(2)
            }
            "--scale" => {
                let scale = value.and_then(Scale::from_name);
                self.scale = scale.ok_or_else(|| {
                    let names = Scale::ALL.map(Scale::name).join(", ");
                    format!("expected --scale with one of: {names}")
                })?;
                Ok(2)
            }
            _ => Ok(0),
        }
    }
    fn live(&mut self, host: Spectrum48Host<'_>, name: &str) -> Result<(), String> {
        let mut guest = Live {
            host: host.with_late_frames(LATE_FRAMES),
            releases: false,
        };
        guest.host.keyboard.set_symbols(true);
        self.run(&mut guest, name).map_err(|e| e.to_string())
    }
    fn view(&mut self, screen: &Screen, border: SpectrumColor, name: &str) -> Result<(), String> {
        let mut guest = Still {
            screen,
            border: Spectrum48BorderFrame::new(border),
            picture: Spectrum48Picture::new(),
            time: Duration::ZERO,
        };
        self.run(&mut guest, name).map_err(|e| e.to_string())
    }
}

/// What is shown in the terminal.
trait Guest {
    /// Advances in time, returning whether the picture has changed.
    fn advance(&mut self, elapsed: Duration) -> Result<bool, Box<dyn Error>>;
    fn picture(&self) -> &Spectrum48Picture;
    /// The keys that it handles.
    fn help(&self) -> &'static str {
        ""
    }
    /// How long until it has to advance.
    fn wait(&self) -> Duration;
    /// Whether something would be lost by closing it.
    fn is_running(&self) -> bool {
        false
    }
    /// Tells whether the terminal says when the keys are released.
    fn set_releases(&mut self, _releases: bool) {}
    /// Releases the keys, when the terminal loses the focus.
    fn release_all(&mut self) {}
    /// Handles a key, returning a message for the user or whether to finish.
    fn key(&mut self, key: EventKey) -> Response;
}
enum Response {
    None,
    Message(&'static str),
    Quit,
}

struct Live<'a> {
    host: Spectrum48Host<'a>,
    releases: bool,
}
impl Guest for Live<'_> {
    fn advance(&mut self, elapsed: Duration) -> Result<bool, Box<dyn Error>> {
        self.host.advance(elapsed).map_err(|e| e.to_string())?;
        Ok(self.host.refresh())
    }
    fn picture(&self) -> &Spectrum48Picture {
        self.host.picture()
    }
    fn help(&self) -> &'static str {
        is![self.host.machine.bus.tape.is_some(), "F5-F8 tape", ""]
    }
    fn wait(&self) -> Duration {
        self.host.wait().unwrap_or(MESSAGE)
    }
    fn is_running(&self) -> bool {
        true
    }
    fn set_releases(&mut self, releases: bool) {
        self.releases = releases;
    }
    fn release_all(&mut self) {
        self.host.keyboard.release_all();
    }
    fn key(&mut self, key: EventKey) -> Response {
        if key.state == KeyState::Press
            && let Some(message) = self.host.tape_key(key.semantic)
        {
            return Response::Message(message);
        }
        if self.releases {
            self.host.keyboard.update(key);
        } else {
            self.host.keyboard.tap(key);
        }
        Response::None
    }
}

struct Still<'a> {
    screen: &'a Screen,
    border: Spectrum48BorderFrame,
    picture: Spectrum48Picture,
    time: Duration,
}
impl Still<'_> {
    /// Half of the FLASH cycle.
    const HALF: Duration = Duration::from_nanos(Spectrum48Host::FRAME.as_nanos() as u64 * 16);
}
impl Guest for Still<'_> {
    fn advance(&mut self, elapsed: Duration) -> Result<bool, Box<dyn Error>> {
        self.time += elapsed;
        let halves = self.time.as_nanos() / Self::HALF.as_nanos();
        let flash = !halves.is_multiple_of(2);
        Ok(self.picture.draw(self.screen, &self.border, flash))
    }
    fn picture(&self) -> &Spectrum48Picture {
        &self.picture
    }
    fn wait(&self) -> Duration {
        let past = self.time.as_nanos() % Self::HALF.as_nanos();
        Self::HALF - Duration::from_nanos(past as u64)
    }
    fn key(&mut self, key: EventKey) -> Response {
        let quit =
            key.state == KeyState::Press && matches!(key.semantic, Key::Escape | Key::Char('q'));
        is![quit, Response::Quit, Response::None]
    }
}

impl Terminal {
    fn run(&mut self, guest: &mut impl Guest, name: &str) -> Result<(), Box<dyn Error>> {
        let mut term = TermLinux::open()?;
        let mut size = term.size().ok_or("this isn't a terminal")?;
        term.listen_resize();
        // Leaves the terminal as it was also when it's asked to finish.
        term.listen_app_controls(AppControlSet::Terminate | AppControlSet::Hangup);
        let session = term.session(TermMode::raw().fullscreen())?;
        let caps: TermCaps = term.probe_term_capabilities()?;
        let releases = caps.has(TermCap::KittyKeyboard);
        let keyboard = is![releases, TermMode::new().kitty_keyboard_all(), TermMode::new()];
        let keyboard = term.session(keyboard)?;
        guest.set_releases(releases);
        let style = self.style.unwrap_or_else(|| Style::best(caps));
        let mut shape = Shape { style, border: self.border, scale: self.scale };

        let mut view = View::new(size, shape)?;
        let help = guest.help();
        let status = |view: &View, shape: Shape| {
            let border = format!("F4 border {}", shape.border.name());
            let scale = format!("F3 scale {}", shape.scale.name());
            // What matters most goes first, as it can be cut.
            let mut parts = vec![name, "F10 quit", "F9 style", &border, &scale, help];
            let picture = view.describe();
            parts.insert(1, &picture);
            parts.retain(|part| !part.is_empty());
            parts.join(SEPARATOR)
        };
        view.set_status(&status(&view, shape));
        let mut message_end = None;
        let mut last = SystemInstant::now();
        let mut next_draw = last;
        let mut dirty = true;
        // It waits for an answer, with the machine stopped.
        let mut asking = false;
        let result = 'live: loop {
            let now = SystemInstant::now();
            is! { !asking, dirty |= guest.advance(now - last)? }
            last = now;
            if message_end.is_some_and(|end| now >= end) {
                message_end = None;
                view.set_message(None);
                dirty = true;
            }
            if dirty && now >= next_draw {
                let start = SystemInstant::now();
                if let Err(e) = term.print(view.draw(guest.picture())?) {
                    break Err(e.into());
                }
                // Leaves at least as much time for the rest, however slow the terminal is,
                // and doesn't draw more often than the machine does.
                let end = SystemInstant::now();
                next_draw = end + (end - start).max(Spectrum48Host::FRAME / 2);
                dirty = false;
            }
            let mut wait = is![asking, MESSAGE, guest.wait()];
            if dirty {
                wait = wait.min(next_draw.saturating_duration_since(SystemInstant::now()));
            }
            wait = wait.clamp(Duration::from_millis(1), MESSAGE);
            let deadline: TimeDeadline<SystemInstant> =
                TimeDeadline::after::<SystemInstant>(wait).ok_or("time overflow")?;
            while let Some(event) = RunWait::wait_event_until(&mut term, deadline)? {
                match event {
                    EventKind::Control(_) => break 'live Ok(()),
                    EventKind::Window(EventWindow::Resized(_)) => {
                        size = term.refresh_size()?.unwrap_or(size);
                        view.change(size, shape)?;
                        view.set_status(&status(&view, shape));
                        view.set_message(asking.then_some(QUIT_QUESTION));
                        message_end = None;
                        dirty = true;
                    }
                    EventKind::Window(EventWindow::FocusLost) => guest.release_all(),
                    EventKind::Key(key) if asking => match quit_answer(&key) {
                        Some(true) => break 'live Ok(()),
                        Some(false) => {
                            asking = false;
                            view.set_message(None);
                            // The time that has passed doesn't count.
                            (last, dirty) = (SystemInstant::now(), true);
                            continue 'live;
                        }
                        None => {}
                    },
                    EventKind::Key(key) => {
                        let pressed = key.state == KeyState::Press;
                        let control = key.mods.has_control();
                        match key.semantic {
                            // Some terminals keep F10 for their menu.
                            Key::Fn(10) | Key::Char('\\')
                                if pressed && (control || key.semantic == Key::Fn(10)) =>
                            {
                                is! { !guest.is_running(), break 'live Ok(()) }
                                guest.release_all();
                                view.set_message(Some(QUIT_QUESTION));
                                (asking, message_end, dirty) = (true, None, true);
                                continue 'live;
                            }
                            Key::Fn(3) if pressed => shape.scale = shape.scale.next(),
                            Key::Fn(4) if pressed => shape.border = shape.border.next(),
                            Key::Fn(9) if pressed => shape.style = shape.style.next(caps),
                            _ => {
                                match guest.key(key) {
                                    Response::None => {}
                                    Response::Quit => break 'live Ok(()),
                                    Response::Message(message) => {
                                        view.set_message(Some(message));
                                        message_end = Some(SystemInstant::now() + MESSAGE);
                                        dirty = true;
                                    }
                                }
                                continue;
                            }
                        }
                        view.change(size, shape)?;
                        view.set_status(&status(&view, shape));
                        message_end = None;
                        dirty = true;
                    }
                    _ => {}
                }
                // Nothing else would end the wait.
                is! { asking && dirty, continue 'live }
            }
        };
        let _ = term.print(&view.forget_images()?);
        drop((keyboard, session));
        result
    }
}
