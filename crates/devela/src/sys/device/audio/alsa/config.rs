//
//! Defines [`AlsaConfig`].
//

use crate::ConstInit;

#[doc = crate::_tags!(audio linux)]
/// How an ALSA stream buffers its frames.
#[doc = crate::_doc_meta!{
    location("sys/device/audio/alsa", struct AlsaConfig),
    test_size_of2(AlsaConfig = 8 align 4),
}]
/// It is given to [`Alsa::open_pcm_with`][crate::Alsa::open_pcm_with],
/// and applied when the stream is configured.
///
/// # Example
/// ```
/// # use devela::AlsaConfig;
/// let config = AlsaConfig { latency_ms: Some(40) };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AlsaConfig {
    /// The requested buffering latency in milliseconds.
    ///
    /// It is the size of the stream's buffer, rounded to what the device allows.
    /// A playback stream then starts once that buffer is full, or on `drain`.
    ///
    /// With `None` the device chooses the buffer, which can be many seconds long,
    /// and playback starts with the first write.
    pub latency_ms: Option<u32>,
}
impl ConstInit for AlsaConfig {
    const INIT: Self = Self { latency_ms: None };
}
impl Default for AlsaConfig {
    fn default() -> Self {
        Self::INIT
    }
}
