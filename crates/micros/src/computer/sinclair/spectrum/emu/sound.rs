//
//! Defines [`SpectrumSound`].
//

use crate::is;
use devela::Float;

/// The T-states of a second, in the 48K.
const CPU_HZ: u64 = 3_500_000;

/// How many samples a change of the level takes.
const TAPS: usize = 32;
/// In how many positions between two samples a change is known. The rest are interpolated.
const PHASES: usize = 32;
/// The bits of the weight of each sample.
const BITS: u32 = 14;

/// A change of the level, for each position between two samples, without the frequencies
/// that the samples can't have.
///
/// It's a sinc under a Blackman window. The weights of each position add up to 1.
static STEP: [[i16; TAPS]; PHASES + 1] = {
    /// The highest frequency to keep, over the rate of the samples.
    const CUTOFF: f64 = 0.42;
    const PI: f64 = core::f64::consts::PI;
    const fn cos(x: f64) -> f64 {
        Float(x).cos_minimax().0
    }
    const fn weight(x: f64) -> f64 {
        let half = (TAPS / 2) as f64;
        is! { x <= -half || x >= half, return 0.0 }
        let turn = PI * x / half;
        let window = 0.42 + 0.5 * cos(turn) + 0.08 * cos(2.0 * turn);
        let angle = 2.0 * PI * CUTOFF * x;
        let sinc = is![x == 0.0, 1.0, Float(angle).sin_minimax().0 / angle];
        window * sinc
    }
    let mut table = [[0; TAPS]; PHASES + 1];
    let mut phase = 0;
    while phase <= PHASES {
        let (mut row, mut sum, mut i) = ([0.0; TAPS], 0.0, 0);
        while i < TAPS {
            row[i] = weight(i as f64 - (TAPS / 2 - 1) as f64 - phase as f64 / PHASES as f64);
            sum += row[i];
            i += 1;
        }
        i = 0;
        while i < TAPS {
            let value = row[i] / sum * (1 << BITS) as f64;
            table[phase][i] = (value + is![value < 0.0, -0.5, 0.5]) as i16;
            i += 1;
        }
        phase += 1;
    }
    table
};

#[doc = crate::_tags!(hw audio)]
/// Turns the level of the speaker over time into samples.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", struct SpectrumSound),
    #[cfg(target_pointer_width = "32")]
    test_size_of(SpectrumSound = 16412),
    #[cfg(target_pointer_width = "64")]
    test_size_of(SpectrumSound = 16424),
}]
/// The speaker only has a few levels, that can change at any T-state. Taking them as they are
/// at each sample adds tones that weren't there. Instead, each change is drawn as smooth
/// as the samples allow, in its exact place between them.
///
/// The level is centered little by little, so a silence is always around zero.
///
/// It doesn't allocate, nor know where the samples go. They have to be read
/// at least once in each frame. If they aren't, the oldest are forgotten.
///
/// # Example
/// ```
/// use devela_micros::SpectrumSound;
///
/// let mut sound = SpectrumSound::new(48_000).unwrap();
/// for i in 0..20 {
///     sound.add(if i % 2 == 0 { 10_000 } else { 0 }, 1750); // 1 kHz during 10 ms
/// }
/// let mut samples = [0; 1000];
/// assert_eq!(sound.read(&mut samples), 480);
/// ```
#[derive(Clone, Debug)]
pub struct SpectrumSound {
    /// How much the level changes in each sample, starting with the next one to read.
    changes: [i32; Self::SIZE],
    next: usize,
    /// The samples that nothing can change anymore.
    ready: usize,
    /// The part of the current sample that has passed, over 2^32.
    fraction: u32,
    /// The part of a sample in each T-state, over 2^32.
    step: u32,
    rate: u32,
    /// The last level, if there has been any.
    level: Option<i16>,
    /// The centered level of the last sample that was read.
    sum: i32,
}

impl SpectrumSound {
    const SIZE: usize = 4096;
    /// The most samples that can wait to be read, more than the ones in a frame at any rate.
    pub const CAPACITY: usize = Self::SIZE - TAPS;

