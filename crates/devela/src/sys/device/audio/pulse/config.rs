//
//! Defines [`PulseConfig`].
//

use crate::{CStr, ConstInit};

#[doc = crate::_tags!(audio linux)]
/// How a PulseAudio stream presents itself and buffers its frames.
#[doc = crate::_doc_meta!{
    location("sys/device/audio/pulse", struct PulseConfig),
    #[cfg(target_pointer_width = "64")]
    test_size_of(PulseConfig = 40|320),
}]
/// The names are what mixer programs show.
///
/// # Example
/// ```
/// # use devela::{ConstInit, PulseConfig};
/// let config = PulseConfig { latency_ms: Some(40), ..PulseConfig::INIT };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PulseConfig<'a> {
    /// The name of the application. It must not be empty.
    pub app_name: &'a CStr,
    /// The name of the stream. It must not be empty.
    pub stream_name: &'a CStr,
    /// The requested buffering latency in milliseconds.
    ///
    /// With `None` the server chooses, which can be as long as two seconds.
    pub latency_ms: Option<u32>,
}
impl ConstInit for PulseConfig<'_> {
    const INIT: Self = Self {
        app_name: c"devela",
        stream_name: c"audio",
        latency_ms: None,
    };
}
impl Default for PulseConfig<'_> {
    fn default() -> Self {
        Self::INIT
    }
}
