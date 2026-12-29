//
//! Defines [`PulseWire`].
//

use crate::{CStr, PcmSpec, PulseConfig, PulseWireError, PulseWireStream};

#[doc = crate::_tags!(audio linux namespace)]
/// PulseAudio playback without its library, also served by PipeWire.
#[doc = crate::_doc_meta!{
    location("sys/device/audio/pulse", struct PulseWire),
}]
/// It connects to the Unix socket of the server: the one of `PULSE_SERVER`,
/// or else the one of the user session. It reads the environment that the process
/// started with, and authenticates with the cookie of the user.
///
/// Compared with `Pulse`, of the feature `pulse`,
/// that uses the library:
/// - It only plays, without capture.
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
}
