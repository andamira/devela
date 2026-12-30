//! Standard MIDI File output into borrowed storage.

use super::{file::MidiDivision, track::MidiTrackKind};

#[doc = crate::_tags!(audio)]
/// Failure to encode a Standard MIDI File.
#[doc = crate::_doc_meta!{
    location("media/audio/format", enum MidiWriteError),
    test_size_of(MidiWriteError = 1|8; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MidiWriteError {
    /// Invalid format number or time division.
    Header,
    /// Missing, unfinished or excess track.
    Track,
    /// Invalid delta, channel message, meta type or payload length.
    Event,
    /// Insufficient output space or track length exceeds the SMF limit.
    Capacity,
}

#[doc = crate::_tags!(audio)]
/// Writes a Standard MIDI File into a mutable byte slice without allocation.
#[doc = crate::_doc_meta!{
    location("media/audio/format", struct MidiFileWriter),
    #[cfg(target_pointer_width = "32")]
    test_size_of(MidiFileWriter<'_> = 20|160; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(MidiFileWriter<'_> = 40|320; niche Option),
}]
/// Start each track with [`Self::begin_track`] and close it with [`Self::end_track`]
/// or an explicit End of Track event. Track lengths and counts are filled in
/// automatically. Failed writes leave the previous output and cursor intact.
/// Channel messages always include their status byte.
#[derive(Debug)]
pub struct MidiFileWriter<'a> {
    buf: &'a mut [u8],
    pos: usize,
    start: usize, // track data offset, or zero between tracks
    count: u16,
}
use MidiWriteError as E;

impl<'a> MidiFileWriter<'a> {
    /// Writes the header for format 0, 1 or 2.
    pub const fn new(
        buf: &'a mut [u8],
        format: u16,
        division: MidiDivision,
    ) -> Result<Self, MidiWriteError> {
        if format > 2 {
            return Err(E::Header);
        }
        let [a, b] = match division {
            MidiDivision::Metrical(n @ 1..=0x7fff) => n.to_be_bytes(),
            MidiDivision::Smpte(code @ (-24 | -25 | -29 | -30), ticks @ 1..=255) => {
                [code as u8, ticks]
            }
            _ => return Err(E::Header),
        };
        if buf.len() < 14 {
            return Err(E::Capacity);
        }
        let mut w = Self { buf, pos: 0, start: 0, count: 0 };
        w.append(b"MThd");
        w.append(&[0, 0, 0, 6, 0, format as u8, 0, 0, a, b]);
        Ok(w)
    }

    /// Starts a track at tick zero. Format 0 permits exactly one track.
    pub const fn begin_track(&mut self) -> Result<(), MidiWriteError> {
        if self.start != 0 || self.count == u16::MAX || (self.buf[9] == 0 && self.count != 0) {
            return Err(E::Track);
        }
        if self.buf.len() - self.pos < 8 {
            return Err(E::Capacity);
        }
        self.append(b"MTrk\0\0\0\0");
        self.start = self.pos;
        Ok(())
    }

    /// Writes an event after the given delta in ticks. Meta and SysEx data
    /// follow [`MidiTrackKind`] framing. The caller supplies any terminating
    /// F7 byte and is responsible for message-specific payload semantics.
    pub const fn event(
        &mut self,
        delta: u32,
        kind: MidiTrackKind<'_>,
    ) -> Result<(), MidiWriteError> {
        use MidiTrackKind as K;
        if self.start == 0 {
            return Err(E::Track);
        }
        if delta > 0x0fff_ffff {
            return Err(E::Event);
        }
        let mut header = [0; 10];
        let mut n = vlq(&mut header, 0, delta);
        let mut short = [0; 3];
        let mut end = false;
        let data = match kind {
            K::Channel(m) => {
                let Some(bytes) = m.encode(&mut short) else { return Err(E::Event) };
                if bytes[0] >= 0xf0 {
                    return Err(E::Event);
                }
                bytes
            }
            K::Meta(ty, data) => {
                end = ty == 0x2f;
                if ty >= 128 || (end && !data.is_empty()) {
                    return Err(E::Event);
                }
                header[n] = 0xff;
                header[n + 1] = ty;
                n += 2;
                data
            }
            K::SysEx(data) | K::Escape(data) => {
                header[n] = if matches!(kind, K::SysEx(_)) { 0xf0 } else { 0xf7 };
                n += 1;
                data
            }
        };
        if !matches!(kind, K::Channel(_)) {
            if data.len() as u64 > 0x0fff_ffff {
                return Err(E::Event);
            }
            n = vlq(&mut header, n, data.len() as u32);
        }
        let size = n as u64 + data.len() as u64;
        if size > (self.buf.len() - self.pos) as u64
            || size + (self.pos - self.start) as u64 > u32::MAX as u64
        {
            return Err(E::Capacity);
        }
        self.append(header.split_at(n).0);
        self.append(data);
        if end {
            let len = ((self.pos - self.start) as u32).to_be_bytes();
            let mut i = 0;
            while i < 4 {
                self.buf[self.start - 4 + i] = len[i];
                i += 1;
            }
            self.start = 0;
            self.count += 1;
            [self.buf[10], self.buf[11]] = self.count.to_be_bytes();
        }
        Ok(())
    }

    /// Closes the current track after an optional trailing rest in ticks.
    pub const fn end_track(&mut self, delta: u32) -> Result<(), MidiWriteError> {
        self.event(delta, MidiTrackKind::Meta(0x2f, &[]))
    }

    /// Returns the occupied prefix if at least one track is complete and none is open.
    pub const fn finish(self) -> Result<&'a [u8], MidiWriteError> {
        if self.start != 0 || self.count == 0 {
            return Err(E::Track);
        }
        Ok(self.buf.split_at(self.pos).0)
    }

    const fn append(&mut self, bytes: &[u8]) {
        let mut i = 0;
        while i < bytes.len() {
            self.buf[self.pos] = bytes[i];
            self.pos += 1;
            i += 1;
        }
    }
}

// Both deltas and payload lengths use at most four big-endian seven-bit groups.
const fn vlq(buf: &mut [u8; 10], mut pos: usize, value: u32) -> usize {
    let mut shift = 21;
    while shift > 0 {
        if value >> shift != 0 {
            buf[pos] = ((value >> shift) as u8 & 127) | 128;
            pos += 1;
        }
        shift -= 7;
    }
    buf[pos] = (value & 127) as u8;
    pos + 1
}
