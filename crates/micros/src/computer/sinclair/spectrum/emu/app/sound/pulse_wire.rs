//
//! The output to PulseAudio, or to PipeWire through it, without their library.
//!
//! It works without threads: the loop of the emulator feeds it.
//

use super::{RATE, SpectrumSoundQueue};
use alloc::string::ToString;
use devela::{AudioChannels, PcmSample, PcmSpec, PulseConfig, PulseWire, PulseWireError, is};

/// The milliseconds that the server keeps at first.
const LATENCY: u32 = 30;
/// How many more each time that they run out, and until when.
///
/// Without a thread, a loop that is busy drawing can be late.
const MORE: u32 = 30;
const MOST_LATENCY: u32 = 150;

/// Plays the samples of a queue, giving them to the server each time that it's fed.
///
/// Always returns `true`: if it can't, the queue tells why.
pub(crate) fn play(queue: SpectrumSoundQueue) -> bool {
    let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Mono, RATE);
    let config = PulseConfig {
        app_name: c"ZX Spectrum 48K",
        stream_name: c"devela-spectrum",
        latency_ms: Some(LATENCY),
    };
    let mut stream = match PulseWire::open_playback_with(spec, config) {
        Ok(stream) => stream,
        Err(error) => {
            queue.fail(error.to_string());
            return true;
        }
    };
    let (mut latency, mut underflows) = (LATENCY, 0);
    queue.feed_with(move |queue| {
        let mut samples = [0; 512];
        let mut feed = || -> Result<(), PulseWireError> {
            let mut frames = stream.writable_frames()?;
            if stream.underflows() != underflows {
                underflows = stream.underflows();
                if latency < MOST_LATENCY {
                    latency = (latency + MORE).min(MOST_LATENCY);
                    stream.set_latency_ms(latency)?;
                    frames = stream.writable_frames()?;
                }
            }
            while frames > 0 {
                let count = frames.min(samples.len());
                // When the machine is closed it's left silent, until it's dropped.
                queue.take(&mut samples[..count]);
                let written = stream.try_write_from(&samples[..count])?;
                is! { written == 0, break }
                frames -= written.min(frames);
            }
            Ok(())
        };
        if let Err(error) = feed() {
            queue.fail(error.to_string());
        }
    });
    true
}
