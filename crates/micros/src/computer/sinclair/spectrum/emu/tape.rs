//
//! Standard TAP playback as timed EAR transitions.
//

use core::fmt;
use devela::Duration;

#[doc = crate::_tags!(error)]
/// A malformed TAP block stream.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", struct SpectrumTapError),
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
struct LoaderActivity {
    gap: u32,
    reads: u8,
    /// The time without sustained polling.
    idle: u32,
}
impl Default for LoaderActivity {
    fn default() -> Self {
        Self { gap: 0, reads: 0, idle: u32::MAX }
    }
}

impl LoaderActivity {
    // At nominal 3.5 MHz: consecutive reads within ~146 us.
    // Sparse keyboard reads must not renew idle.
    const MAX_GAP: u32 = 512;
    const MIN_READS: u8 = 16;
    /// The tape stops between blocks after 100 ms without sustained polling.
    const GAP_TIMEOUT: u32 = SpectrumTape::CLOCK_HZ / 10;
    /// Inside a block it goes on for longer than the second that the ROM waits after
    /// the first edge. Otherwise the blocks that it skips would hardly advance.
    const TIMEOUT: u32 = SpectrumTape::CLOCK_HZ / 4 * 5;

    fn read(&mut self) -> bool {
        self.reads = (self.reads + 1).min(Self::MIN_READS);
        self.gap = Self::MAX_GAP;
        if self.reads == Self::MIN_READS {
            self.idle = 0;
            true
        } else {
            false
        }
    }
    fn advance(&mut self, tstates: u32) {
        self.gap = self.gap.saturating_sub(tstates);
        self.idle = self.idle.saturating_add(tstates);
        if self.gap == 0 {
            self.reads = 0;
        }
    }
}

