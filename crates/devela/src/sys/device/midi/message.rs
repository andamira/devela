//
//! Short MIDI 1.0 messages.
//

#[doc = crate::_tags!(audio event)]
/// A complete fixed-length [MIDI 1.0 message](https://midi.org/summary-of-midi-1-0-messages).
#[doc = crate::_doc_meta!{
    location("sys/device/midi", enum MidiMessage),
    test_size_of2(MidiMessage = {
        64: 4 align 2, 32: 4 align 2, 16a1: 4 align 1, 16a2: 4 align 2,
    }; niche Option),
}]
/// Channels are zero-based (0..=15). Data bytes are seven bits. Pitch bend
/// and song position use 14 bits. Pitch bend is centered at 8192.
///
/// Decoding preserves the original status, including a zero-velocity Note On.
/// Use [`Self::is_note_off`] to recognize either form of note release.
/// For running status and interleaved real-time messages, use
/// [`MidiDecoder`][crate::MidiDecoder].
#[non_exhaustive]
#[allow(missing_docs)] // Named fields follow the MIDI terminology above.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MidiMessage {
    /// Releases a note with the given release velocity.
    NoteOff { channel: u8, note: u8, velocity: u8 },
    /// Starts a note, or releases it when velocity is zero.
    NoteOn { channel: u8, note: u8, velocity: u8 },
    /// Polyphonic aftertouch.
    KeyPressure { channel: u8, note: u8, pressure: u8 },
    /// Controller or channel mode change.
    ControlChange { channel: u8, controller: u8, value: u8 },
    /// Instrument selection.
    ProgramChange { channel: u8, program: u8 },
    /// Channel aftertouch.
    ChannelPressure { channel: u8, pressure: u8 },
    /// Pitch wheel position.
    PitchBend { channel: u8, value: u16 },
    /// MIDI time code quarter frame, including the piece number.
    QuarterFrame(u8),
    /// Song position in units of six timing clocks.
    SongPosition(u16),
    /// Selects a song.
    SongSelect(u8),
    /// Requests tuning.
    TuneRequest,
    /// Timing clock pulse.
    Clock,
    /// Starts playback from the beginning.
    Start,
    /// Resumes playback.
    Continue,
    /// Stops playback.
    Stop,
    /// Active sensing heartbeat.
    ActiveSensing,
    /// System reset.
    Reset,
}

impl MidiMessage {
    /// Decodes exactly one message. Rejects invalid data, reserved status
    /// bytes, incomplete packets and trailing bytes.
    #[must_use]
    pub const fn decode(bytes: &[u8]) -> Option<Self> {
        use MidiMessage as M;
        let (s, a, b) = match *bytes {
            [s] => {
                return match s {
                    0xf6 => Some(M::TuneRequest),
                    0xf8 => Some(M::Clock),
                    0xfa => Some(M::Start),
                    0xfb => Some(M::Continue),
                    0xfc => Some(M::Stop),
                    0xfe => Some(M::ActiveSensing),
                    0xff => Some(M::Reset),
                    _ => None,
                };
            }
            [s, a] if a < 128 => {
                return match s {
                    0xc0..=0xcf => Some(M::ProgramChange { channel: s & 15, program: a }),
                    0xd0..=0xdf => Some(M::ChannelPressure { channel: s & 15, pressure: a }),
                    0xf1 => Some(M::QuarterFrame(a)),
                    0xf3 => Some(M::SongSelect(a)),
                    _ => None,
                };
            }
            [s, a, b] if a < 128 && b < 128 => (s, a, b),
            _ => return None,
        };
        let channel = s & 15;
        let value = a as u16 | ((b as u16) << 7);
        Some(match s {
            0x80..=0x8f => M::NoteOff { channel, note: a, velocity: b },
            0x90..=0x9f => M::NoteOn { channel, note: a, velocity: b },
            0xa0..=0xaf => M::KeyPressure { channel, note: a, pressure: b },
            0xb0..=0xbf => M::ControlChange { channel, controller: a, value: b },
            0xe0..=0xef => M::PitchBend { channel, value },
            0xf2 => M::SongPosition(value),
            _ => return None,
        })
    }

