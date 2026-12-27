//
//! Inspect input and resize events. Escape exits.
//

use devela::{Duration, IoResult, Key, RunWait, TermBackend, TermCap, TermMode, is};
use devela_extend::TermCrossterm;

fn main() -> IoResult<()> {
    let mut term = TermCrossterm::open()?;
    term.listen_resize();

    let caps = term.probe_term_capabilities()?;
    let mut mode = TermMode::raw().fullscreen().mouse_motion();
    // also shows when the keys are repeated and released
    is! { caps.has(TermCap::KittyKeyboard), mode = mode.kitty_keyboard_all() }
    let _session = term.session(mode)?;
    term.print(format!("{caps:?}\r\n").as_bytes())?;
    term.print(b"Press keys, move the mouse or resize. Esc exits.\r\n")?;

    let mut next = term.deadline_after(Duration::from_secs(1)).unwrap();

    loop {
        let Some(e) = term.wait_event_until(next)? else {
            term.print(b".")?;
            next = term.deadline_after(Duration::from_secs(1)).unwrap();
            continue;
        };
        is! { e.some_key().is_some_and(|k| k.semantic == Key::Escape), return Ok(()) }
        term.print(format!("{e:?}\r\n").as_bytes())?;
    }
}
