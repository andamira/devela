//
//! Standard TAP playback as timed EAR transitions.
//

use core::fmt;

/// A malformed TAP block stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpectrumTapError {
    /// Byte offset of the invalid block's length prefix.
    pub offset: usize,
}

impl fmt::Display for SpectrumTapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid TAP block at byte {}", self.offset)
    }
}
impl core::error::Error for SpectrumTapError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Pilot(u16),
    Sync1,
    Sync2,
    Data(usize),
    Gap,
    End,
}

/// A borrowed Spectrum TAP tape with a virtual playback head.
///
/// Each block has a little-endian 16-bit length, followed by its flag,
/// data and checksum bytes. Playback emits standard ROM-speed pulses in
/// guest T-states, MSB first, with a one-second gap between blocks.
/// The guest ROM, not this transport, verifies the checksum.
pub struct SpectrumTape<'a> {
    image: &'a [u8],
    rest: &'a [u8],
    block: &'a [u8],
    phase: Phase,
    remaining: u32,
    high: bool,
    playing: bool,
}

impl<'a> SpectrumTape<'a> {
    /// Validates framing and mounts a stopped tape at its beginning.
    ///
    /// An empty image, incomplete length or block, or block without room
    /// for a flag and checksum is rejected.
    pub fn new(image: &'a [u8]) -> Result<Self, SpectrumTapError> {
        let mut rest = image;
        if rest.is_empty() {
            return Err(SpectrumTapError { offset: 0 });
        }
        while !rest.is_empty() {
            let Some((_, tail)) = Self::split(rest) else {
                return Err(SpectrumTapError { offset: image.len() - rest.len() });
            };
            rest = tail;
        }
        let mut tape = Self {
            image,
            rest: image,
            block: &[],
            phase: Phase::End,
            remaining: 0,
            high: true,
            playing: false,
        };
        tape.next_block();
        Ok(tape)
    }

    fn split(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
        let len = u16::from_le_bytes(*bytes.first_chunk()?) as usize;
        if len < 2 {
            return None;
        }
        bytes.get(2..)?.split_at_checked(len)
    }

    /// Starts or resumes playback, unless the end has been reached.
    pub fn play(&mut self) {
        self.playing = !self.is_finished();
    }
    /// Pauses playback, retaining the pulse position.
    pub fn pause(&mut self) {
        self.playing = false;
    }
    /// Stops and returns to the first block.
    pub fn rewind(&mut self) {
        self.rest = self.image;
        self.high = true;
        self.playing = false;
        self.next_block();
    }
    /// Whether the tape is currently advancing.
    pub const fn is_playing(&self) -> bool {
        self.playing
    }
    /// Whether all blocks and the final gap have elapsed.
    pub const fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::End)
    }
    /// Current EAR input level (idle high when stopped or finished).
    pub const fn level(&self) -> bool {
        !self.playing || self.high
    }

    fn next_block(&mut self) {
        if let Some((block, rest)) = Self::split(self.rest) {
            self.block = block;
            self.rest = rest;
            // Small flag values use the header-length pilot.
            self.phase = Phase::Pilot(if block[0] < 128 { 8063 } else { 3223 });
            self.remaining = 2168;
        } else {
            self.block = &[];
            self.phase = Phase::End;
            self.remaining = 0;
            self.playing = false;
        }
    }

    fn data_duration(&self, pulse: usize) -> u32 {
        let byte = self.block[pulse / 16];
        if byte & (0x80 >> (pulse / 2 % 8)) == 0 { 855 } else { 1710 }
    }

    fn next_pulse(&mut self) {
        if !matches!(self.phase, Phase::Gap | Phase::End) {
            self.high = !self.high;
        }
        match self.phase {
            Phase::Pilot(n) if n > 1 => {
                self.phase = Phase::Pilot(n - 1);
                self.remaining = 2168;
            }
            Phase::Pilot(_) => {
                self.phase = Phase::Sync1;
                self.remaining = 667;
            }
            Phase::Sync1 => {
                self.phase = Phase::Sync2;
                self.remaining = 735;
            }
            Phase::Sync2 => {
                self.phase = Phase::Data(0);
                self.remaining = self.data_duration(0);
            }
            Phase::Data(n) if n + 1 < self.block.len() * 16 => {
                self.phase = Phase::Data(n + 1);
                self.remaining = self.data_duration(n + 1);
            }
            Phase::Data(_) => {
                self.phase = Phase::Gap;
                self.remaining = 3_500_000;
            }
            Phase::Gap => self.next_block(),
            Phase::End => {}
        }
    }

    /// Advances playback by nominal guest T-states, retaining pulse overshoot.
    pub fn advance(&mut self, mut tstates: u32) {
        while self.playing && tstates >= self.remaining {
            tstates -= self.remaining;
            self.next_pulse();
        }
        if self.playing {
            self.remaining -= tstates;
        }
    }
}

#[cfg(test)]
mod _test {
    use super::*;

    #[test]
    fn framing() {
        for bytes in [&[][..], &[1], &[1, 0, 0], &[2, 0, 0], &[2, 0, 0, 0, 1]] {
            assert!(SpectrumTape::new(bytes).is_err());
        }
        // Corrupt checksums are transported as-is for the ROM to detect.
        assert!(SpectrumTape::new(&[2, 0, 0, 1]).is_ok());
    }

    #[test]
    fn pulses_and_transport() {
        let mut tape = SpectrumTape::new(&[2, 0, 0x80, 0x80, 2, 0, 0, 0]).unwrap();
        assert!(!tape.is_playing());
        tape.advance(10000);
        tape.play();
        assert!(tape.level());
        tape.advance(2167);
        assert!(tape.level());
        tape.advance(1);
        assert!(!tape.level());
        tape.pause();
        tape.advance(10000);
        tape.play();
        assert!(!tape.level());
        tape.advance(3222 * 2168 + 667 + 735);
        assert_eq!(tape.phase, Phase::Data(0));
        let level = tape.level();
        tape.advance(1709);
        assert_eq!(tape.level(), level);
        tape.advance(1);
        assert_ne!(tape.level(), level);
        tape.advance(1710 + 14 * 855 + 2 * 1710 + 14 * 855);
        assert_eq!(tape.phase, Phase::Gap);
        tape.advance(3_500_000 + 8063 * 2168 + 667 + 735 + 32 * 855 + 3_500_000);
        assert!(tape.is_finished());
        assert!(!tape.is_playing());
        tape.rewind();
        tape.play();
        assert_eq!(tape.phase, Phase::Pilot(3223));
        assert_eq!(tape.remaining, 2168);
    }
}
