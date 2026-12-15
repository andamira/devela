//
//! Crossterm terminal host.
//

mod input;

use ::crossterm::{cursor, event, execute, style, terminal as tty};
use devela::{Cell, Duration, EventKind, Rc, RunWait, SystemInstant, TimeDeadline, is};
use devela::{Io, IoError, IoErrorKind, IoResult, IoWrite};
use devela::{
    TermBackend, TermCap, TermCaps, TermLineMode, TermMode, TermPollPolicy, TermSession, TermSize,
};

#[doc = crate::_tags!(term platform)]
/// Terminal host for a single synchronous reader on one thread.
#[doc = crate::_doc_meta!{
    location("sys/os/term", struct TermCrossterm),
}]
/// Translates [Crossterm events](https://docs.rs/crossterm/0.29/crossterm/event/enum.Event.html)
/// into [`EventKind`]. [`RunWait`] uses [`SystemInstant`] deadlines.
///
/// Use one session at a time. Mouse capture uses cell coordinates.
/// Crossterm decodes Escape before delivery, so all immediate policies coincide.
#[derive(Debug)]
pub struct TermCrossterm {
    size: Option<TermSize>,
    mode: Rc<Cell<TermMode>>,
}

#[doc = crate::_tags!(term guard)]
/// Restores the modes acquired by a Crossterm session, including partial setup.
#[doc = crate::_doc_meta!{
    location("sys/os/term", struct TermCrosstermRestore),
}]
///
/// Held by [`TermSession`]. Dropping it restores acquired state, including
/// [raw mode](https://docs.rs/crossterm/0.29/crossterm/terminal/fn.disable_raw_mode.html)
/// when enabled by this session.
#[derive(Debug)]
pub struct TermCrosstermRestore {
    active: Rc<Cell<TermMode>>,
    raw: bool,
    alt: bool,
    hidden: bool,
    focus: bool,
    mouse: bool,
    clear: bool,
    reset: bool,
}
impl Drop for TermCrosstermRestore {
    fn drop(&mut self) {
        let mut out = Io::stdout();
        self.active.set(TermMode::new());
        is! { self.mouse, execute!(out, event::DisableMouseCapture); }
        is! { self.focus, execute!(out, event::DisableFocusChange); }
        is! { self.reset, execute!(out, style::SetAttribute(style::Attribute::Reset)); }
        is! { self.clear, execute!(out, tty::Clear(tty::ClearType::All)); }
        is! { self.hidden, execute!(out, cursor::Show); }
        is! { self.alt, execute!(out, tty::LeaveAlternateScreen); }
        is! { self.raw, tty::disable_raw_mode(); }
    }
}

// helper
impl TermBackend for TermCrossterm {
    type Error = IoError;
    type Session = TermSession<TermCrosstermRestore>;

