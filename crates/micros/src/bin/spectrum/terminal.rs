//
//! The emulator inside a terminal.
//

mod style;
mod view;

use self::{
    style::Style,
    view::{Shape, View},
};
use super::{
    args::Opt,
    cli::Frontend,
    export::Screen,
    session::{Change, Options, Session, deadline},
    tapes::Media,
};
use devela::{AppControlSet, Error, EventKey, EventKind, EventWindow, Key, KeyState, RunWait};
use devela::{Duration, SystemInstant, TermCap, TermCaps, TermLinux, TermMode, is};
use devela_micros::{Spectrum48Host, SpectrumColor};

/// The frames it can be late. A picture can take long to reach the terminal.
const LATE_FRAMES: u32 = 12;

const STYLES: &str = "How to draw it. By default, the best one that is safe:
  kitty, sixel                      images
  octant, sextant, quadrant, half   characters";

/// The terminal frontend, with its options.
#[derive(Default)]
pub(super) struct Terminal {
    style: Option<Style>,
    options: Options,
}

impl Frontend for Terminal {
    const PLACE: &str = "in the terminal";
    const OPTIONS: &[Opt] = &[
        Opt::value("--style", "NAME", STYLES),
        Options::BORDER,
        Options::SCALE,
        Options::NO_STATUS,
    ];

    fn option(&mut self, name: &str, value: &str) -> Result<(), String> {
        is! { name != "--style", return self.options.option(name, value) }
        self.style = Some(Style::from_name(value).ok_or_else(|| {
            let names = Style::ALL.map(Style::name).join(", ");
            format!("expected --style with one of: {names}")
        })?);
        Ok(())
    }
    fn live<'a>(&mut self, host: Spectrum48Host<'a>, media: Media<'a>) -> Result<(), String> {
        let host = host.with_late_frames(LATE_FRAMES);
        self.run(Session::live(host, media, self.options)).map_err(|e| e.to_string())
    }
    fn view(&mut self, screen: &Screen, border: SpectrumColor, name: &str) -> Result<(), String> {
        let session = Session::still(screen, border, name, self.options);
        self.run(session).map_err(|e| e.to_string())
    }
}

impl Terminal {
    fn run(&mut self, mut session: Session<'_>) -> Result<(), Box<dyn Error>> {
        let mut term = TermLinux::open()?;
        let mut size = term.size().ok_or("this isn't a terminal")?;
        term.listen_resize();
        // Leaves the terminal as it was also when it's asked to finish.
        term.listen_app_controls(AppControlSet::Terminate | AppControlSet::Hangup);
        let screen = term.session(TermMode::raw().fullscreen())?;
        let caps: TermCaps = term.probe_term_capabilities()?;
        let releases = caps.has(TermCap::KittyKeyboard);
        let keyboard = is![releases, TermMode::new().kitty_keyboard_all(), TermMode::new()];
        let keyboard = term.session(keyboard)?;
        session.set_releases(releases);

        let mut style = self.style.unwrap_or_else(|| Style::best(caps));
        let shape = |style, session: &Session<'_>| Shape { style, framing: session.framing() };
        let mut view = View::new(size, shape(style, &session))?;
        let mut next_draw = SystemInstant::now();
        let mut pending = Change::Layout;
        let result = loop {
            pending = pending.max(session.advance()?);
            is! { pending == Change::Quit, break Ok(()) }
            if pending == Change::Layout {
                view.change(size, shape(style, &session), &session)?;
                pending = Change::Picture;
            }
            let now = SystemInstant::now();
            if pending == Change::Picture && now >= next_draw {
                if let Err(e) = term.print(view.draw(&session)?) {
                    break Err(e.into());
                }
                // Leaves at least as much time for the rest, however slow the terminal is,
                // and doesn't draw more often than the machine does.
                let end = SystemInstant::now();
                next_draw = end + (end - now).max(Spectrum48Host::FRAME / 2);
                pending = Change::None;
            }
            // There can be many events together, like while the size changes.
            let mut wait = session.wait();
            loop {
                if pending != Change::None {
                    let left = next_draw.saturating_duration_since(SystemInstant::now());
                    is! { left == Duration::ZERO, break }
                    wait = Some(wait.map_or(left, |wait| wait.min(left)));
                }
                let deadline = deadline(wait);
                let Some(event) = RunWait::wait_event_until(&mut term, deadline)? else {
                    break;
                };
                let change = match event {
                    EventKind::Control(_) => Change::Quit,
                    EventKind::Window(EventWindow::Resized(_)) => {
                        size = term.refresh_size()?.unwrap_or(size);
                        Change::Layout
                    }
                    EventKind::Window(EventWindow::FocusLost) => {
                        session.focus_lost();
                        Change::None
                    }
                    EventKind::Key(key) => match key.semantic {
                        Key::Fn(9) if !session.is_stopped() => {
                            is! { key.state != KeyState::Press, continue }
                            style = style.next(caps);
                            session.tell(format!("Style {}", style.name()));
                            Change::Layout
                        }
                        // Some terminals keep F10 for their menu.
                        Key::Char('\\') if key.mods.has_control() => {
                            is! { key.state != KeyState::Press, continue }
                            session.key(EventKey::press(Key::Fn(10)))
                        }
                        _ => session.key(key),
                    },
                    _ => Change::None,
                };
                pending = pending.max(change);
                is! { pending == Change::Quit, break }
                // The machine doesn't wait longer because of the events.
                wait = session.wait();
            }
        };
        let _ = term.print(&view.forget_images()?);
        drop((keyboard, screen));
        result
    }
}
