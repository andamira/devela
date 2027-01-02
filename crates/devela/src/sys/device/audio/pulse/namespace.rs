//
//! Defines [`Pulse`].
//

#[cfg(all(ffi_pulse··, not(miri)))]
use super::{_raw, convert::latency_attr};
use crate::{AudioStreamDir, CStr, ConstInit, PcmSpec, PulseConfig, PulseError, PulsePcmHandle};

#[doc = crate::_tags!(audio linux namespace)]
/// PulseAudio operations.
#[doc = crate::_doc_meta!{
    location("sys/device/audio/pulse", struct Pulse),
    test_size_of2(Pulse = 0 align 1),
}]
/// Opening a stream connects to the server, which is chosen by the client
/// library: usually the one of the user session, or `PULSE_SERVER` if set.
///
/// Without the native library all the opening methods return
/// [`PulseError::Unavailable`].
///
/// # Example
/// ```no_run
/// # use devela::{AudioChannels, PcmSample, PcmSpec, Pulse, PulseError};
/// # fn main() -> Result<(), PulseError> {
/// let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Mono, 48_000);
/// let mut out = Pulse::open_default_playback(spec)?;
/// out.write_all_from(&[0i16; 4_800])?;
/// out.drain()?;
/// # Ok(()) }
/// ```
#[derive(Debug)]
pub struct Pulse;

impl Pulse {
    /// Returns whether the native PulseAudio library was found at build time.
    pub const fn is_available() -> bool {
        cfg!(ffi_pulse··)
    }
    /// Returns `Ok` if native PulseAudio support was compiled in.
    pub const fn require_available() -> Result<(), PulseError> {
        if Self::is_available() { Ok(()) } else { Err(PulseError::Unavailable) }
    }

    /// Opens a playback stream on the default sink.
    ///
    /// # Errors
    /// The same as [`open_pcm_with`](Self::open_pcm_with).
    pub fn open_default_playback(spec: PcmSpec) -> Result<PulsePcmHandle, PulseError> {
        Self::open_pcm_with(None, AudioStreamDir::Playback, spec, PulseConfig::INIT)
    }
    /// Opens a capture stream on the default source.
    ///
    /// # Errors
    /// The same as [`open_pcm_with`](Self::open_pcm_with).
    pub fn open_default_capture(spec: PcmSpec) -> Result<PulsePcmHandle, PulseError> {
        Self::open_pcm_with(None, AudioStreamDir::Capture, spec, PulseConfig::INIT)
    }
    /// Opens a stream on the named sink or source, according to `dir`.
    ///
    /// # Errors
    /// The same as [`open_pcm_with`](Self::open_pcm_with).
    pub fn open_pcm(
        id: &CStr,
        dir: AudioStreamDir,
        spec: PcmSpec,
    ) -> Result<PulsePcmHandle, PulseError> {
        Self::open_pcm_with(Some(id), dir, spec, PulseConfig::INIT)
    }
    /// Opens a stream with the given configuration.
    ///
    /// The `id` is the name of a sink for playback, or of a source for capture.
    /// With `None` the default one is used.
    ///
    /// The server converts between the given spec and the one of the device.
    /// Channels are expected in the order of
    /// [`AudioChannels::channels_expanded`][crate::AudioChannels::channels_expanded].
    ///
    /// # Errors
    /// Returns [`PulseError`] if the spec is invalid or its sample encoding is
    /// `i8` or `f64`, if the server or the device can not be reached,
    /// or if the native library is not available.
    pub fn open_pcm_with(
        id: Option<&CStr>,
        dir: AudioStreamDir,
        spec: PcmSpec,
        config: PulseConfig<'_>,
    ) -> Result<PulsePcmHandle, PulseError> {
        if !spec.is_valid() {
            return Err(PulseError::InvalidSpec(spec));
        }
        let Some(format) = spec.sample.to_pulse() else {
            return Err(PulseError::UnsupportedSample(spec.sample));
        };
        Self::connect(id, dir, spec, format, config)
    }

    #[cfg(all(ffi_pulse··, not(miri)))]
    fn connect(
        id: Option<&CStr>,
        dir: AudioStreamDir,
        spec: PcmSpec,
        format: _raw::pa_sample_format_t,
        config: PulseConfig<'_>,
    ) -> Result<PulsePcmHandle, PulseError> {
        let sample_spec = _raw::pa_sample_spec {
            format,
            rate: spec.sample_rate,
            channels: spec.channels.channels(),
        };
        let map = spec.channels.to_pulse_map();
        let attr = config.latency_ms.map(|ms| latency_attr(spec, ms));
        let mut code = 0;
        // SAFETY: the strings are nul-terminated, and the pointers to local values
        // are only read during the call. Null pointers select the defaults.
        let raw = unsafe {
            _raw::pa_simple_new(
                core::ptr::null(),
                config.app_name.as_ptr(),
                dir.to_pulse(),
                id.map_or(core::ptr::null(), CStr::as_ptr),
                config.stream_name.as_ptr(),
                &sample_spec,
                &map,
                attr.as_ref().map_or(core::ptr::null(), core::ptr::from_ref),
                &mut code,
            )
        };
        if raw.is_null() {
            Err(PulseError::Code(code))
        } else {
            Ok(PulsePcmHandle::from_raw(raw, spec))
        }
    }
    #[cfg(any(miri, not(ffi_pulse··)))]
    fn connect(
        _id: Option<&CStr>,
        _dir: AudioStreamDir,
        _spec: PcmSpec,
        _format: core::ffi::c_int,
        _config: PulseConfig<'_>,
    ) -> Result<PulsePcmHandle, PulseError> {
        Err(PulseError::Unavailable)
    }
}
