//
//! Saves the display, or the sound, to a file.
//

use super::{
    host::{self, prelude::*},
    volume::Volume,
};
use devela::{AudioChannels, PcmSample, PcmSpec, PcmWav, Pnm, is};
use devela_micros::{ComputerSpectrum48 as S, Spectrum48Machine, SpectrumSound};

pub(super) type Screen = [u8; S::SCREEN_LEN as usize];

/// What is saved of a machine, depending on the extension of the path.
pub(super) enum Export<'a> {
    /// The last screen, in a `.scr` or `.ppm`.
    Screen(&'a str),
    /// The sound of every frame, in a `.wav`.
    Sound(&'a str, Volume, Box<SpectrumSound>, Vec<i16>),
}

impl<'a> Export<'a> {
    /// The samples per second of a `.wav`.
    const RATE: u32 = 48_000;

    pub(super) fn new(path: &'a str, volume: Volume) -> Result<Self, String> {
        match host::extension(path) {
            Some("scr" | "ppm") => Ok(Self::Screen(path)),
            Some("wav") => {
                let sound = SpectrumSound::new(Self::RATE).unwrap();
                Ok(Self::Sound(path, volume, Box::new(sound), vec![]))
            }
            _ => Err("expected a .scr, .ppm or .wav output".into()),
        }
    }

    /// Runs a frame, or until `stops` says so after a step. Returns whether it ended.
    pub(super) fn frame(
        &mut self,
        machine: &mut Spectrum48Machine<'_>,
        stops: impl Fn(&Spectrum48Machine<'_>) -> bool,
    ) -> Result<bool, String> {
        let ended = loop {
            let step = match self {
                Self::Screen(_) => machine.step(),
                Self::Sound(_, _, sound, _) => machine.step_with_sound(sound),
            };
            let end = step.map_err(|e| e.to_string())?;
            is! { stops(machine), break false }
            is! { end, break true }
        };
        if let Self::Sound(_, volume, sound, samples) = self {
            let start = samples.len();
            samples.resize(start + sound.len(), 0);
            sound.read(&mut samples[start..]);
            let gain = volume.gain();
            samples[start..].iter_mut().for_each(|s| *s = Volume::scale(*s, gain));
        }
        Ok(ended)
    }

    pub(super) fn save(&self, screen: &Screen) -> Result<(), String> {
        let (path, saved) = match self {
            Self::Screen(path) if host::extension(path) == Some("scr") => {
                (path, host::write(path, screen))
            }
            Self::Screen(path) => (path, host::write(path, &ppm(screen)?)),
            Self::Sound(path, _, sound, samples) => {
                (path, host::write(path, &wav(samples, sound.rate())?))
            }
        };
        saved.map_err(|e| format!("{path}: {e}"))
    }
}

fn wav(samples: &[i16], rate: u32) -> Result<Vec<u8>, String> {
    let bytes: Vec<u8> = samples.iter().flat_map(|sample| sample.to_le_bytes()).collect();
    let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Mono, rate);
    PcmWav::spec_to_vec(spec, &bytes).map_err(|e| e.to_string())
}

pub(super) fn ppm(screen: &Screen) -> Result<Vec<u8>, String> {
    let (w, h) = (S::SCREEN_WIDTH as usize, S::SCREEN_HEIGHT as usize);
    let mut rgb = vec![[[0; 3]; S::SCREEN_WIDTH as usize]; h];
    for (y, line) in rgb.iter_mut().enumerate() {
        assert!(S::screen_line_rgb8(screen, y as u8, false, line));
    }
    let bytes = rgb.as_flattened().as_flattened();
    let mut out = vec![0; bytes.len() + 32];
    let len = Pnm::encode_p6_rgb8(bytes, w, h, &mut out).map_err(|e| format!("{e:?}"))?;
    out.truncate(len);
    Ok(out)
}
