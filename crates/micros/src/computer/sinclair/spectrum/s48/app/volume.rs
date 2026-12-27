//
//! The volume of the sound.
//

use super::{args::Spectrum48Option as Opt, host::prelude::*};
use devela::is;

/// How loud the sound is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Volume {
    percent: u8,
    muted: bool,
}
impl Default for Volume {
    fn default() -> Self {
        Self { percent: 40, muted: false }
    }
}
impl Volume {
    pub(super) const OPTION: Opt =
        Opt::value("--volume", "N", "From 0 to 100, also for an output.wav. By default 40");
    /// What each key changes.
    const STEP: u8 = 10;
    /// The bits of the gain.
    const BITS: u32 = 15;

    pub(super) fn from_text(text: &str) -> Result<Self, String> {
        let percent = text.trim_end_matches('%').parse().ok().filter(|&n| n <= 100);
        let percent = percent.ok_or("expected --volume with a number from 0 to 100")?;
        Ok(Self { percent, muted: false })
    }

    /// Changes it one step, also making it audible again.
    pub(super) fn change(&mut self, louder: bool) {
        let down = self.percent.saturating_sub(Self::STEP);
        self.percent = is![louder, (self.percent + Self::STEP).min(100), down];
        self.muted = false;
    }
    pub(super) const fn mute(&mut self) {
        self.muted = !self.muted;
    }

    /// Returns by how much to multiply each sample, over 2^15.
    ///
    /// It grows with the square, that is heard as more regular.
    pub(super) fn gain(self) -> i32 {
        let percent = is![self.muted, 0, i32::from(self.percent)];
        (percent * percent << Self::BITS) / 10_000
    }
    pub(super) const fn scale(sample: i16, gain: i32) -> i16 {
        (sample as i32 * gain >> Self::BITS) as i16
    }

    pub(super) fn describe(self) -> String {
        is![self.muted, "muted".into(), format!("{}%", self.percent)]
    }
}

#[cfg(test)]
mod _test {
    use super::*;

    #[test]
    fn volumes() {
        let mut volume = Volume::from_text("85%").unwrap();
        volume.change(true);
        volume.change(true);
        assert_eq!((volume.describe().as_str(), volume.gain()), ("100%", 1 << 15));
        assert_eq!(Volume::scale(i16::MIN, volume.gain()), i16::MIN);
        volume.mute();
        assert_eq!((volume.describe().as_str(), volume.gain()), ("muted", 0));
        volume.change(false);
        assert_eq!(volume.describe(), "90%");
        (0..12).for_each(|_| volume.change(false));
        assert_eq!((volume.describe().as_str(), volume.gain()), ("0%", 0));
        assert_eq!(Volume::scale(1000, Volume::from_text("50").unwrap().gain()), 250);
        for text in ["", "101", "-1", "loud"] {
            assert!(Volume::from_text(text).is_err());
        }
    }
}
