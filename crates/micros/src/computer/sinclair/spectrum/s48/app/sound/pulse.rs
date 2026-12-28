//
//! The output to PulseAudio, or to PipeWire through it.
//

use super::{RATE, SpectrumSoundQueue};
use alloc::string::ToString;
use devela::{AudioChannels, PcmSample, PcmSpec, Pulse, PulseConfig};

/// Plays the samples of a queue from the thread of the library, that asks for them.
///
/// Always returns `true`: if it can't, the queue tells why.
pub(crate) fn play(queue: SpectrumSoundQueue) -> bool {
    let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Mono, RATE);
    let config = PulseConfig {
        app_name: c"ZX Spectrum 48K",
        stream_name: c"devela-spectrum",
        latency_ms: Some(30),
    };
    let (samples, errors) = (queue.clone(), queue.clone());
    let stream = Pulse::open_playback_callback(
        None,
        spec,
        config,
        move |buffer: &mut [i16]| {
            // When the machine is closed it's left silent, until it's stopped.
            samples.take(buffer);
        },
        move |error| errors.fail(error.to_string()),
    );
    match stream {
        Ok(stream) => queue.keep(stream),
        Err(error) => queue.fail(error.to_string()),
    }
    true
}