#[doc = crate::_tags!(hw io time state)]
/// A borrowed Spectrum TAP tape with a virtual playback head.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", struct SpectrumTape),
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
    /// Nominal clock frequency used by standard TAP playback, in Hz.
    pub const CLOCK_HZ: u32 = 3_500_000;
    /// Number of pilot pulses for a block with a flag below 128.
    pub const PILOT_HEADER_PULSES: u16 = 8063;
    /// Number of pilot pulses for a block with a flag of 128 or greater.
    pub const PILOT_DATA_PULSES: u16 = 3223;
    /// Length of one pilot pulse, in T-states.
    pub const PILOT_TSTATES: u32 = 2168;
    /// Length of the first synchronization pulse, in T-states.
    pub const SYNC1_TSTATES: u32 = 667;
    /// Length of the second synchronization pulse, in T-states.
    pub const SYNC2_TSTATES: u32 = 735;
    /// Length of each of the two pulses encoding a zero bit, in T-states.
    pub const ZERO_TSTATES: u32 = 855;
    /// Length of each of the two pulses encoding a one bit, in T-states.
    pub const ONE_TSTATES: u32 = 1710;
    /// Length of the gap after each block, including the last, in T-states.
    pub const GAP_TSTATES: u32 = Self::CLOCK_HZ;

    const fn pilot_pulses(flag: u8) -> u16 {
        if flag < 128 { Self::PILOT_HEADER_PULSES } else { Self::PILOT_DATA_PULSES }
    }

    /// The duration of the encoded bits of these bytes alone, in T-states.
    ///
    /// Each bit has two pulses: 1710 T-states in total for zero and 3420 for one.
    /// No pilot, synchronization, flag, checksum or gap is added implicitly.
    /// Saturates at `u64::MAX`.
    pub fn data_tstates(bytes: &[u8]) -> u64 {
        bytes.iter().fold(0, |sum, byte| {
            let cost = 2
                * (byte.count_zeros() * Self::ZERO_TSTATES + byte.count_ones() * Self::ONE_TSTATES);
            sum.saturating_add(u64::from(cost))
        })
    }

    /// The mean bit rate in bits per second at the nominal clock frequency.
    ///
    /// Counts only the bits of the supplied bytes, excluding all block overhead.
    /// Returns None for an empty slice. The rate varies with the proportion of
    /// one bits: about 2047 bit/s for all zeros, 1023 bit/s for all ones,
    /// or 1365 bit/s when zeros and ones are equally common.
    pub fn data_bit_rate(bytes: &[u8]) -> Option<f64> {
        if bytes.is_empty() {
            None
        } else {
            Some(
                bytes.len() as f64 * 8.0 * f64::from(Self::CLOCK_HZ)
                    / Self::data_tstates(bytes) as f64,
            )
        }
    }

    /// The total nominal duration of the mounted image, in T-states.
    ///
    /// Includes every block's pilot, synchronization, flag, data, checksum,
    /// and the gap after each block. Does not count TAP length prefixes,
    /// transport pauses or host execution overhead. Independent of the current
    /// playback position; saturates at `u64::MAX`.
    pub fn duration_tstates(&self) -> u64 {
        Self::blocks_tstates(self.image)
    }
    /// The duration of these blocks, with everything.
    fn blocks_tstates(mut rest: &[u8]) -> u64 {
        let mut total = 0u64;
        while let Some((block, tail)) = Self::split(rest) {
            total = total
                .saturating_add(Self::lead_tstates(block))
                .saturating_add(Self::data_tstates(block))
                .saturating_add(u64::from(Self::GAP_TSTATES));
            rest = tail;
        }
        total
    }
    /// The duration of what goes before the data of a block.
    fn lead_tstates(block: &[u8]) -> u64 {
        let pilot = u32::from(Self::pilot_pulses(block[0])) * Self::PILOT_TSTATES;
        u64::from(pilot + Self::SYNC1_TSTATES + Self::SYNC2_TSTATES)
    }

    /// The total nominal playback duration at 3.5 MHz, rounded down to nanoseconds.
    ///
    /// See [`Self::duration_tstates`]. This is not a measurement of wall-clock loading time.
    pub fn duration(&self) -> Duration {
        Self::nominal(self.duration_tstates())
    }
    fn nominal(tstates: u64) -> Duration {
        let hz = u64::from(Self::CLOCK_HZ);
        Duration::new(tstates / hz, (tstates % hz * 1_000_000_000 / hz) as u32)
    }

    /// How much of [`Self::duration_tstates`] is before the playback position.
    ///
    /// It goes through the whole image, so it isn't meant to be called for each pulse.
    pub fn position_tstates(&self) -> u64 {
        let left = |total: u32| u64::from(total.saturating_sub(self.remaining));
        let within = match self.phase {
            // the last block has already been counted
            Phase::End => return self.duration_tstates(),
            Phase::Pilot(n) => {
                let done = Self::pilot_pulses(self.block[0]) - n;
                u64::from(u32::from(done) * Self::PILOT_TSTATES) + left(Self::PILOT_TSTATES)
            }
            Phase::Sync1 => {
                Self::lead_tstates(self.block)
                    - u64::from(Self::SYNC2_TSTATES)
                    - u64::from(self.remaining)
            }
            Phase::Sync2 => Self::lead_tstates(self.block) - u64::from(self.remaining),
            Phase::Data(n) => {
                let byte = n / 16;
                let pulses = (byte * 16..n).map(|pulse| self.data_duration(pulse)).sum::<u32>();
                Self::lead_tstates(self.block)
                    + Self::data_tstates(&self.block[..byte as usize])
                    + u64::from(pulses)
                    + left(self.data_duration(n))
            }
            Phase::Gap => {
                Self::lead_tstates(self.block)
                    + Self::data_tstates(self.block)
                    + left(Self::GAP_TSTATES)
            }
        };
        let before = self.image.len() - self.rest.len() - self.block.len() - 2;
        Self::blocks_tstates(&self.image[..before]).saturating_add(within)
    }

    /// The playback position at 3.5 MHz, from zero to [`Self::duration`].
    ///
    /// See [`Self::position_tstates`].
    pub fn position(&self) -> Duration {
        Self::nominal(self.position_tstates())
    }

    /// The bytes of the mounted TAP image.
    pub const fn image(&self) -> &'a [u8] {
        self.image
    }

    /// The number of blocks in the mounted image.
    pub fn block_count(&self) -> usize {
        let split = |rest: &&'a [u8]| Self::split(rest).map(|(_, tail)| tail);
        // the last one is the empty rest
        core::iter::successors(Some(self.image), split).count() - 1
    }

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
            self.phase = Phase::Pilot(Self::pilot_pulses(block[0]));
            self.remaining = Self::PILOT_TSTATES;
        } else {
            self.block = &[];
            self.phase = Phase::End;
            self.remaining = 0;
            self.playing = false;
        }
    }

    fn data_duration(&self, pulse: u32) -> u32 {
        let byte = self.block[(pulse / 16) as usize];
        if byte & (0x80 >> (pulse / 2 % 8)) == 0 {
            Self::ZERO_TSTATES
        } else {
            Self::ONE_TSTATES
        }
    }

    fn next_pulse(&mut self) {
        if !matches!(self.phase, Phase::Gap | Phase::End) {
            self.high = !self.high;
        }
        match self.phase {
            Phase::Pilot(n) if n > 1 => {
                self.phase = Phase::Pilot(n - 1);
                self.remaining = Self::PILOT_TSTATES;
            }
            Phase::Pilot(_) => {
                self.phase = Phase::Sync1;
                self.remaining = Self::SYNC1_TSTATES;
            }
            Phase::Sync1 => {
                self.phase = Phase::Sync2;
                self.remaining = Self::SYNC2_TSTATES;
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
                self.remaining = Self::GAP_TSTATES;
            }
            Phase::Gap => self.next_block(),
            Phase::End => {}
        }
    }

    /// Advances playback by nominal guest T-states, retaining pulse overshoot.
    pub fn advance(&mut self, mut tstates: u32) {
        let mut idle = self.auto.as_ref().map_or(0, |auto| auto.idle);
        if let Some(auto) = &mut self.auto {
            auto.advance(tstates);
        }
        while self.playing {
            // Let the final post-block gap elapse even if the loader returned.
            // Otherwise inactivity leaves a completely loaded tape unfinished.
            let limited =
                self.auto.is_some() && !(self.phase == Phase::Gap && self.rest.is_empty());
            let timeout = match self.phase {
                Phase::Gap => LoaderActivity::GAP_TIMEOUT,
                _ => LoaderActivity::TIMEOUT,
            };
            let left = if limited { timeout.saturating_sub(idle) } else { u32::MAX };
            let elapsed = tstates.min(left);
            if elapsed < self.remaining {
                self.remaining -= elapsed;
                if limited && left <= tstates {
                    self.playing = false;
                }
                break;
            }
            tstates -= self.remaining;
            idle = idle.saturating_add(self.remaining);
            self.next_pulse();
        }
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use devela::is;

    #[test]
    fn data_timing() {
        assert_eq!(SpectrumTape::data_tstates(&[]), 0);
        assert_eq!(SpectrumTape::data_bit_rate(&[]), None);
        assert_eq!(SpectrumTape::data_tstates(&[0]), 8 * 1710);
        assert_eq!(SpectrumTape::data_tstates(&[0xFF]), 8 * 3420);
        assert_eq!(SpectrumTape::data_tstates(&[0x55]), 4 * (1710 + 3420));
        assert_eq!(SpectrumTape::data_bit_rate(&[0]), Some(3_500_000.0 / 1710.0));
        assert_eq!(SpectrumTape::data_bit_rate(&[0xFF]), Some(3_500_000.0 / 3420.0));
        assert_eq!(SpectrumTape::data_bit_rate(&[0x55]), Some(3_500_000.0 / 2565.0));
    }

    #[test]
    fn tape_duration_matches_playback() {
        // A header-length pilot, then a data-length pilot.
        // The length prefixes themselves are not transmitted.
        let mut tape = SpectrumTape::new(&[2, 0, 0, 0, 3, 0, 0xFF, 0x55, 0xAA]).unwrap();
        let header = 8063 * 2168 + 667 + 735 + 16 * 1710 + 3_500_000;
        let data = 3223 * 2168 + 667 + 735 + 16 * 3420 + 8 * 1710 + 3_500_000;
        let total: u32 = header + data;
        assert_eq!(tape.duration_tstates(), u64::from(total));
        assert_eq!(tape.duration().as_nanos(), u128::from(total) * 1_000_000_000 / 3_500_000);
        tape.play();
        tape.advance(total - 1);
        assert!(!tape.is_finished());
        assert_eq!(tape.duration_tstates(), u64::from(total));
        tape.advance(1);
        assert!(tape.is_finished());
        assert_eq!(tape.duration_tstates(), u64::from(total));
    }

    #[test]
    fn position_follows_playback() {
        let image = [2, 0, 0, 0xA5, 3, 0, 0xFF, 0x55, 0xAA];
        let mut tape = SpectrumTape::new(&image).unwrap();
        assert_eq!((tape.image().len(), tape.block_count()), (9, 2));
        assert_eq!((tape.position_tstates(), tape.position()), (0, Duration::ZERO));
        tape.play();
        let (mut at, total) = (0, tape.duration_tstates());
        // steps shorter than a pulse, except in the pilots and the gaps
        while !tape.is_finished() {
            assert_eq!(tape.position_tstates(), at);
            let step = is![matches!(tape.phase, Phase::Pilot(_) | Phase::Gap), 9973, 211];
            tape.advance(step);
            at += u64::from(step);
        }
        assert!(at >= total && at < total + 9973);
        assert_eq!((tape.position_tstates(), tape.position()), (total, tape.duration()));
        tape.rewind();
        assert_eq!(tape.position_tstates(), 0);
    }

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
        for _ in 0..63 {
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
        a.advance(5_000_000);
        for _ in 0..5_000 {
            b.advance(1000);
        }
        assert!(!a.is_playing() && !b.is_playing());
        assert_eq!((a.phase, a.remaining, a.high), (b.phase, b.remaining, b.high));
    }

    #[test]
    fn auto_transport_goes_on_inside_a_block() {
        let poll = |tape: &mut SpectrumTape<'_>| {
            for _ in 0..16 {
                tape.read_ear();
                tape.advance(60);
            }
        };
        let image = [2, 0, 0, 0, 2, 0, 0, 0];
        let mut tape = SpectrumTape::new(&image).unwrap();
        tape.set_auto_play(true);
        // the second that the ROM waits
        for _ in 0..4 {
            poll(&mut tape);
            let before = tape.position_tstates();
            tape.advance(3_510_000);
            assert!(tape.is_playing());
            assert_eq!(tape.position_tstates(), before + 3_510_000);
        }
        // but it stops soon in the gap, before the next block
        poll(&mut tape);
        while tape.phase != Phase::Gap {
            tape.read_ear();
            tape.advance(60);
        }
        tape.advance(3_510_000);
        assert!(!tape.is_playing() && tape.phase == Phase::Gap);
        assert!(SpectrumTape::GAP_TSTATES - tape.remaining <= LoaderActivity::GAP_TIMEOUT);
        // and just when it starts, if the block ends during the wait
        let mut tape = SpectrumTape::new(&image).unwrap();
        tape.set_auto_play(true);
        while tape.phase != Phase::Pilot(300) {
            tape.read_ear();
            tape.advance(60);
        }
        tape.advance(3_510_000);
        assert!(!tape.is_playing() && tape.phase == Phase::Gap);
        assert_eq!(tape.remaining, SpectrumTape::GAP_TSTATES);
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
