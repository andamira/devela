//
//! The volume of the sound.
//

use super::{args::Spectrum48Option as Opt, host::prelude::*};
use devela::{Decibel, is};

/// How loud the sound is, in equal steps for the ear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Volume {
    level: Decibel,
    muted: bool,
}
impl Default for Volume {
    fn default() -> Self {
        Self { level: Decibel::new(-30), muted: false }
    }
}
impl Volume {
    pub(super) const OPTION: Opt =
        Opt::value("--volume", "DB", "From -60 to 0 decibels, or mute. By default -30");
    /// The softest one that is heard, and the loudest one: the samples as they are.
    const RANGE: [Decibel; 2] = [Decibel::new(-60), Decibel::ZERO];
    /// What each key changes.
    const STEP: Decibel = Decibel::new(2);
    /// The bits of the gain.
    const BITS: u32 = 15;

    pub(super) fn from_text(text: &str) -> Result<Self, String> {
        is! { text == "mute", return Ok(Self { muted: true, ..Self::default() }) }
        let level = text.trim_end_matches("dB").trim_end().parse().ok().map(Decibel::new);
        let level = level.filter(|level| (Self::RANGE[0]..=Self::RANGE[1]).contains(level));
        let level = level.ok_or("expected --volume with decibels from -60 to 0, or mute")?;
        Ok(Self { level, muted: false })
    }

    /// Changes it one step, also making it audible again.
    ///
    /// Under the softest one there's silence.
    pub(super) fn change(&mut self, louder: bool) {
        let [softest, loudest] = Self::RANGE;
        self.level = match louder {
            true => (self.level + Self::STEP).clamp(softest, loudest),
            false if self.level > softest => (self.level - Self::STEP).max(softest),
            false => Decibel::NEG_INFINITY,
        };
        self.muted = false;
    }
    pub(super) const fn mute(&mut self) {
        self.muted = !self.muted;
    }

    /// Returns by how much to multiply each sample, over 2^15.
    pub(super) fn gain(self) -> i32 {
        is! { self.muted, return 0 }
        (self.level.to_amplitude() * (1 << Self::BITS) as f32 + 0.5) as i32
    }
    /// Multiplies a sample, rounding it to the nearest, which matters in the softest volumes.
    pub(super) const fn scale(sample: i16, gain: i32) -> i16 {
        ((sample as i32 * gain + (1 << (Self::BITS - 1))) >> Self::BITS) as i16
    }

    pub(super) fn describe(self) -> String {
        match (self.muted, self.level.is_finite()) {
            (true, _) => "muted".into(),
            (_, false) => "silent".into(),
            _ => self.level.to_string(),
        }
    }
    /// Draws where it is between the softest one and the loudest one, a character for each step.
    pub(super) fn bar(self) -> String {
        let [softest, loudest] = Self::RANGE.map(|level| i32::from(level.hundredths()));
        let step = i32::from(Self::STEP.hundredths());
        let level = i32::from(self.level.hundredths()) - softest + step;
        let filled = is![self.muted, 0, level.max(0) / step] as usize;
        let all = ((loudest - softest) / step + 1) as usize;
        format!("[{}{}]", "#".repeat(filled), "-".repeat(all - filled))
    }
}

#[cfg(test)]
mod _test {
    use super::*;

    #[test]
    fn volumes() {
        let mut volume = Volume::from_text("-3 dB").unwrap();
        volume.change(true);
        assert_eq!(volume.describe(), "-1 dB");
        volume.change(true);
        volume.change(true);
        assert_eq!((volume.describe().as_str(), volume.gain()), ("0 dB", 1 << 15));
        for sample in [i16::MIN, -1, 0, 1, i16::MAX] {
            assert_eq!(Volume::scale(sample, volume.gain()), sample);
        }
        volume.mute();
        assert_eq!((volume.describe().as_str(), volume.gain()), ("muted", 0));
        volume.change(false);
        assert_eq!(volume.describe(), "-2 dB");
        for text in ["", "1", "-61", "40%", "loud", "-inf"] {
            assert!(Volume::from_text(text).is_err());
        }
        assert_eq!(Volume::from_text("mute").unwrap().gain(), 0);
        // it's rounded, the same in both directions
        let gain = Volume::from_text("-20").unwrap().gain();
        assert_eq!(
            [-1000, -14, 14, 16, 1000].map(|n| Volume::scale(n, gain)),
            [-100, -1, 1, 2, 100]
        );
    }
    #[test]
    fn volume_steps() {
        let mut volume = Volume::from_text("0").unwrap();
        assert_eq!(volume.bar(), format!("[{}]", "#".repeat(31)));
        let mut last = volume.gain();
        for i in 1..31 {
            volume.change(false);
            assert_eq!(volume.bar().matches('#').count(), 31 - i);
            // each step is the same proportion, also in the softest ones
            let ratio = f64::from(last) / f64::from(volume.gain());
            assert!((ratio - 1.2589).abs() < 0.03, "{} {ratio}", volume.describe());
            last = volume.gain();
        }
        assert_eq!((volume.describe().as_str(), last), ("-60 dB", 33));
        for _ in 0..2 {
            volume.change(false);
            assert_eq!((volume.describe().as_str(), volume.gain()), ("silent", 0));
            assert_eq!(volume.bar(), format!("[{}]", "-".repeat(31)));
        }
        volume.change(true);
        assert_eq!(volume.describe(), "-60 dB");
    }
}
