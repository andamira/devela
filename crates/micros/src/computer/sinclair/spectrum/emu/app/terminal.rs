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
    args::Spectrum48Option as Opt,
    cli::Spectrum48Frontend,
    host::{self, prelude::*},
    session::{Spectrum48Change as Change, Spectrum48Session as Session},
};
use devela::{Duration, TermBackend, TermCap, TermCaps, TermMode, is};
use devela::{Error, EventKey, EventKind, EventWindow, Key, KeyState, RunWait};
use devela_micros::Spectrum48Host;

/// The most bytes written to the terminal at once.
const PIECE: usize = 4096;

const STYLES: &str = "How to draw it. By default, the best one that is safe:
  kitty, sixel                      images (in tmux, sixel first)
  octant, sextant, quadrant, half   characters";

#[doc = crate::_tags!(term runtime)]
/// Presents the emulator in any terminal.
#[doc = crate::_doc_meta!{ location("computer/sinclair/spectrum/emu", struct Spectrum48Term) }]
///
/// The backend also has to implement [`RunWait`], over
#[cfg_attr(feature = "std", doc = "[`SystemInstant`][devela::SystemInstant].")]
#[cfg_attr(not(feature = "std"), doc = "nanoseconds, in a `u64`.")]
#[derive(Debug)]
pub struct Spectrum48Term<B: TermBackend> {
    open: fn() -> Result<B, B::Error>,
    style: Option<Style>,
}
impl<B: TermBackend> Spectrum48Term<B> {
    /// Creates the frontend, with how to open the terminal when it's needed.
    ///
    /// It can be just [`TermBackend::open`], or also ask for signals.
    #[must_use]
    pub const fn new(open: fn() -> Result<B, B::Error>) -> Self {
        Self { open, style: None }
    }
}

impl<B> Spectrum48Frontend for Spectrum48Term<B>
where
    B: TermBackend<Error: Error + 'static>
        + RunWait<host::Point, Event = EventKind, Error: Error + 'static>,
{
    const PLACE: &str = "in the terminal";
    const OPTIONS: &[Opt] = &[Opt::value("--style", "NAME", STYLES)];
    // A picture can take long to reach the terminal.
    const LATE_FRAMES: u32 = 12;

    fn option(&mut self, name: &str, value: &str) -> Result<(), String> {
        is! { name != "--style", return Err(format!("unknown option {name}")) }
        self.style = Some(Style::from_name(value).ok_or_else(|| {
            let names = Style::ALL.map(Style::name).join(", ");
            format!("expected --style with one of: {names}")
        })?);
        Ok(())
    }
    fn run(&mut self, session: Session<'_>) -> Result<(), String> {
        self.show(session).map_err(|e| e.to_string())
    }
}

impl<B> Spectrum48Term<B>
where
    B: TermBackend<Error: Error + 'static>
        + RunWait<host::Point, Event = EventKind, Error: Error + 'static>,
{
    fn show(&self, mut session: Session<'_>) -> Result<(), Box<dyn Error>> {
        let mut term = (self.open)()?;
        let mut size = term.size().ok_or("this isn't a terminal")?;
        term.listen_resize();
        let caps: TermCaps = term.probe_term_capabilities()?;
        let releases = caps.has(TermCap::KittyKeyboard);
        // Not every backend can have more than one session.
        let mode = TermMode::raw().fullscreen();
        let screen = term.session(is![releases, mode.kitty_keyboard_all(), mode])?;
        session.set_releases(releases);

        let in_tmux = host::variable("TMUX").is_some();
        let mut style = self.style.unwrap_or_else(|| Style::best(caps, in_tmux));
        let shape = |style, session: &Session<'_>| Shape { style, framing: session.framing() };
        let mut view = View::new(size, shape(style, &session))?;
        let mut next_draw = host::now();
        let mut pending = Change::Layout;
        let result = 'show: loop {
            pending = pending.max(session.advance()?);
            is! { pending == Change::Quit, break Ok(()) }
            if pending == Change::Layout {
                view.change(size, shape(style, &session), &session)?;
                pending = Change::Picture;
            }
            let now = host::now();
            if pending == Change::Picture && now >= next_draw {
                let drawn = view.draw(&session)?;
                pending = Change::None;
                // A slow terminal can take long to accept it all. In pieces,
                // the machine and its sound go on in between.
                for piece in drawn.chunks(PIECE) {
                    if let Err(e) = term.print(piece) {
                        break 'show Err(e.into());
                    }
                    pending = pending.max(session.advance()?);
                }
                // Leaves at least as much time for the rest, however slow the terminal is,
                // and doesn't draw more often than the machine does.
                let end = host::now();
                next_draw = end + (end - now).max(Spectrum48Host::FRAME / 2);
                is! { pending == Change::Quit, break Ok(()) }
            }
            // There can be many events together, like while the size changes.
            let mut wait = session.wait();
            loop {
                if pending != Change::None {
                    let left = next_draw.saturating_sub(host::now());
                    is! { left == Duration::ZERO, break }
                    wait = Some(wait.map_or(left, |wait| wait.min(left)));
                }
                let deadline = host::deadline(wait);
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
        drop(screen);
        result
    }
}
