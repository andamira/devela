//
//! Defines [`PulseError`].
//

#[cfg(ffi_pulse··)]
use super::_raw;
#[cfg(ffi_pulse··)]
use crate::CStr;
use crate::{PcmSample, PcmSpec, c_int, impl_trait};

#[doc = crate::_tags!(audio linux error)]
/// PulseAudio PCM error.
#[doc = crate::_doc_meta!{
    location("sys/device/audio/pulse", enum PulseError),
    test_size_of2(PulseError = 16 align 4),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum PulseError {
    /// PulseAudio returned an error code.
    Code(c_int),
    /// The requested PCM spec is invalid.
    InvalidSpec(PcmSpec),
    /// PulseAudio has no format for this PCM sample encoding.
    UnsupportedSample(PcmSample),
    /// The Rust sample type does not match the PCM sample encoding.
    SampleMismatch { pcm: PcmSample, ty: PcmSample },
    /// The buffer spec does not match the stream spec.
    SpecMismatch { buffer: PcmSpec, stream: PcmSpec },
    /// The PCM buffer does not contain complete frames.
    IncompleteFrames,
    /// Native PulseAudio support was not compiled in.
    Unavailable,
}
impl_trait![fmt::Display+Error for PulseError |self, f| match *self {
    Self::Code(code) => cfg_select! {
        ffi_pulse·· => { unsafe {
            let msg = _raw::pa_strerror(code);
            if msg.is_null() {
                write![f, "PulseAudio error {code}"]
            } else if let Ok(msg) = CStr::from_ptr(msg).to_str() {
                write![f, "PulseAudio error {code}: {msg}"]
            } else {
                write![f, "PulseAudio error {code}"]
            }
        }}
        _ => write![f, "PulseAudio error {code}"],
    },
    Self::InvalidSpec(spec) =>
        write![f, "Invalid PCM spec: {spec}"],
    Self::UnsupportedSample(sample) =>
        write![f, "PulseAudio has no format for PCM sample {sample}"],
    Self::SampleMismatch { pcm, ty } =>
        write![f, "PCM sample mismatch: buffer {pcm}, Rust type {ty}"],
    Self::SpecMismatch { buffer, stream } =>
        write![f, "PCM spec mismatch: buffer {buffer}, stream {stream}"],
    Self::IncompleteFrames =>
        f.write_str("PCM buffer does not contain complete frames"),
    Self::Unavailable =>
        f.write_str("PulseAudio native library `pulse-simple` was not found"),
}];
