//
//! The output to PulseAudio, or to PipeWire through it.
//

use super::{RATE, queue::Queue};
use devela::{AudioChannels, AudioStreamDir, PcmSample, PcmSpec, Pulse, PulseConfig, PulseError};

/// Plays the samples of the queue until it's closed, or something fails.
pub(super) fn play(queue: &Queue) {
    if let Err(error) = try_play(queue) {
        queue.fail(error.to_string());
    }
}

fn try_play(queue: &Queue) -> Result<(), PulseError> {
    let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Mono, RATE);
    let config = PulseConfig {
        app_name: c"ZX Spectrum 48K",
        stream_name: c"devela-spectrum",
        latency_ms: Some(30),
    };
    let mut output = Pulse::open_pcm_with(None, AudioStreamDir::Playback, spec, config)?;
    // 5 ms each time
    let mut samples = [0; RATE as usize / 200];
    while queue.take(&mut samples) {
        output.write_all_from(&samples)?;
    }
    Ok(())
}
