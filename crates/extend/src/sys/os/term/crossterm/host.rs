//
//! Crossterm terminal host.
//

mod input;

use ::crossterm::{cursor, event, execute, style, terminal as tty};
use devela::{Cell, Duration, EventKind, Rc, RunWait, SystemInstant, TimeDeadline, VecDeque, is};
use devela::{Io, IoError, IoErrorKind, IoResult, IoWrite};
use devela::{
    TermBackend, TermCap, TermCaps, TermLineMode, TermMode, TermPollPolicy, TermSession, TermSize,
};
#[cfg(unix)]
use devela::{TermInputParser, TermProbe};

#[doc = crate::_tags!(term platform)]
/// Terminal host for a single synchronous reader on one thread.
#[doc = crate::_doc_meta!{
    location("sys/os/term", struct TermCrossterm),
    #[cfg(target_pointer_width = "32")]
    test_size_of(TermCrossterm = 36|288; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(TermCrossterm = 56|448; niche Option),
}]
/// Translates [Crossterm events](https://docs.rs/crossterm/0.29/crossterm/event/enum.Event.html)
/// into [`EventKind`]. [`RunWait`] uses [`SystemInstant`] deadlines.
///
/// Use one session at a time. Mouse capture uses cell coordinates.
/// Crossterm decodes Escape before delivery, so all immediate policies coincide.
/// It doesn't give the physical keys, nor the text of the Kitty keyboard protocol.
///
/// # Probing
/// On Unix, with stdin and stdout on a terminal, probing reads the replies
/// with a [`TermProbe`][devela::TermProbe] before Crossterm can see them,
/// and queues what the user types in the meantime.
/// Modes that a session can't enable are left out.
/// Elsewhere it returns the current capabilities.
#[derive(Debug)]
pub struct TermCrossterm {
    size: Option<TermSize>,
    mode: Rc<Cell<TermMode>>,
    caps: TermCaps,
    // events typed while probing
    typed: VecDeque<EventKind>,
}

#[doc = crate::_tags!(term guard)]
/// Restores the modes acquired by a Crossterm session, including partial setup.
#[doc = crate::_doc_meta!{
    location("sys/os/term", struct TermCrosstermRestore),
    #[cfg(target_pointer_width = "32")]
    test_size_of(TermCrosstermRestore = 12|96; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(TermCrosstermRestore = 16|128; niche Option),
}]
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
    keyboard: bool,
    mouse: bool,
    clear: bool,
    reset: bool,
}
impl Drop for TermCrosstermRestore {
    fn drop(&mut self) {
        let mut out = Io::stdout();
        self.active.set(TermMode::new());
        is! { self.mouse, execute!(out, event::DisableMouseCapture); }
        is! { self.keyboard, execute!(out, event::PopKeyboardEnhancementFlags); }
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
            caps: Self::default_caps(),
            typed: VecDeque::new(),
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
            keyboard: false,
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
        if mode.has_kitty_keyboard() || mode.has_kitty_keyboard_all() {
            use event::KeyboardEnhancementFlags as F;
            let mut flags = F::DISAMBIGUATE_ESCAPE_CODES | F::REPORT_ALTERNATE_KEYS;
            if mode.has_kitty_keyboard_all() {
                flags |= F::REPORT_EVENT_TYPES | F::REPORT_ALL_KEYS_AS_ESCAPE_CODES;
            }
            execute!(out, event::PushKeyboardEnhancementFlags(flags))?;
            g.keyboard = true;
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
        self.caps
    }
    #[cfg(unix)]
    fn probe_term_capabilities(&mut self) -> IoResult<TermCaps> {
        self.run_probe(TermProbe::new(TermCaps::ANSI_BASE))
    }
    #[cfg(unix)]
    fn probe_image_capabilities(&mut self) -> IoResult<TermCaps> {
        self.run_probe(TermProbe::images(self.caps))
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
        if let Some(e) = self.typed.pop_front() {
            return Ok(Some(e));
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
    /// Completes a size in cells with the one in pixels, or with zeros if it isn't known.
    fn cell_size((cols, rows): (u16, u16)) -> TermSize {
        let (x, y) = match tty::window_size() {
            Ok(size) if (size.columns, size.rows) == (cols, rows) => (size.width, size.height),
            _ => (0, 0),
        };
        TermSize { cols, rows, x, y }
    }

    fn default_caps() -> TermCaps {
        let mut caps = TermCaps::new();
        for c in [TermCap::Keyboard, TermCap::Mouse, TermCap::MouseDrag, TermCap::MouseMotion] {
            caps.set_cap(c);
        }
        caps
    }

    /// Does the I/O of a `probe` in raw mode, and keeps the resulting capabilities.
    #[cfg(unix)]
    fn run_probe(&mut self, mut probe: TermProbe) -> IoResult<TermCaps> {
        if !super::probe::is_terminal() {
            return Ok(self.caps);
        }
        let raw = tty::is_raw_mode_enabled()?;
        is! { !raw, tty::enable_raw_mode()? }
        let mut typed = Vec::new();
        let result = super::probe::exchange(&mut probe, &mut typed);
        is! { !raw, tty::disable_raw_mode()? }

        let mut parser = TermInputParser::new();
        self.typed.extend(typed.into_iter().filter_map(|byte| parser.feed(byte)));
        self.typed.extend(parser.flush());
        result?;

        self.caps = probe.caps();
        for cap in [TermCap::MouseSgrPixels, TermCap::BracketedPaste, TermCap::SyncUpdate] {
            self.caps.unset_cap(cap);
        }
        Ok(self.caps)
    }

    fn next_event(&mut self, timeout: Option<Duration>) -> IoResult<Option<EventKind>> {
        if let Some(e) = self.typed.pop_front() {
            return Ok(Some(e));
        }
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
