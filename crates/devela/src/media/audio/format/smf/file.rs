//! Standard MIDI File headers and track chunks.

use super::track::MidiTrack;

#[doc = crate::_tags!(audio)]
/// The tick timebase shared by all tracks of a [`MidiFile`].
#[doc = crate::_doc_meta!{
    location("media/audio/format", enum MidiDivision),
    test_size_of(MidiDivision = 4|32; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MidiDivision {
    /// Ticks per quarter note. Tempo events determine elapsed time.
    Metrical(u16),
    /// SMPTE frame code (-24, -25, -29 drop-frame or -30) and ticks per frame.
    Smpte(i8, u8),
}

#[doc = crate::_tags!(audio)]
/// A borrowed Standard MIDI File with checked header and chunk boundaries.
#[doc = crate::_doc_meta!{
    location("media/audio/format", struct MidiFile),
    #[cfg(target_pointer_width = "32")]
    test_size_of(MidiFile = 16|128; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(MidiFile = 24|192; niche Option),
}]
/// Iterate [`Self::tracks`] in file order. Each track starts at tick zero.
/// Format 1 tracks share a timeline. Format 2 tracks are independent sequences.
/// Event validation is deferred to [`MidiTrack::next_event`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MidiFile<'a> {
    format: u16,
    count: u16,
    division: MidiDivision,
    chunks: &'a [u8],
}

impl<'a> MidiFile<'a> {
    /// Checks the header, time division, chunk lengths and declared track count.
    /// Skips header extensions and unknown chunks. Rejects a second header.
    #[must_use]
    pub const fn decode(bytes: &'a [u8]) -> Option<Self> {
        let Some((b"MThd", header, chunks)) = chunk(bytes) else { return None };
        let [a, b, c, d, e, f, ..] = *header else { return None };
        let format = u16::from_be_bytes([a, b]);
        let count = u16::from_be_bytes([c, d]);
        if format > 2 || count == 0 || (format == 0 && count != 1) {
            return None;
        }
        let division = match (e as i8, f) {
            (0, 0) => return None,
            (0..=127, _) => MidiDivision::Metrical(u16::from_be_bytes([e, f])),
            (code @ (-24 | -25 | -29 | -30), 1..=255) => MidiDivision::Smpte(code, f),
            _ => return None,
        };
        let mut rest = chunks;
        let mut left = count;
        while !rest.is_empty() {
            let Some((id, _, tail)) = chunk(rest) else { return None };
            match id {
                b"MThd" => return None,
                b"MTrk" if left == 0 => return None,
                b"MTrk" => left -= 1,
                _ => {}
            }
            rest = tail;
        }
        if left != 0 {
            return None;
        }
        Some(Self { format, count, division, chunks })
    }
    /// Returns the SMF format number (0, 1 or 2).
    #[must_use]
    pub const fn format(&self) -> u16 {
        self.format
    }
    /// Returns the number of track chunks.
    #[must_use]
    pub const fn track_count(&self) -> u16 {
        self.count
    }
    /// Returns the file's tick timebase.
    #[must_use]
    pub const fn division(&self) -> MidiDivision {
        self.division
    }
    /// Starts a fresh traversal of the tracks.
    #[must_use]
    pub const fn tracks(&self) -> MidiTracks<'a> {
        MidiTracks { rest: self.chunks }
    }
}

const fn chunk(bytes: &[u8]) -> Option<(&[u8], &[u8], &[u8])> {
    if bytes.len() < 8 {
        return None;
    }
    let (id, body) = bytes.split_at(4);
    let [a, b, c, d, rest @ ..] = body else { return None };
    let n = u32::from_be_bytes([*a, *b, *c, *d]);
    if n as u64 > rest.len() as u64 {
        return None;
    }
    let (data, tail) = rest.split_at(n as usize);
    Some((id, data, tail))
}

#[doc = crate::_tags!(audio)]
/// A cursor over the track chunks of a [`MidiFile`].
#[doc = crate::_doc_meta!{
    location("media/audio/format", struct MidiTracks),
    #[cfg(target_pointer_width = "32")]
    test_size_of(MidiTracks = 8|64; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(MidiTracks = 16|128; niche Option),
}]
#[derive(Clone, Debug)]
pub struct MidiTracks<'a> {
    rest: &'a [u8],
}
impl<'a> MidiTracks<'a> {
    /// Returns the next track, skipping unknown chunks.
    pub const fn next_track(&mut self) -> Option<MidiTrack<'a>> {
        while let Some((id, bytes, tail)) = chunk(self.rest) {
            self.rest = tail;
            if let b"MTrk" = id {
                return Some(MidiTrack::new(bytes));
            }
        }
        None
    }
}
impl<'a> Iterator for MidiTracks<'a> {
    type Item = MidiTrack<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        self.next_track()
    }
}
