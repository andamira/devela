//
//! Incremental MIDI 1.0 input.
//

use crate::{ConstInit, MidiMessage, is};

#[doc = crate::_tags!(audio event)]
/// One step of a MIDI 1.0 System Exclusive transfer.
#[doc = crate::_doc_meta!{
    location("sys/device/midi", enum MidiSysEx),
    test_size_of2(MidiSysEx = 2 align 1; niche Option),
}]
/// Process payload bytes as they arrive. Only [`End`][Self::End] confirms
/// an explicit end of exclusive. Discard unfinished data on a decoder reset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MidiSysEx {
    /// Start a transfer (0xF0), discarding any unfinished transfer.
    Start,
    /// One seven-bit payload byte, including manufacturer or universal ID bytes.
    Data(u8),
    /// Explicit end of exclusive (0xF7).
    End,
    /// Another non-real-time status interrupted the transfer.
    Interrupted,
}

#[doc = crate::_tags!(audio event)]
/// Decodes messages from a MIDI 1.0 byte stream.
#[doc = crate::_doc_meta!{
    location("sys/device/midi", struct MidiDecoder),
    test_size_of2(MidiDecoder = 2 align 1; niche !Option),
}]
/// Keep one decoder per independent stream, including across reads.
/// Channel messages may omit a repeated status. Real-time messages are
/// emitted immediately, even between data bytes or within System Exclusive.
///
/// [`Self::push`] skips System Exclusive payloads. [`Self::push_stream`]
/// exposes them one byte at a time. A new non-real-time status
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
        self.push_stream(byte).1
    }

    /// Whether a System Exclusive transfer is open across reads.
    #[must_use]
    pub const fn in_sysex(&self) -> bool {
        self.status == 0xf0
    }

    /// Consumes one byte. Process the System Exclusive step first, then
    /// the short message. Both can occur when Tune Request interrupts a transfer.
    ///
    /// Real-time messages leave the transfer open. The next status that
    /// interrupts a transfer is already consumed and must not be replayed.
    #[must_use]
    pub const fn push_stream(&mut self, byte: u8) -> (Option<MidiSysEx>, Option<MidiMessage>) {
        use MidiSysEx as S;
        if byte == 0xf0 {
            self.status = byte;
            self.first = 0x80;
            return (Some(S::Start), None);
        }
        if self.in_sysex() {
            match byte {
                0..=0x7f => return (Some(S::Data(byte)), None),
                0xf7 => {
                    self.reset();
                    return (Some(S::End), None);
                }
                0x80..=0xf6 => return (Some(S::Interrupted), self.push_short(byte)),
                _ => {}
            }
        }
        (None, self.push_short(byte))
    }

    const fn push_short(&mut self, byte: u8) -> Option<MidiMessage> {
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
        is! { status >= 0xf0, self.status = 0 }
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
                is! { let Some(m) = d.push(byte), assert![result.replace(m).is_none()] }
            }
            let expected = match status {
                0xf1 => Some(M::QuarterFrame(1)),
                0xf2 => Some(M::SongPosition(257)),
                0xf3 => Some(M::SongSelect(1)),
                0xf6 => Some(M::TuneRequest),
                _ => None,
            };
            assert_eq![result, expected];
            assert_eq![d.in_sysex(), status == 0xf0];
            is! { d.in_sysex(), assert_eq![d.push(0xf7), None] }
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
    #[test]
    fn midi_sysex_stream() {
        use MidiSysEx as S;
        const OPEN: MidiDecoder = {
            let mut d = MidiDecoder::new();
            let _ = d.push_stream(0xf0);
            d
        };
        assert_eq![core::mem::size_of::<MidiDecoder>(), 2];
        let mut d = OPEN;
        // Cross the u16 boundary natively, the 7-bit payload wrap under Miri.
        let len = if cfg!(miri) { 129 } else { 65_537 };
        for i in 0..len {
            let b = (i & 127) as u8;
            assert_eq![d.push_stream(b), (Some(S::Data(b)), None)];
        }
        for b in 0xf8..=0xff {
            assert_eq![d.push_stream(b), (None, M::decode(&[b]))];
            assert_eq![d, OPEN];
        }
        assert_eq![d.push_stream(0xf7), (Some(S::End), None)];
        assert_eq![d.push_stream(0xf7), (None, None)];
        assert_eq![d.push_stream(42), (None, None)];
    }
    #[test]
    fn midi_sysex_interruptions() {
        use MidiSysEx as S;
        let mut d = MidiDecoder::new();
        for b in 0x80..=0xf6 {
            assert_eq![d.push_stream(0xf0), (Some(S::Start), None)];
            assert_eq![d.push_stream(1), (Some(S::Data(1)), None)];
            let step = if b == 0xf0 { S::Start } else { S::Interrupted };
            let mut fresh = MidiDecoder::new();
            assert_eq![d.push_stream(b), (Some(step), fresh.push(b))];
            assert_eq![d, fresh];
        }
        assert_eq![d.push(0xf0), None];
        d.reset();
        assert_eq![d.push_stream(1), (None, None)];
    }
}
