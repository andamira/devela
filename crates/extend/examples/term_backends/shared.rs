//! What the `term_backends_*` examples share, written over [`TermBackend`].

use core::fmt::{self, Write};
use devela::{Key, TermBackend, TermCap, TermCaps, TermMode, is};

/// Writes to any backend's terminal.
struct Out<'a, T: TermBackend>(&'a mut T);
impl<T: TermBackend> Write for Out<'_, T> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.0.print(s.as_bytes()).map_err(|_| fmt::Error)
    }
}
macro_rules! say {
    ($term:expr, $($arg:tt)*) => {
        let _ = write!(Out($term), $($arg)*);
    };
}

pub fn run<T: TermBackend>(mut term: T, backend: &str) -> Result<(), T::Error> {
    let size = term.size();
    say!(&mut term, "backend: {backend}\r\nsize: {size:?}\r\n");
    report_capabilities(&mut term)?;
    let mode = report_modes(&mut term)?;
    report_events(&mut term, mode)
}

/// Prints the capabilities known before and after probing.
fn report_capabilities<T: TermBackend>(term: &mut T) -> Result<(), T::Error> {
    use TermCap as C;
    let before = term.term_capabilities();
    let probed = term.probe_term_capabilities()?;
    say!(term, "\r\ncapability        before  probed\r\n");
    for (name, cap) in [
        ("keyboard", C::Keyboard),
        ("mouse", C::Mouse),
        ("mouse drag", C::MouseDrag),
        ("mouse motion", C::MouseMotion),
        ("mouse sgr", C::MouseSgr),
        ("mouse sgr pixels", C::MouseSgrPixels),
        ("focus", C::Focus),
        ("bracketed paste", C::BracketedPaste),
        ("kitty keyboard", C::KittyKeyboard),
        ("ansi", C::Ansi),
        ("cursor", C::Cursor),
        ("style", C::Style),
        ("alt screen", C::AltScreen),
        ("sync update", C::SyncUpdate),
        ("sixel", C::Sixel),
        ("kitty images", C::KittyImage),
        ("device attributes", C::QueryDeviceAttrs),
    ] {
        let yes_no = |caps: TermCaps| if caps.has(cap) { "yes" } else { "-" };
        say!(term, "{name:<18}{:<8}{}\r\n", yes_no(before), yes_no(probed));
    }
    let depths = (before.color_depth(), probed.color_depth());
    say!(term, "color depth: {:?}, probed {:?}\r\n", depths.0, depths.1);
    Ok(())
}

/// Tries each mode in a session of its own, and returns those useful for events.
///
/// Accepting a mode doesn't mean the terminal honors it.
fn report_modes<T: TermBackend>(term: &mut T) -> Result<TermMode, T::Error> {
    let raw = TermMode::raw();
    let modes = [
        ("mouse", raw.mouse(), false),
        ("mouse drag", raw.mouse_drag(), true),
        ("mouse motion", raw.mouse_motion(), false),
        ("mouse pixels", raw.mouse_pixels(), false),
        ("focus events", raw.with(TermMode::FOCUS_EVENTS), true),
        ("bracketed paste", raw.with(TermMode::BRACKETED_PASTE), true),
        ("sync update", raw.with(TermMode::SYNC_UPDATE), false),
        ("kitty keyboard", raw.kitty_keyboard(), false),
        ("kitty all keys", raw.kitty_keyboard_all(), true),
    ];
    let mut events = raw;
    say!(term, "\r\n{:<18}session\r\n", "mode");
    for (name, mode, for_events) in modes {
        let accepted = term.session(mode).is_ok();
        say!(term, "{name:<18}{}\r\n", if accepted { "accepted" } else { "refused" });
        is! { accepted && for_events, events = events.with(mode) }
    }
    Ok(events)
}

/// Prints the events as the backend delivers them.
fn report_events<T: TermBackend>(term: &mut T, mode: TermMode) -> Result<(), T::Error> {
    term.listen_resize();
    let _session = term.session(mode)?;
    say!(term, "\r\nPress keys, drag the mouse, paste or resize. Esc exits.\r\n");
    loop {
        let event = term.wait_event()?;
        say!(term, "{event:?}\r\n");
        is! { event.some_key().is_some_and(|k| k.semantic == Key::Escape), return Ok(()) }
    }
}
