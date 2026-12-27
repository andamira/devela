//
//! Conversions between the shared audio types and their ALSA values.
//

use super::_raw;
use crate::{AudioDeviceDir, AudioStreamDir, CStr, PcmLayout, PcmSample};

impl PcmSample {
    /// Returns the native-endian ALSA format.
    pub(super) const fn to_alsa(self) -> _raw::snd_pcm_format_t {
        let big = cfg!(target_endian = "big");
        match self {
            Self::I8 => _raw::SND_PCM_FORMAT_S8,
            Self::U8 => _raw::SND_PCM_FORMAT_U8,
            Self::I16 if big => _raw::SND_PCM_FORMAT_S16_BE,
            Self::I16 => _raw::SND_PCM_FORMAT_S16_LE,
            Self::I24 if big => _raw::SND_PCM_FORMAT_S24_3BE,
            Self::I24 => _raw::SND_PCM_FORMAT_S24_3LE,
            Self::I32 if big => _raw::SND_PCM_FORMAT_S32_BE,
            Self::I32 => _raw::SND_PCM_FORMAT_S32_LE,
            Self::F32 if big => _raw::SND_PCM_FORMAT_FLOAT_BE,
            Self::F32 => _raw::SND_PCM_FORMAT_FLOAT_LE,
            Self::F64 if big => _raw::SND_PCM_FORMAT_FLOAT64_BE,
            Self::F64 => _raw::SND_PCM_FORMAT_FLOAT64_LE,
        }
    }
}
impl PcmLayout {
    pub(super) const fn to_alsa(self) -> _raw::snd_pcm_access_t {
        match self {
            Self::Interleaved => _raw::SND_PCM_ACCESS_RW_INTERLEAVED,
            Self::Planar => _raw::SND_PCM_ACCESS_RW_NONINTERLEAVED,
        }
    }
}
impl AudioStreamDir {
    pub(super) const fn to_alsa(self) -> _raw::snd_pcm_stream_t {
        match self {
            Self::Playback => _raw::SND_PCM_STREAM_PLAYBACK,
            Self::Capture => _raw::SND_PCM_STREAM_CAPTURE,
        }
    }
}
impl AudioDeviceDir {
    /// Returns the direction from the `IOID` value of an ALSA device hint.
    pub(super) const fn from_alsa_ioid(ioid: Option<&CStr>) -> Self {
        match ioid {
            Some(cstr) => match cstr.to_bytes() {
                b"Output" => Self::Playback,
                b"Input" => Self::Capture,
                _ => Self::Unknown,
            },
            None => Self::Duplex,
        }
    }
}
