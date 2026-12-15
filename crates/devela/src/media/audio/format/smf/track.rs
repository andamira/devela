//! Timed events within one Standard MIDI File track.

use crate::{MidiMessage, OptRes, is, whilst};

#[doc = crate::_tags!(audio event)]
/// A timed event in one Standard MIDI File track.
#[doc = crate::_doc_meta!{
    location("media/audio/format", struct MidiTrackEvent),
    #[cfg(target_pointer_width = "32")]
    test_size_of(MidiTrackEvent = 24|192; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(MidiTrackEvent = 40|320; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MidiTrackEvent<'a> {
    /// Ticks since the previous event or the start of this track.
    pub delta: u32,
    /// Absolute tick within this track, including this event's delta.
    pub tick: u64,
    /// Decoded channel message or borrowed variable-length data.
    pub kind: MidiTrackKind<'a>,
}

#[doc = crate::_tags!(audio event)]
/// The payload of a [`MidiTrackEvent`].
#[doc = crate::_doc_meta!{
    location("media/audio/format", enum MidiTrackKind),
    #[cfg(target_pointer_width = "32")]
    test_size_of(MidiTrackKind = 12|96; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(MidiTrackKind = 24|192; niche Option),
}]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MidiTrackKind<'a> {
    /// A channel message with any running status restored.
    Channel(MidiMessage),
    /// Meta type and its data, including unknown types.
    Meta(u8, &'a [u8]),
    /// F0 packet data, excluding F0 and retaining any terminating F7.
    SysEx(&'a [u8]),
    /// F7 continuation or escape data, excluding the packet marker.
    Escape(&'a [u8]),
}
impl MidiTrackKind<'_> {
    /// Returns microseconds per quarter note for a three-byte Set Tempo event.
    #[must_use]
    pub const fn tempo_us(&self) -> Option<u32> {
        match self {
            Self::Meta(0x51, [a, b, c]) => Some(u32::from_be_bytes([0, *a, *b, *c])),
            _ => None,
        }
    }
}

#[doc = crate::_tags!(audio)]
/// An event cursor with independent tick and running status state.
#[doc = crate::_doc_meta!{
    location("media/audio/format", struct MidiTrack),
    #[cfg(target_pointer_width = "32")]
    test_size_of(MidiTrack = 24|192; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(MidiTrack = 40|320; niche Option),
}]
/// A malformed track yields one error containing the byte offset of the
/// offending event within the track data. Other tracks remain readable.
#[derive(Clone, Debug)]
pub struct MidiTrack<'a> {
    rest: &'a [u8],
    offset: usize,
    tick: u64,
    running: u8,
    done: bool,
}
impl<'a> MidiTrack<'a> {
    pub(super) const fn new(rest: &'a [u8]) -> Self {
        Self { rest, offset: 0, tick: 0, running: 0, done: false }
    }
    /// Reads the next event, including the required final End of Track.
    ///
    /// Returns the event's starting byte offset on malformed framing, invalid
    /// channel data or a missing or misplaced End of Track. Then stops.
    pub const fn next_event(&mut self) -> OptRes<MidiTrackEvent<'a>, usize> {
        is! { self.done, return None }
        let at = self.offset;
        self.done = true;
        let Some((delta, bytes)) = vlq(self.rest) else { return Some(Err(at)) };
        let [first, tail @ ..] = bytes else { return Some(Err(at)) };
        let (status, data) = if *first < 128 { (self.running, bytes) } else { (*first, tail) };
        let (kind, rest) = match status {
            0x80..=0xef => {
                let len = if matches!(status, 0xc0..=0xdf) { 1 } else { 2 };
                is! { data.len() < len, return Some(Err(at)) }
                let message = if len == 1 {
                    MidiMessage::decode(&[status, data[0]])
                } else {
                    MidiMessage::decode(&[status, data[0], data[1]])
                };
                let Some(m) = message else { return Some(Err(at)) };
                self.running = status;
                (MidiTrackKind::Channel(m), data.split_at(len).1)
            }
            0xff | 0xf0 | 0xf7 => {
                self.running = 0;
                let (ty, body) = if status == 0xff {
                    let [ty, body @ ..] = data else { return Some(Err(at)) };
                    is! { *ty >= 128, return Some(Err(at)) }
                    (*ty, body)
                } else {
                    (0, data)
                };
                let Some((len, body)) = vlq(body) else { return Some(Err(at)) };
                is! { len as u64 > body.len() as u64, return Some(Err(at)) }
                let (payload, rest) = body.split_at(len as usize);
                let kind = match status {
                    0xf0 => MidiTrackKind::SysEx(payload),
                    0xf7 => MidiTrackKind::Escape(payload),
                    _ => MidiTrackKind::Meta(ty, payload),
                };
                (kind, rest)
            }
            _ => return Some(Err(at)),
        };
        if let MidiTrackKind::Meta(0x2f, payload) = kind {
            is! { !payload.is_empty() || !rest.is_empty(), return Some(Err(at)) }
        } else {
            self.done = false
        }
        self.offset += self.rest.len() - rest.len();
        self.rest = rest;
        // A 32-bit chunk length and 28-bit deltas bound the total below 2^60.
        self.tick += delta as u64;
        Some(Ok(MidiTrackEvent { delta, tick: self.tick, kind }))
    }
}
impl<'a> Iterator for MidiTrack<'a> {
    type Item = Result<MidiTrackEvent<'a>, usize>;
    fn next(&mut self) -> Option<Self::Item> {
        self.next_event()
    }
}

const fn vlq(mut bytes: &[u8]) -> Option<(u32, &[u8])> {
    let mut value = 0;
    whilst! { i in 0..4; {
        let [b, tail @ ..] = bytes else { return None };
        value = (value << 7) | ((*b & 127) as u32);
        is! { *b < 128, return Some((value, tail)) }
        bytes = tail;
    }}
    None
}
