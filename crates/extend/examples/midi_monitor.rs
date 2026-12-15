//
//! List MIDI ports, monitor an input ID, or inspect a silent demo.
//

use devela::{Env, Io, IoResult, MidiMessage, MidiSysExRef};
use devela_extend::{MidirInput, MidirOutput};

fn display(us: u64, message: Option<MidiMessage>, bytes: &[u8]) {
    match message {
        Some(m) if m.is_note_off() => println!("{us:>10} µs  {m:?} · release"),
        Some(m) => println!("{us:>10} µs  {m:?}"),
        None => match MidiSysExRef::decode(bytes) {
            Some(s) => println!("{us:>10} µs  SysEx {:?} · {:02X?}", s.id(), s.data()),
            None => println!("{us:>10} µs  {bytes:02X?}"),
        },
    }
}

fn main() -> IoResult<()> {
    match Env::args().nth(1).as_deref() {
        Some("--demo") => {
            for (us, bytes) in [
                (0, &[0x90, 60, 100][..]),
                (120_000, &[0x90, 60, 0]),
                (150_000, &[0x90, 60, 48]),
                (180_000, &[0x91, 60, 90]),
                (240_000, &[0x80, 60, 32]),
                (300_000, &[0x81, 60, 64]),
                (310_000, &[0xf8]),
                (320_000, &[0xf0, 0x7d, 1, 0xf7]),
                (330_000, &[0xf0, 0x7e, 0x7f, 6, 1, 0xf7]),
            ] {
                display(us, MidiMessage::decode(bytes), bytes)
            }
        }
        None | Some("--list") => {
            println!("Inputs");
            for (id, name) in MidirInput::ports()? {
                println!("{id} · {name}");
            }
            println!("Outputs");
            for (id, name) in MidirOutput::ports()? {
                println!("{id} · {name}");
            }
        }
        Some(id) => {
            let _input = MidirInput::open(id, display)?;
            println!("Listening on {id}. Press Enter to stop.");
            Io::stdin().read_line(&mut String::new())?;
        }
    }
    Ok(())
}