    /// Creates the sound for some samples per second, between 8 000 and 192 000.
    #[must_use]
    pub const fn new(rate: u32) -> Option<Self> {
        is! { rate < 8_000 || rate > 192_000, return None }
        Some(Self {
            changes: [0; Self::SIZE],
            next: 0,
            ready: 0,
            fraction: 0,
            step: ((rate as u64) << 32).div_ceil(CPU_HZ) as u32,
            rate,
            level: None,
            sum: 0,
        })
    }
    /// Returns the samples per second.
    #[must_use]
    pub const fn rate(&self) -> u32 {
        self.rate
    }
    /// Gives slightly more samples, or fewer, in parts per million over its rate.
    ///
    /// Useful to follow the clock of the device that plays them. It's limited to 1%.
    pub fn stretch(&mut self, ppm: i32) {
        let ppm = 1_000_000 + i64::from(ppm.clamp(-10_000, 10_000));
        let step = ((u64::from(self.rate) << 32).div_ceil(CPU_HZ)) as i64;
        self.step = (step * ppm / 1_000_000) as u32;
    }
    /// Returns how many samples can be read.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.ready
    }
    /// Returns whether there aren't samples to read.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.ready == 0
    }

    /// Continues with a level during some T-states.
    ///
    /// The first one is the silence.
    pub fn add(&mut self, level: i16, tstates: u32) {
        let last = self.level.replace(level).unwrap_or(level);
        is! { last != level, self.change(i32::from(level) - i32::from(last)) }

        let passed = u64::from(self.fraction) + u64::from(tstates) * u64::from(self.step);
        self.fraction = passed as u32;
        let mut samples = (passed >> 32) as usize;
        while samples > 0 {
            is! { self.ready == Self::CAPACITY, { self.next(); } }
            // Beyond the capacity there's only silence, that isn't worth hurrying.
            let some = samples.min(Self::CAPACITY - self.ready);
            self.ready += some;
            samples -= some;
        }
    }
    /// Draws a change of the level in the current position.
    fn change(&mut self, height: i32) {
        const BETWEEN: u32 = 32 - PHASES.ilog2();
        let phase = (self.fraction >> BETWEEN) as usize;
        let between = (self.fraction << (32 - BETWEEN) >> 16) as i32;
        let start = self.next + self.ready;
        for (i, (&a, &b)) in STEP[phase].iter().zip(&STEP[phase + 1]).enumerate() {
            let (a, b) = (i32::from(a), i32::from(b));
            let weight = a + ((b - a) * between >> 16);
            self.changes[(start + i) % Self::SIZE] += height * weight;
        }
    }

    /// Reads the samples that fit, returning how many.
    pub fn read(&mut self, samples: &mut [i16]) -> usize {
        let count = samples.len().min(self.ready);
        samples[..count].iter_mut().for_each(|sample| *sample = self.next());
        count
    }
    /// Takes the next sample, that has to be there.
    fn next(&mut self) -> i16 {
        self.sum += core::mem::take(&mut self.changes[self.next]);
        self.next = (self.next + 1) % Self::SIZE;
        self.ready -= 1;
        let sample = self.sum >> BITS;
        // It removes what is under 20 Hz or less, depending on the rate.
        self.sum -= self.sum >> (self.rate / 80).ilog2();
        sample.clamp(i16::MIN.into(), i16::MAX.into()) as i16
    }
}

#[cfg(test)]
mod _test {
    use super::*;

    /// Returns a second of a square wave with the `half` period in T-states, already centered.
    fn wave(rate: u32, half: u32) -> ([i16; 96_000], usize) {
        let mut sound = SpectrumSound::new(rate).unwrap();
        let (mut samples, mut len) = ([0; 96_000], 0);
        for i in 0..CPU_HZ as u32 / half {
            sound.add(is![i % 2 == 0, 20_000, 0], half);
            len += sound.read(&mut samples[len..]);
        }
        (samples, len)
    }
    /// Returns the amplitude of a frequency in the last quarter of a second.
    fn amplitude(samples: &[i16], rate: u32, hz: f64) -> f64 {
        let samples = &samples[samples.len() - rate as usize / 4..];
        let (mut x, mut y) = (0.0, 0.0);
        for (i, &sample) in samples.iter().enumerate() {
            let turn = core::f64::consts::TAU * i as f64;
            let at = turn / samples.len() as f64;
            let window = 1.0 - at.cos();
            let angle = turn * hz / f64::from(rate);
            x += f64::from(sample) * window * angle.cos();
            y += f64::from(sample) * window * angle.sin();
        }
        (x * x + y * y).sqrt() * 2.0 / samples.len() as f64
    }

