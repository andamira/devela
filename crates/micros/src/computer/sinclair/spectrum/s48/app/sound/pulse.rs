//
//! The output to PulseAudio, or to PipeWire through it.
//

use super::{RATE, SpectrumSoundQueue};
use devela::{AudioChannels, AudioStreamDir, PcmSample, PcmSpec, Pulse, PulseConfig, PulseError};
use std::{string::ToString, thread};

/// Plays the samples of a queue in another thread, without waiting to know if it works.
///
/// Returns whether it has been possible to start it.
pub(crate) fn spawn(queue: SpectrumSoundQueue) -> bool {
    let run = move || {
        if let Err(error) = play(&queue) {
            queue.fail(error.to_string());
        }
    };
    thread::Builder::new().name("sound".into()).spawn(run).is_ok()
}

/// Plays until the queue is closed, or something fails.
fn play(queue: &SpectrumSoundQueue) -> Result<(), PulseError> {
    let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Mono, RATE);
    let config = PulseConfig {
        app_name: c"ZX Spectrum 48K",
        stream_name: c"devela-spectrum",
        latency_ms: Some(30),
    };
    let mut output = Pulse::open_pcm_with(None, AudioStreamDir::Playback, spec, config)?;
    // 5 ms each time
    let mut samples = [0; RATE as usize / 200];
    while queue.wait() {
        queue.take(&mut samples);
        output.write_all_from(&samples)?;
    }
    Ok(())
}
