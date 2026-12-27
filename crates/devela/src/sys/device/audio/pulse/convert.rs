//
//! Conversions between the shared audio types and their PulseAudio values.
//

use super::_raw;
use crate::{AudioChannel, AudioChannels, AudioStreamDir, PcmSample, PcmSpec, whilst};

impl PcmSample {
    /// Returns the native-endian PulseAudio format, if there is one.
    pub(super) const fn to_pulse(self) -> Option<_raw::pa_sample_format_t> {
        let big = cfg!(target_endian = "big");
        match self {
            Self::U8 => Some(_raw::PA_SAMPLE_U8),
            Self::I16 if big => Some(_raw::PA_SAMPLE_S16BE),
            Self::I16 => Some(_raw::PA_SAMPLE_S16LE),
            Self::I24 if big => Some(_raw::PA_SAMPLE_S24BE),
            Self::I24 => Some(_raw::PA_SAMPLE_S24LE),
            Self::I32 if big => Some(_raw::PA_SAMPLE_S32BE),
            Self::I32 => Some(_raw::PA_SAMPLE_S32LE),
            Self::F32 if big => Some(_raw::PA_SAMPLE_FLOAT32BE),
            Self::F32 => Some(_raw::PA_SAMPLE_FLOAT32LE),
            Self::I8 | Self::F64 => None,
        }
    }
}
impl AudioStreamDir {
    pub(super) const fn to_pulse(self) -> _raw::pa_stream_direction_t {
        match self {
            Self::Playback => _raw::PA_STREAM_PLAYBACK,
            Self::Capture => _raw::PA_STREAM_RECORD,
        }
    }
}
impl AudioChannels {
    /// Returns the channel map in the order of [`channels_expanded`](Self::channels_expanded).
    pub(super) const fn to_pulse_map(self) -> _raw::pa_channel_map {
        let mut map = [_raw::PA_CHANNEL_POSITION_MONO; _raw::PA_CHANNELS_MAX];
        if !matches!(self, Self::Mono) {
            // With back channels the surround pair is at the sides, otherwise at the rear.
            let sides = matches!(self, Self::Surround7_0 | Self::Surround7_1);
            let channels = self.channels_expanded();
            whilst! { i in 0..channels.len(); {
                map[i] = match channels[i] {
                    AudioChannel::L => _raw::PA_CHANNEL_POSITION_FRONT_LEFT,
                    AudioChannel::R => _raw::PA_CHANNEL_POSITION_FRONT_RIGHT,
                    AudioChannel::C => _raw::PA_CHANNEL_POSITION_FRONT_CENTER,
                    AudioChannel::LFE => _raw::PA_CHANNEL_POSITION_LFE,
                    AudioChannel::Ls if sides => _raw::PA_CHANNEL_POSITION_SIDE_LEFT,
                    AudioChannel::Rs if sides => _raw::PA_CHANNEL_POSITION_SIDE_RIGHT,
                    AudioChannel::Ls | AudioChannel::Lb => _raw::PA_CHANNEL_POSITION_REAR_LEFT,
                    AudioChannel::Rs | AudioChannel::Rb => _raw::PA_CHANNEL_POSITION_REAR_RIGHT,
                };
            }}
        }
        _raw::pa_channel_map { channels: self.channels(), map }
    }
}

/// Returns the buffering attributes that ask for the given latency.
pub(super) const fn latency_attr(spec: PcmSpec, latency_ms: u32) -> _raw::pa_buffer_attr {
    let frames = spec.sample_rate as u64 * latency_ms as u64 / 1000;
    let frame_bytes = spec.frame_bytes() as u64;
    let mut bytes = frames.saturating_mul(frame_bytes);
    // at least one frame, and never `u32::MAX`, which means the server default
    if bytes < frame_bytes {
        bytes = frame_bytes;
    }
    if bytes >= u32::MAX as u64 {
        bytes = u32::MAX as u64 - 1;
    }
    let bytes = bytes as u32;
    _raw::pa_buffer_attr {
        maxlength: u32::MAX,
        tlength: bytes, // playback
        prebuf: u32::MAX,
        minreq: u32::MAX,
        fragsize: bytes, // capture
    }
}