    #[test]
    fn steps() {
        for (i, row) in STEP.iter().enumerate() {
            let sum: i32 = row.iter().map(|&w| i32::from(w)).sum();
            assert!((sum - (1 << BITS)).abs() <= 4, "{i} {sum}");
            // each one is the opposite one backwards
            assert!(row.iter().eq(STEP[PHASES - i].iter().rev()), "{i}");
        }
        assert_eq!(STEP[0][TAPS / 2 - 1], *STEP[0].iter().max().unwrap());
    }

    #[test]
    fn rates() {
        assert!(SpectrumSound::new(7_999).is_none() && SpectrumSound::new(192_001).is_none());
        for rate in [8_000, 44_100, 48_000, 192_000] {
            let mut sound = SpectrumSound::new(rate).unwrap();
            let (mut buf, mut len) = ([0; SpectrumSound::CAPACITY], 0);
            for _ in 0..50 * 10 {
                sound.add(0, 70_000);
                assert!(sound.len() > 100 && sound.len() < SpectrumSound::CAPACITY);
                len += sound.read(&mut buf);
                assert!(sound.is_empty() && buf.iter().all(|&s| s == 0));
            }
            assert!((10 * rate - 1..=10 * rate).contains(&(len as u32)), "{rate} {len}");
            // a bit more, until it's normal again
            for (ppm, expected) in [(1_000, rate / 50 + rate / 50_000), (0, rate / 50)] {
                sound.stretch(ppm);
                sound.add(0, 70_000);
                assert!(sound.read(&mut buf).abs_diff(expected as usize) <= 1);
            }
        }
    }

    #[test]
    fn tones() {
        for rate in [44_100, 48_000] {
            for half in [3977, 811, 397, 211] {
                let (samples, len) = wave(rate, half);
                let (samples, hz) = (&samples[..len], CPU_HZ as f64 / f64::from(2 * half));
                // the one of a square wave, a bit stronger for the higher ones
                let first = amplitude(samples, rate, hz);
                let turn = core::f64::consts::PI * hz / f64::from(rate);
                let expected = 20_000.0 * 2.0 / core::f64::consts::PI * turn / turn.sin();
                assert!((first / expected - 1.0).abs() < 0.002, "{half}: {first} {expected}");
                // and not the ones that don't fit, that would be heard as others
                for i in (3..60).step_by(2) {
                    let (over, limit) = (hz * f64::from(i), f64::from(rate));
                    let heard = (over - (over / limit).round() * limit).abs();
                    let near = |i: u32| (heard - hz * f64::from(i)).abs() < 40.0;
                    if over > limit * 0.51 && heard > 40.0 && !(1..60).any(near) {
                        let wrong = amplitude(samples, rate, heard);
                        assert!(wrong < first / 2000.0, "{half} x{i} {heard}: {wrong}");
                    }
                }
            }
        }
    }

    #[test]
    fn limits() {
        let mut sound = SpectrumSound::new(48_000).unwrap();
        // it forgets the oldest ones
        sound.add(0, 10);
        sound.add(i16::MAX, CPU_HZ as u32);
        assert_eq!(sound.len(), SpectrumSound::CAPACITY);
        let mut buf = [0; 100];
        assert_eq!(sound.read(&mut buf), 100);
        assert!(buf.iter().all(|&s| s == 0), "{buf:?}");
        // the strongest changes, as fast as possible, at any time
        for i in 0..200_000_u32 {
            sound.add(is![i % 2 == 0, i16::MIN, i16::MAX], 11 + i / 100 % 97);
            sound.read(&mut buf);
        }
        // and then it's silent again
        sound.add(i16::MAX, CPU_HZ as u32);
        while sound.read(&mut buf) == 100 {}
        assert!(buf.iter().all(|s| s.abs() <= 1), "{buf:?}");
    }
}
