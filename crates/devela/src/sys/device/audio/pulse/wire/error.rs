//
//! Defines [`PulseWireError`].
//

use crate::{LinuxError, PcmSample, PcmSpec, impl_trait};

#[doc = crate::_tags!(audio linux error)]
/// Error of a stream through the protocol of PulseAudio.
#[doc = crate::_doc_meta!{
    location("sys/device/audio/pulse", enum PulseWireError),
    #[cfg(target_pointer_width = "32")]
    test_size_of(PulseWireError = 16|128; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(PulseWireError = 24|192; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum PulseWireError {
    /// No server could be reached.
    NoServer,
    /// The connection failed.
    Linux(LinuxError),
    /// The server closed the connection, or removed the stream.
    Closed,
    /// The server took too long to answer.
    Timeout,
    /// The server rejected a command, with one of its error codes.
    Server(u32),
    /// The server answered something unexpected.
    Protocol,
    /// A name is too long.
    NameTooLong,
    /// The requested PCM spec is invalid.
    InvalidSpec(PcmSpec),
    /// PulseAudio has no format for this PCM sample encoding.
    UnsupportedSample(PcmSample),
    /// The Rust sample type does not match the PCM sample encoding.
    SampleMismatch { pcm: PcmSample, ty: PcmSample },
    /// The samples don't make complete frames.
    IncompleteFrames,
    /// The buffer spec does not match the stream.
    SpecMismatch { buffer: PcmSpec, stream: PcmSpec },
}
impl From<LinuxError> for PulseWireError {
    fn from(error: LinuxError) -> Self {
        Self::Linux(error)
    }
}
impl_trait![fmt::Display+Error for PulseWireError |self, f| match *self {
    Self::NoServer => f.write_str("no PulseAudio server could be reached"),
    Self::Linux(error) => write![f, "PulseAudio connection: {error}"],
    Self::Closed => f.write_str("the PulseAudio server closed the stream"),
    Self::Server(1) => f.write_str("the PulseAudio server denied the access"),
    Self::Server(code) => write![f, "PulseAudio server error {code}"],
    Self::Timeout => f.write_str("the PulseAudio server took too long to answer"),
    Self::Protocol => f.write_str("unexpected answer from the PulseAudio server"),
    Self::NameTooLong => f.write_str("name too long for PulseAudio"),
    Self::InvalidSpec(spec) => write![f, "Invalid PCM spec: {spec}"],
    Self::UnsupportedSample(sample) =>
        write![f, "PulseAudio has no format for PCM sample {sample}"],
    Self::SampleMismatch { pcm, ty } =>
        write![f, "PCM sample mismatch: stream {pcm}, Rust type {ty}"],
    Self::IncompleteFrames => f.write_str("samples don't make complete frames"),
    Self::SpecMismatch { buffer, stream } =>
        write![f, "PCM spec mismatch: buffer {buffer}, stream {stream}"],
}];