    fn open() -> IoResult<Self> {
        #[cfg(windows)]
        if !crossterm::ansi_support::supports_ansi() {
            return Err(IoError::new(IoErrorKind::Unsupported, "ANSI output required"));
        }
        Ok(Self {
            size: Some(Self::cell_size(tty::size()?)),
            mode: Rc::new(Cell::new(TermMode::new())),
        })
    }
    fn session(&mut self, mode: TermMode) -> IoResult<Self::Session> {
        if Rc::strong_count(&self.mode) > 1 {
            return Err(IoError::other("terminal session already active"));
        }
        if mode.has_mouse_sgr_pixels()
            || mode.has_bracketed_paste()
            || mode.has_sync_update()
            || mode.has_processed_output()
            || matches!(mode.line_mode(), TermLineMode::Event)
        {
            return Err(IoError::new(IoErrorKind::Unsupported, "unsupported terminal mode"));
        }
        let mut g = TermCrosstermRestore {
            active: self.mode.clone(),
            raw: false,
            alt: false,
            hidden: false,
            focus: false,
            mouse: false,
            clear: false,
            reset: false,
        };
        let mut out = Io::stdout();
        if matches!(mode.line_mode(), TermLineMode::Raw) && !tty::is_raw_mode_enabled()? {
            tty::enable_raw_mode()?;
            g.raw = true;
        }
        if mode.has_alt_screen() {
            execute!(out, tty::EnterAlternateScreen)?;
            g.alt = true;
        }
        if mode.has_hide_cursor() {
            execute!(out, cursor::Hide)?;
            g.hidden = true;
        }
        if mode.has_focus_events() {
            execute!(out, event::EnableFocusChange)?;
            g.focus = true;
        }
        if mode.has_mouse() || mode.has_mouse_drag() || mode.has_mouse_motion() {
            execute!(out, event::EnableMouseCapture)?;
            g.mouse = true;
        }
        if mode.has_clear_on_enter() {
            execute!(out, tty::Clear(tty::ClearType::All), cursor::MoveTo(0, 0))?;
        }
        g.clear = mode.has_clear_on_drop();
        g.reset = mode.has_reset_style_on_drop();
        self.mode.set(mode);
        Ok(TermSession::new(g))
    }
    fn print(&mut self, bytes: &[u8]) -> IoResult<()> {
        let mut out = Io::stdout().lock();
        out.write_all(bytes)?;
        out.flush()
    }
    fn size(&self) -> Option<TermSize> {
        self.size
    }
    fn refresh_size(&mut self) -> IoResult<Option<TermSize>> {
        self.size = Some(Self::cell_size(tty::size()?));
        Ok(self.size)
    }
    fn term_capabilities(&self) -> TermCaps {
        let mut caps = TermCaps::new();
        for c in [TermCap::Keyboard, TermCap::Mouse, TermCap::MouseDrag, TermCap::MouseMotion] {
            caps.set_cap(c);
        }
        caps
    }
    fn listen_resize(&mut self) {}
    fn wait_event(&mut self) -> IoResult<EventKind> {
        loop {
            if let Some(e) = self.next_event(None)? {
                return Ok(e);
            }
        }
    }
    fn poll_event_with(&mut self, policy: TermPollPolicy) -> IoResult<Option<EventKind>> {
        if matches!(policy, TermPollPolicy::Blocking) {
            return self.wait_event().map(Some);
        }
        // Drain filtered reports before declaring the input queue empty.
        while event::poll(Duration::ZERO)? {
            if let Some(e) = self.translate(event::read()?) {
                return Ok(Some(e));
            }
        }
        Ok(None)
    }
}
impl TermCrossterm {
    const fn cell_size((cols, rows): (u16, u16)) -> TermSize {
        TermSize { cols, rows, x: 0, y: 0 }
    }

    fn next_event(&mut self, timeout: Option<Duration>) -> IoResult<Option<EventKind>> {
        let read = || {
            if let Some(dt) = timeout
                && !event::poll(dt)?
            {
                return Ok(None);
            }
            event::read().map(Some)
        };
        match read() {
            Ok(Some(e)) => Ok(self.translate(e)),
            Ok(None) => Ok(None),
            Err(e) if e.kind() == IoErrorKind::Interrupted => Ok(None),
            Err(e) => Err(e),
        }
    }
}
impl RunWait<SystemInstant> for TermCrossterm {
    type Source = SystemInstant;
    type Event = EventKind;
    type Error = IoError;
    fn wait_config(&self) {}
    fn wait_event_until(
        &mut self,
        deadline: TimeDeadline<SystemInstant>,
    ) -> IoResult<Option<EventKind>> {
        loop {
            let dt = deadline.remaining::<SystemInstant>();
            if dt == Some(Duration::ZERO) {
                return Ok(None);
            }
            // Bound individual OS timeouts and retain the original absolute point.
            if let Some(e) = self.next_event(dt.map(|d| d.min(Duration::from_secs(3600))))? {
                return Ok(Some(e));
            }
        }
    }
}