    /// Writes a complete message and returns the occupied prefix.
    /// Invalid fields leave the buffer unchanged and return `None`.
    #[must_use]
    pub const fn encode(self, buf: &mut [u8; 3]) -> Option<&[u8]> {
        use MidiMessage as M;
        let (status, ch, a, b, len) = match self {
            M::NoteOff { channel, note, velocity } => (0x80, channel, note, velocity, 3),
            M::NoteOn { channel, note, velocity } => (0x90, channel, note, velocity, 3),
            M::KeyPressure { channel, note, pressure } => (0xa0, channel, note, pressure, 3),
            M::ControlChange { channel, controller, value } => {
                (0xb0, channel, controller, value, 3)
            }
            M::ProgramChange { channel, program } => (0xc0, channel, program, 0, 2),
            M::ChannelPressure { channel, pressure } => (0xd0, channel, pressure, 0, 2),
            M::PitchBend { channel, value } if value < 16384 => {
                (0xe0, channel, (value & 127) as u8, (value >> 7) as u8, 3)
            }
            M::SongPosition(v) if v < 16384 => (0xf2, 0, (v & 127) as u8, (v >> 7) as u8, 3),
            M::PitchBend { .. } | M::SongPosition(_) => return None,
            M::QuarterFrame(v) => (0xf1, 0, v, 0, 2),
            M::SongSelect(v) => (0xf3, 0, v, 0, 2),
            M::TuneRequest => (0xf6, 0, 0, 0, 1),
            M::Clock => (0xf8, 0, 0, 0, 1),
            M::Start => (0xfa, 0, 0, 0, 1),
            M::Continue => (0xfb, 0, 0, 0, 1),
            M::Stop => (0xfc, 0, 0, 0, 1),
            M::ActiveSensing => (0xfe, 0, 0, 0, 1),
            M::Reset => (0xff, 0, 0, 0, 1),
        };
        if ch > 15 || a > 127 || b > 127 {
            return None;
        }
        *buf = [status | ch, a, b];
        Some(buf.split_at(len).0)
    }

    /// Whether this message releases a note.
    #[must_use]
    pub const fn is_note_off(self) -> bool {
        matches!(self, Self::NoteOff { .. } | Self::NoteOn { velocity: 0, .. })
    }
}

#[cfg(test)]
mod _test {
    use super::MidiMessage as M;

    #[test]
    fn midi_round_trip() {
        let mut buf = [0; 3];
        let mut check = |bytes: &[u8]| {
            if let Some(m) = M::decode(bytes) {
                assert_eq![m.encode(&mut buf), Some(bytes)];
            }
        };
        for s in 0..=255 {
            // Keep both channel extremes and every system status under Miri.
            if cfg!(miri) && (0x80..0xf0).contains(&s) && !matches!(s & 15, 0 | 15) {
                continue;
            }
            check(&[s]);
            for a in [0, 1, 64, 127] {
                check(&[s, a]);
                for b in [0, 1, 64, 127] {
                    check(&[s, a, b]);
                }
            }
        }
    }
    #[test]
    fn midi_boundaries() {
        const OFF: M = M::decode(&[0x9f, 60, 0]).unwrap();
        assert![OFF.is_note_off()];
        assert_eq![OFF, M::NoteOn { channel: 15, note: 60, velocity: 0 }];
        assert_eq![M::decode(&[0xe0, 0, 64]), Some(M::PitchBend { channel: 0, value: 8192 })];
        assert_eq![M::decode(&[0xf8]), Some(M::Clock)];
        for bad in [&[][..], &[0x90, 60], &[0xc0, 1, 2], &[0xf9], &[0x90, 128, 0], &[0xf0, 0xf7]] {
            assert![M::decode(bad).is_none()];
        }
        let mut buf = [42; 3];
        for bad in [
            M::SongPosition(16384),
            M::ProgramChange { channel: 16, program: 0 },
            M::SongSelect(128),
        ] {
            assert![bad.encode(&mut buf).is_none()];
            assert_eq![buf, [42; 3]];
        }
    }
}
