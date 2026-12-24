//
//! Standard TAP playback as timed EAR transitions.
//

use core::fmt;

#[doc = crate::_tags!(error)]
/// A malformed TAP block stream.
#[doc = crate::_doc_meta!{
    location("computer/zx/spectrum", struct SpectrumTapError),
    #[cfg(target_pointer_width = "16")]
    test_size_of(SpectrumTapError = 2),
    #[cfg(target_pointer_width = "32")]
    test_size_of(SpectrumTapError = 4),
    #[cfg(target_pointer_width = "64")]
    test_size_of(SpectrumTapError = 8),
}]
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
impl devela::Error for SpectrumTapError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Pilot(u16),
    Sync1,
    Sync2,
    Data(u32), // Up to 16 pulses per byte in a 65535-byte block.
    Gap,
    End,
}

// A loader polls EAR much more frequently than the ROM keyboard scanner.
#[derive(Default)]
struct LoaderActivity {
    gap: u32,
    reads: u8,
    idle: u32,
}

impl LoaderActivity {
    // At nominal 3.5 MHz: consecutive reads within ~146 us; stop after 100 ms
    // without sustained polling. Sparse keyboard reads must not renew idle.
    const MAX_GAP: u32 = 512;
    const MIN_READS: u8 = 16;
    const TIMEOUT: u32 = 350_000;

    fn read(&mut self) -> bool {
        self.reads = (self.reads + 1).min(Self::MIN_READS);
        self.gap = Self::MAX_GAP;
        if self.reads == Self::MIN_READS {
            self.idle = Self::TIMEOUT;
            true
        } else {
            false
        }
    }
    fn advance(&mut self, tstates: u32) {
        self.gap = self.gap.saturating_sub(tstates);
        self.idle = self.idle.saturating_sub(tstates);
        if self.gap == 0 {
            self.reads = 0;
        }
    }
}

#[doc = crate::_tags!(hw io time state)]
/// A borrowed Spectrum TAP tape with a virtual playback head.
#[doc = crate::_doc_meta!{
    location("computer/zx/spectrum", struct SpectrumTape),
    #[cfg(target_pointer_width = "32")]
    test_size_of(SpectrumTape<'_> = 56),
    #[cfg(target_pointer_width = "64")]
    test_size_of(SpectrumTape<'_> = 80),
}]
///
/// Each block has a little-endian 16-bit length, followed by its flag,
/// data and checksum bytes. Playback emits standard ROM-speed pulses in
/// guest T-states at the nominal 3.5 MHz clock, MSB first, with a
/// one-second gap after each block.
/// The guest ROM, not this transport, verifies the checksum.
pub struct SpectrumTape<'a> {
    image: &'a [u8],
    rest: &'a [u8],
    block: &'a [u8],
    phase: Phase,
    remaining: u32,
    high: bool,
    playing: bool,
    auto: Option<LoaderActivity>,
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
            auto: None,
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

    /// Starts or resumes manual playback, disabling automatic transport.
    pub fn play(&mut self) {
        self.auto = None;
        self.playing = !self.is_finished();
    }
    /// Pauses playback and disables automatic transport, retaining the pulse position.
    pub fn pause(&mut self) {
        self.auto = None;
        self.playing = false;
    }
    /// Stops, disables automatic transport and returns to the first block.
    pub fn rewind(&mut self) {
        self.auto = None;
        self.rest = self.image;
        self.high = true;
        self.playing = false;
        self.next_block();
    }
    /// Enables or disables automatic transport based on sustained EAR polling.
    ///
    /// Enabling starts with a stopped tape at the current position. Disabling
    /// leaves playback unchanged. Manual play, pause and rewind disable auto mode.
    /// This is a heuristic, not a guarantee of loader recognition.
    pub fn set_auto_play(&mut self, enabled: bool) {
        self.auto = enabled.then(LoaderActivity::default);
        if enabled {
            self.playing = false;
        }
    }
    /// Whether automatic transport is enabled.
    pub const fn is_auto_play(&self) -> bool {
        self.auto.is_some()
    }
    /// Samples EAR and observes a guest port read for automatic transport.
    /// Host inspection should use [`Self::level`] instead.
    pub fn read_ear(&mut self) -> bool {
        if let Some(auto) = &mut self.auto
            && auto.read()
        {
            self.playing = !matches!(self.phase, Phase::End);
        }
        self.level()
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

    fn data_duration(&self, pulse: u32) -> u32 {
        let byte = self.block[(pulse / 16) as usize];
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
            Phase::Data(n) if n + 1 < self.block.len() as u32 * 16 => {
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
        let mut idle = self.auto.as_ref().map_or(u32::MAX, |auto| auto.idle);
        if let Some(auto) = &mut self.auto {
            auto.advance(tstates);
        }
        while self.playing {
            // Let the final post-block gap elapse even if the loader returned.
            // Otherwise inactivity leaves a completely loaded tape unfinished.
            let limited =
                self.auto.is_some() && !(self.phase == Phase::Gap && self.rest.is_empty());
            let elapsed = if limited { tstates.min(idle) } else { tstates };
            if elapsed < self.remaining {
                self.remaining -= elapsed;
                if limited && idle <= tstates {
                    self.playing = false;
                }
                break;
            }
            tstates -= self.remaining;
            idle = idle.saturating_sub(self.remaining);
            self.next_pulse();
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
    fn auto_transport() {
        let mut tape = SpectrumTape::new(&[2, 0, 0, 0, 2, 0, 0, 0]).unwrap();
        tape.set_auto_play(true);
        // Ordinary keyboard polling: eight rows each frame.
        for _ in 0..50 {
            for _ in 0..8 {
                tape.read_ear();
                tape.advance(100);
            }
            tape.advance(69_000);
            assert!(!tape.is_playing());
        }
        assert_eq!(tape.remaining, 2168);
        // A tight loader loop starts playback without a ROM address check.
        for _ in 0..16 {
            tape.read_ear();
            tape.advance(60);
        }
        assert!(tape.is_playing());
        assert_eq!(tape.remaining, 2168 - 60);
        // Keyboard polling must not keep an abandoned load going.
        for _ in 0..6 {
            for _ in 0..8 {
                tape.read_ear();
                tape.advance(100);
            }
            tape.advance(69_000);
        }
        assert!(!tape.is_playing());
        let remaining = tape.remaining;
        tape.advance(10_000);
        assert_eq!(tape.remaining, remaining);
        for _ in 0..16 {
            tape.read_ear();
            tape.advance(60);
        }
        assert!(tape.is_playing());
        tape.pause();
        assert!(!tape.is_auto_play());
        for _ in 0..32 {
            tape.read_ear();
            tape.advance(60);
        }
        assert!(!tape.is_playing());
        tape.set_auto_play(true);
        tape.rewind();
        assert!(!tape.is_auto_play());
        assert_eq!(tape.remaining, 2168);
    }

    #[test]
    fn auto_timeout_is_chunk_independent() {
        let start = || {
            let mut tape = SpectrumTape::new(&[2, 0, 0, 0]).unwrap();
            tape.set_auto_play(true);
            for _ in 0..16 {
                tape.read_ear();
                tape.advance(60);
            }
            tape
        };
        let (mut a, mut b) = (start(), start());
        a.advance(400_000);
        for _ in 0..400 {
            b.advance(1000);
        }
        assert!(!a.is_playing() && !b.is_playing());
        assert_eq!((a.phase, a.remaining, a.high), (b.phase, b.remaining, b.high));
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
