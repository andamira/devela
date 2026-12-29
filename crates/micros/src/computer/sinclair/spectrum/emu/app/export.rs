//
//! Saves the display, or the sound, to a file.
//

use super::{
    host::{self, prelude::*},
    volume::Volume,
};
use devela::{AudioChannels, PcmSample, PcmSpec, PcmWav, Png, Pnm, RasterFormat, is};
use devela_micros::{ComputerSpectrum48 as S, Spectrum48BorderFrame, Spectrum48Machine};
use devela_micros::{Spectrum48Picture, SpectrumColor, SpectrumSnapshot, SpectrumSound};

pub(super) type Screen = [u8; S::SCREEN_LEN as usize];

/// What is saved of a machine, depending on the extension of the path.
pub(super) enum Export<'a> {
    /// The last screen, in a `.png`, `.ppm` or `.scr`.
    Screen(&'a str),
    /// The sound of every frame, in a `.wav`.
    Sound(&'a str, Volume, Box<SpectrumSound>, Vec<i16>),
}

impl<'a> Export<'a> {
    /// The samples per second of a `.wav`.
    const RATE: u32 = 48_000;

    pub(super) fn new(path: &'a str, volume: Volume) -> Result<Self, String> {
        match host::extension(path) {
            Some("png" | "ppm" | "scr") => Ok(Self::Screen(path)),
            Some("wav") => {
                let sound = SpectrumSound::new(Self::RATE).unwrap();
                Ok(Self::Sound(path, volume, Box::new(sound), vec![]))
            }
            _ => Err("expected a .png, .ppm, .scr or .wav output".into()),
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
            Self::Screen(path) if host::extension(path) == Some("png") => {
                let mut picture = Spectrum48Picture::new();
                picture.draw(screen, &Spectrum48BorderFrame::new(SpectrumColor::Black), false);
                (path, host::write(path, &png(&picture, [0; 2])?))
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

/// Encodes a picture with some pixels of its border, at each side and above and below.
pub(super) fn png(picture: &Spectrum48Picture, border: [u16; 2]) -> Result<Vec<u8>, String> {
    let [x, y] = border.map(|n| usize::from(Spectrum48Picture::BORDER - n));
    let [w, h] =
        [S::SCREEN_WIDTH + border[0] * 2, S::SCREEN_HEIGHT + border[1] * 2].map(usize::from);
    let indices: Vec<u8> =
        picture.rows()[y..y + h].iter().flat_map(|row| &row[x..x + w]).copied().collect();
    let format = RasterFormat::INDEXED8;
    let mut work = vec![0; Png::work_len(w, h, format).map_err(|e| e.to_string())?];
    let mut out = vec![0; Png::max_encoded_len(w, h, format).map_err(|e| e.to_string())?];
    let palette = &SpectrumColor::PALETTE_RGB8;
    let len = Png::encode_indexed8(&indices, w, h, palette, &[], &mut work, &mut out);
    out.truncate(len.map_err(|e| e.to_string())?);
    Ok(out)
}

/// Saves a picture in the current directory, without replacing any file.
///
/// Returns its name, that starts like the one of what is shown.
pub(super) fn save_picture(
    name: &str,
    picture: &Spectrum48Picture,
    border: [u16; 2],
) -> Result<String, String> {
    save_new(name, "png", &png(picture, border)?)
}
/// Saves the state of a machine, in the same way.
pub(super) fn save_snapshot(name: &str, machine: &Spectrum48Machine<'_>) -> Result<String, String> {
    let mut data = Box::new([0; SpectrumSnapshot::MAX_Z80_LEN]);
    let len = machine.save_z80(&mut data);
    save_new(name, "z80", &data[..len])
}
/// Writes a new file in the current directory, returning its name.
fn save_new(name: &str, extension: &str, data: &[u8]) -> Result<String, String> {
    let mut stem = &name[..name.len() - host::extension(name).map_or(0, |ext| ext.len() + 1)];
    // Without the number of the one that it comes from.
    if let Some((start, number)) = stem.rsplit_once('-')
        && number.len() == 3
        && number.bytes().all(|b| b.is_ascii_digit())
    {
        stem = start;
    }
    let mut paths = (1..1000).map(|i| format!("{stem}-{i:03}.{extension}"));
    let path = paths.find(|path| !host::is_same_file(path, path));
    let path = path.ok_or_else(|| format!("there are too many {stem}-*.{extension}"))?;
    host::write(&path, data).map_err(|e| format!("{path}: {e}"))?;
    Ok(path)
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
