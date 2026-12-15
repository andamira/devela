//
//! Incremental MIDI 1.0 input.
//

use crate::{ConstInit, MidiMessage};

#[doc = crate::_tags!(audio event)]
/// Decodes short messages from a MIDI 1.0 byte stream.
#[doc = crate::_doc_meta!{
    location("sys/device/midi", struct MidiDecoder),
    test_size_of(MidiDecoder = 2|16; niche !Option),
}]
/// Keep one decoder per independent stream, including across reads.
/// Channel messages may omit a repeated status. Real-time messages are
/// emitted immediately, even between data bytes or within System Exclusive.
///
/// System Exclusive payloads are skipped. A new non-real-time status
/// replaces any incomplete message. Stray data and reserved statuses
/// produce no output. Use [`MidiMessage::decode`] for strict packet validation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MidiDecoder {
    status: u8, // zero when waiting for a status
    first: u8,  // 0x80 lies outside the seven-bit data range
}

impl ConstInit for MidiDecoder {
    const INIT: Self = Self::new();
}
impl Default for MidiDecoder {
    fn default() -> Self {
        Self::new()
    }
}

impl MidiDecoder {
    /// Starts with no running status or buffered data.
    #[must_use]
    pub const fn new() -> Self {
        Self { status: 0, first: 0x80 }
    }

    /// Discards partial data and running status after a stream discontinuity.
    pub const fn reset(&mut self) {
        *self = Self::new();
    }

    /// Consumes one wire byte and returns a message when complete.
    #[must_use]
    pub const fn push(&mut self, byte: u8) -> Option<MidiMessage> {
        match byte {
            // Even reserved real-time statuses leave framing untouched.
            0xf8..=0xff => return MidiMessage::decode(&[byte]),
            0x80..=0xf7 => {
                self.reset();
                match byte {
                    0x80..=0xef | 0xf1..=0xf3 => self.status = byte,
                    0xf6 => return Some(MidiMessage::TuneRequest),
                    _ => {}
                }
                return None;
            }
            _ => {}
        }
        let status = self.status;
        let message = match status {
            0 => return None,
            0xc0..=0xdf | 0xf1 | 0xf3 => MidiMessage::decode(&[status, byte]),
            _ if self.first == 0x80 => {
                self.first = byte;
                return None;
            }
            _ => MidiMessage::decode(&[status, self.first, byte]),
        };
        self.first = 0x80;
        if status >= 0xf0 {
            self.status = 0;
        }
        message
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use MidiMessage as M;

    #[test]
    fn midi_running_status() {
        let mut d = MidiDecoder::new();
        for status in 0x80..=0xef {
            assert_eq![d.push(status), None];
            for a in [0, 60, 127] {
                let mut result = d.push(a);
                let bytes = [status, a, 100];
                let len = if (0xc0..=0xdf).contains(&status) {
                    2
                } else {
                    assert_eq![result, None];
                    result = d.push(100);
                    3
                };
                assert_eq![result.unwrap(), M::decode(&bytes[..len]).unwrap()];
            }
        }
        d.reset();
        assert_eq![d.push(60), None];
        assert_eq![d.push(100), None];
    }
    #[test]
    fn midi_interleaved() {
        const PARTIAL: MidiDecoder = {
            let mut d = MidiDecoder::new();
            let _ = d.push(0x90);
            let _ = d.push(60);
            d
        };
        for byte in 0xf8..=0xff {
            let mut d = PARTIAL;
            assert_eq![d.push(byte), M::decode(&[byte])];
            assert_eq![d, PARTIAL];
            assert_eq![d.push(0), M::decode(&[0x90, 60, 0])];
        }
    }
    #[test]
    fn midi_system_common() {
        for status in 0xf0..=0xf7 {
            let mut d = MidiDecoder::new();
            let mut result = None;
            for byte in [0x90, 60, status, 1, 2, 3, 4] {
                if let Some(m) = d.push(byte) {
                    assert![result.replace(m).is_none()];
                }
            }
            let expected = match status {
                0xf1 => Some(M::QuarterFrame(1)),
                0xf2 => Some(M::SongPosition(257)),
                0xf3 => Some(M::SongSelect(1)),
                0xf6 => Some(M::TuneRequest),
                _ => None,
            };
            assert_eq![result, expected];
            assert_eq![d, MidiDecoder::new()];
        }
    }
    #[test]
    fn midi_sysex_recovery() {
        let mut d = MidiDecoder::new();
        let mut bytes = [0xf0, 1, 0xf8, 2, 0xf7, 3, 0xf0, 4, 0xc1, 7].into_iter();
        let mut messages = bytes.by_ref().filter_map(|b| d.push(b));
        assert_eq![messages.next(), Some(M::Clock)];
        assert_eq![messages.next(), Some(M::ProgramChange { channel: 1, program: 7 })];
        assert_eq![messages.next(), None];
    }
}
