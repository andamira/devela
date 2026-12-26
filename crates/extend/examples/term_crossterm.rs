//
//! Inspect input and resize events. Escape exits.
//

use devela::{Duration, IoResult, Key, RunWait, TermBackend, TermMode, is};
use devela_extend::TermCrossterm;

fn main() -> IoResult<()> {
    let mut term = TermCrossterm::open()?;
    term.listen_resize();

    let _session = term.session(TermMode::raw().fullscreen().mouse_motion())?;
    let caps = term.probe_term_capabilities()?;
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
