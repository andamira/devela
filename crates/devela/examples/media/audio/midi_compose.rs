//
//! Compose "First Light" at compile time. Redirect stdout to first-light.mid.
//

use devela::{Io, IoResult, IoWrite, is, unwrap, whilst};
use devela::{MidiDivision, MidiFileWriter, MidiMessage as M, MidiTrackKind as K};

const SONG: ([u8; 2048], usize) = compose();

const fn compose() -> ([u8; 2048], usize) {
    let mut buf = [0; 2048];
    let mut w = unwrap![ok MidiFileWriter::new(&mut buf, 1, MidiDivision::Metrical(480))];
    // Eight bars of 6/8. Each beat of the arpeggio lasts 240 ticks.
    assert!(w.begin_track().is_ok());
    assert!(w.event(0, K::Meta(3, b"First Light")).is_ok());
    assert!(w.event(0, K::Meta(0x58, &[6, 3, 36, 8])).is_ok());
    assert!(w.event(0, K::Meta(0x51, &[0x09, 0x27, 0xc0])).is_ok());
    assert!(w.end_track(8 * 6 * 240).is_ok());

    let chords = [
        [50, 57, 62, 66],
        [47, 54, 62, 66],
        [43, 50, 59, 62],
        [45, 52, 61, 64],
        [47, 54, 62, 66],
        [43, 50, 59, 62],
        [45, 52, 61, 67],
        [50, 57, 62, 66],
    ];
    let melody = [
        [74, 78, 81],
        [83, 81, 78],
        [79, 78, 74],
        [76, 73, 69],
        [71, 74, 78],
        [79, 83, 86],
        [85, 81, 79],
        [78, 76, 74],
    ];
    whilst! { channel in 0..2; {
        assert!(w.begin_track().is_ok());
        let program = is! { channel == 0, 10, 46 };
        assert!(w.event(0, K::Channel(M::ProgramChange { channel, program })).is_ok());
        whilst! { bar in 0..8; {
            let mut i = 0;
            while i < 6 {
                let (note, steps, velocity) = if channel == 0 {
                    let j = match i { 0 => 0, 3 => 1, _ => 2, };
                    (melody[bar][j], [3, 1, 2][j], [73, 58, 66][j])
                } else {
                    (chords[bar][[0, 1, 2, 3, 2, 1][i]], 1, [68, 48, 54, 60, 46, 42][i])
                };
                assert!(w.event(0, K::Channel(M::NoteOn { channel, note, velocity })).is_ok());
                assert!(w.event(240 * steps as u32, K::Channel(M::NoteOff { channel, note, velocity: 0 })).is_ok());
                i += steps;
            }
        }}
        assert!(w.end_track(0).is_ok());
    }}
    let Ok(bytes) = w.finish() else { panic!() };
    let len = bytes.len();
    (buf, len)
}

fn main() -> IoResult<()> {
    Io::stdout().lock().write_all(&SONG.0[..SONG.1])
}
