//
//! List gamepads with --list or watch events until Ctrl+C.
//

use devela::{Env, is};

#[cfg(not(target_arch = "wasm32"))]
fn main() -> devela::IoResult<()> {
    use devela::{RunWait, TimeDeadline};
    let mut host = devela_extend::GilrsBackend::open()?;
    for (id, name) in host.gamepads() {
        println!("{id:?} · {name}");
    }
    is! { Env::args().any(|a| a == "--list"), return Ok(()) }
    while let Some(event) = host.wait_event_until(TimeDeadline::Never)? {
        println!("{:?} {:?}", event.target, event.kind);
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn main() {}
