//
//! Defines [`PulseWire`].
//

use crate::{CStr, PcmSpec, PulseConfig, PulseWireCapture, PulseWireError, PulseWireStream};

#[doc = crate::_tags!(audio linux namespace)]
/// PulseAudio playback and capture without its library, also served by PipeWire.
#[doc = crate::_doc_meta!{
    location("sys/device/audio/pulse", struct PulseWire),
    test_size_of2(PulseWire = 0 align 1),
}]
/// It connects to the Unix socket of the server: the one of `PULSE_SERVER`,
/// or else the one of the user session. It reads the environment that the process
/// started with, and authenticates with the cookie of the user.
///
/// Compared with `Pulse`, of the feature `pulse`,
/// that uses the library:
/// - It can't start a server, nor reach one over the network.
/// - The samples are copied through the socket, without shared memory.
///
/// # Example
/// ```no_run
/// # use devela::{AudioChannels, PcmSample, PcmSpec, PulseWire, PulseWireError};
/// # fn main() -> Result<(), PulseWireError> {
/// let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Mono, 48_000);
/// let mut out = PulseWire::open_default_playback(spec)?;
/// out.write_from(&[0i16; 4_800])?;
/// out.drain()?;
///
/// let mut input = PulseWire::open_default_capture(spec)?;
/// let mut samples = [0i16; 4_800];
/// input.read_into(&mut samples)?;
/// # Ok(()) }
/// ```
#[derive(Debug)]
pub struct PulseWire;

impl PulseWire {
    /// Opens a playback stream on the default sink.
    ///
    /// # Errors
    /// The same as [`open_playback_with`](Self::open_playback_with).
    pub fn open_default_playback(spec: PcmSpec) -> Result<PulseWireStream, PulseWireError> {
        PulseWireStream::open(None, spec, crate::ConstInit::INIT)
    }
    /// Opens a playback stream on the default sink, with the given names and latency.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if the spec is invalid or unsupported,
    /// if there's no server, or if it rejects the stream.
    pub fn open_playback_with(
        spec: PcmSpec,
        config: PulseConfig,
    ) -> Result<PulseWireStream, PulseWireError> {
        PulseWireStream::open(None, spec, config)
    }
    /// Opens a playback stream on the named sink, with the given configuration.
    ///
    /// The names are the identifiers of
    /// [`for_each_pcm_device`](Self::for_each_pcm_device).
    ///
    /// # Errors
    /// The same as [`open_playback_with`](Self::open_playback_with).
    pub fn open_playback_on(
        sink: &CStr,
        spec: PcmSpec,
        config: PulseConfig,
    ) -> Result<PulseWireStream, PulseWireError> {
        PulseWireStream::open(Some(sink), spec, config)
    }

    /// Opens a capture stream on the default source.
    ///
    /// # Errors
    /// The same as [`open_capture_with`](Self::open_capture_with).
    pub fn open_default_capture(spec: PcmSpec) -> Result<PulseWireCapture, PulseWireError> {
        PulseWireCapture::open(None, spec, crate::ConstInit::INIT)
    }
    /// Opens a capture stream on the default source, with the given names and latency.
    ///
    /// The latency is how long the server gathers samples before sending them,
    /// which is 20 milliseconds if the configuration doesn't say.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if the spec is invalid or unsupported,
    /// if there's no server, or if it rejects the stream.
    pub fn open_capture_with(
        spec: PcmSpec,
        config: PulseConfig,
    ) -> Result<PulseWireCapture, PulseWireError> {
        PulseWireCapture::open(None, spec, config)
    }
    /// Opens a capture stream on the named source, with the given configuration.
    ///
    /// The names are the identifiers of
    /// [`for_each_pcm_device`](Self::for_each_pcm_device).
    /// What is played on a sink can be recorded from its monitor source.
    ///
    /// # Errors
    /// The same as [`open_capture_with`](Self::open_capture_with).
    pub fn open_capture_on(
        source: &CStr,
        spec: PcmSpec,
        config: PulseConfig,
    ) -> Result<PulseWireCapture, PulseWireError> {
        PulseWireCapture::open(Some(source), spec, config)
    }
}
