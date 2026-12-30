//
//! The queue between the machine and the output.
//

use super::{super::volume::Volume, RATE};
use alloc::{boxed::Box, collections::VecDeque, string::String, sync::Arc};
use core::{mem, ops::DerefMut};
use devela::{Duration, SpinLock, is};

/// The milliseconds of a number of samples.
const MS: usize = RATE as usize / 1000;
/// The samples that should be waiting at first. The machine runs in steps of 20 ms.
const TARGET: usize = 50 * MS;
/// How many more there should be each time that they aren't enough, and until when.
///
/// The machine can be late because of the drawing, and more so in a slow terminal.
const MORE: usize = 20 * MS;
const MOST_TARGET: usize = 150 * MS;
/// The most samples that can wait over the ones that should.
const EXCESS: usize = 100 * MS;

/// How often an output that doesn't run by itself has to be fed.
const FEED: Duration = Duration::from_millis(10);

/// What gives the samples of a queue to a device, each time that it's called.
type Feeder = Box<dyn FnMut(&SpectrumSoundQueue) + Send>;

/// Gives samples to an output.
pub(crate) struct Output {
    queue: SpectrumSoundQueue,
    /// The gain of the last sample. It changes little by little.
    gain: Option<i32>,
    /// How many samples there usually are, over 2^6.
    usual: Option<i32>,
}
impl Output {
    pub(crate) fn new() -> Self {
        Self {
            queue: SpectrumSoundQueue(Arc::default()),
            gain: None,
            usual: None,
        }
    }
    /// Returns the queue, for who plays it.
    pub(crate) fn queue(&self) -> SpectrumSoundQueue {
        self.queue.clone()
    }

    /// Adds some samples with a volume.
    ///
    /// Returns how much to change their rate, in parts per million, to have always
    /// as many waiting. The clocks of the machine and of the output aren't equal.
    pub(crate) fn add(&mut self, samples: &[i16], volume: Volume) -> i32 {
        /// As little as not to be heard.
        const MOST_CHANGE: i32 = 2_000;
        let end = volume.gain();
        let mut gain = self.gain.unwrap_or(end);
        let mut state = self.queue.lock();
        for &sample in samples {
            gain += (end - gain).clamp(-32, 32);
            state.samples.push_back(Volume::scale(sample, gain));
        }
        self.gain = Some(gain);
        // If they had finished but it was only for a moment, more are needed.
        if mem::take(&mut state.finished) && state.silence < 200 * MS {
            state.more = (state.more + MORE).min(MOST_TARGET - TARGET);
            self.usual = None;
        }
        let target = TARGET + state.more;
        let len = state.samples.len();
        is! { len > target + EXCESS, { state.samples.drain(..len - target); } }
        let (len, target) = (state.samples.len() as i32, target as i32);
        is! { !state.playing, self.usual = None }
        drop(state);

        // While it starts it can't be known.
        let usual = self.usual.unwrap_or(target << 6);
        let usual = usual + len - (usual >> 6);
        self.usual = Some(usual);
        let missing = target - (usual >> 6);
        (missing * MOST_CHANGE / target).clamp(-MOST_CHANGE, MOST_CHANGE)
    }
    /// Feeds the output, if it doesn't run by itself.
    ///
    /// Returns how long it can wait to be fed again, if it has to.
    pub(crate) fn feed(&mut self) -> Option<Duration> {
        // It's called without the lock, that it needs to take the samples.
        let mut feeder = self.queue.lock().feeder.take()?;
        feeder(&self.queue);
        self.queue.lock().feeder = Some(feeder);
        Some(FEED)
    }
    /// Returns how often it has to be fed, if it has to.
    pub(crate) fn feed_interval(&self) -> Option<Duration> {
        self.queue.lock().feeder.as_ref().map(|_| FEED)
    }
    /// Returns why it has stopped working, only once.
    pub(crate) fn failure(&mut self) -> Option<String> {
        self.queue.lock().failure.take()
    }
}
impl Drop for Output {
    fn drop(&mut self) {
        let mut state = self.queue.lock();
        state.closed = true;
        let output = state.output.take();
        let feeder = state.feeder.take();
        drop(state);
        drop(feeder);
        // Stopping it waits for its thread, that can be waiting for the lock.
        drop(output);
    }
}

#[doc = crate::_tags!(audio concurrency)]
/// The sound of a machine, for the output that plays it.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", struct SpectrumSoundQueue),
    #[cfg(target_pointer_width = "32")]
    test_size_of(SpectrumSoundQueue = 4|32; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(SpectrumSoundQueue = 8|64; niche Option),
}]
/// The output [takes][Self::take] the samples at its own pace. The machine follows it,
/// changing their rate very little so that there are always as many waiting.
///
/// The samples have a single channel, at [`RATE`][Self::RATE], with the volume already applied.
/// See [`Spectrum48Frontend::play`][crate::Spectrum48Frontend::play].
#[derive(Clone)]
pub struct SpectrumSoundQueue(Arc<SpinLock<State>>);

#[derive(Default)]
struct State {
    samples: VecDeque<i16>,
    /// How many should be waiting, over [`TARGET`].
    more: usize,
    /// Whether there have been enough samples to start.
    playing: bool,
    /// Whether they have finished since the last time that some were added.
    finished: bool,
    /// The last sample taken.
    last: i16,
    /// How many samples of silence have been taken together.
    silence: usize,
    closed: bool,
    failure: Option<String>,
    /// What plays it, to be stopped when the machine is closed.
    output: Option<Box<dyn Send>>,
    /// What plays it from the loop of the emulator.
    feeder: Option<Feeder>,
}
impl SpectrumSoundQueue {
    /// The samples per second.
    pub const RATE: u32 = RATE;

    fn lock(&self) -> impl DerefMut<Target = State> {
        self.0.lock()
    }
    /// Keeps an output that plays by itself, until the machine is closed or it fails.
    pub fn keep(&self, output: impl Send + 'static) {
        self.lock().output = Some(Box::new(output));
    }
    /// Keeps an output that has to be fed from the loop of the emulator,
    /// until the machine is closed.
    #[allow(dead_code, reason = "only some outputs, and the tests")]
    pub(super) fn feed_with(&self, feeder: impl FnMut(&Self) + Send + 'static) {
        self.lock().feeder = Some(Box::new(feeder));
    }
    /// Takes as many samples as asked for. When there aren't enough the rest is silence.
    ///
    /// It never waits, so it can be used by an output that asks for them when it needs them.
    ///
    /// Returns `false` when the machine has been closed, and there won't be any more.
    pub fn take(&self, samples: &mut [i16]) -> bool {
        let mut state = self.lock();
        state.playing |= state.samples.len() >= TARGET + state.more;
        for sample in samples {
            let next = is![state.playing, state.samples.pop_front(), None];
            match next {
                Some(next) => (state.last, state.silence) = (next, 0),
                None => {
                    // Without a sudden end, that would be heard.
                    state.last -= state.last / 32 + state.last.signum();
                    state.silence += 1;
                    state.finished |= mem::take(&mut state.playing);
                }
            }
            *sample = state.last;
        }
        !state.closed
    }
    /// Tells why it can't play, for the emulator to show it.
    ///
    /// It goes on without sound. If it had been playing, it will be asked again to do it
    /// for around a minute, with another queue.
    pub fn fail(&self, reason: impl Into<String>) {
        self.lock().failure = Some(reason.into());
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use alloc::vec;

    #[test]
    fn taken_samples() {
        let mut output = Output::new();
        let full = Volume::from_text("0").unwrap();
        let mut taken = [7; 480];
        // it waits to have enough
        output.add(&[1000; 960], full);
        assert!(output.queue.take(&mut taken) && taken == [0; 480]);
        output.add(&[1000; 1440], full);
        for _ in 0..5 {
            assert!(output.queue.take(&mut taken) && taken == [1000; 480]);
        }
        // and ends softly
        assert!(output.queue.take(&mut taken));
        assert!(taken.is_sorted_by(|a, b| a >= b) && taken[0] > 960 && taken[479] == 0);
        // too many are forgotten
        output.queue.lock().silence = RATE as usize;
        output.add(&[500; TARGET + EXCESS + 1], full);
        assert_eq!(output.queue.lock().samples.len(), TARGET);
        // the volume changes little by little
        output.add(&[10_000; 960], Volume::from_text("mute").unwrap());
        assert!(output.queue.lock().samples.iter().skip(TARGET).is_sorted_by(|a, b| a >= b));
        output.queue.fail("why");
        assert_eq!((output.failure().as_deref(), output.failure()), (Some("why"), None));
        let queue = output.queue.clone();
        drop(output);
        assert!(!queue.take(&mut taken));
    }

    #[test]
    fn more_when_needed() {
        let (mut output, full) = (Output::new(), Volume::from_text("0").unwrap());
        let mut taken = [0; TARGET + 10];
        for i in 1..9 {
            // it finishes for a moment, and then there are more waiting
            let target = output.queue.lock().more + TARGET;
            output.add(&vec![1; target], full);
            while output.queue.lock().samples.len() > 0 {
                output.queue.take(&mut taken);
            }
            output.add(&[1; 10], full);
            assert_eq!(output.queue.lock().more, (i * MORE).min(MOST_TARGET - TARGET));
            output.queue.lock().samples.clear();
        }
        // but not when it stops
        let mut output = Output::new();
        output.add(&[1; TARGET], full);
        (0..10).for_each(|_| assert!(output.queue.take(&mut taken)));
        output.add(&[1; 10], full);
        assert_eq!(output.queue.lock().more, 0);
    }

    #[test]
    fn fed_from_the_loop() {
        let mut output = Output::new();
        assert_eq!((output.feed(), output.feed_interval()), (None, None));
        let count = Arc::new(SpinLock::new(0));
        let fed = count.clone();
        // it can take samples while it's being fed
        output.queue().feed_with(move |queue| {
            assert!(queue.take(&mut [0; 8]));
            *fed.lock() += 1;
        });
        assert_eq!((output.feed_interval(), output.feed()), (Some(FEED), Some(FEED)));
        assert_eq!(output.feed(), Some(FEED));
        assert_eq!(*count.lock(), 2);
        drop(output);
        // and it's gone with the machine
        assert_eq!(Arc::strong_count(&count), 1);
    }

    #[test]
    fn different_clocks() {
        // the output takes 0.05% more or less than what the machine gives
        for drift in [-500, 0, 500] {
            let mut output = Output::new();
            let (mut made, mut played, mut change) = (0.0, 0.0, 0);
            let mut taken = [0; 240];
            for frame in 0..50 * 180 {
                made += 960.0 * (1.0 + f64::from(change) / 1e6);
                let samples = vec![1; made as usize];
                made -= samples.len() as f64;
                change = output.add(&samples, Volume::from_text("0").unwrap());
                played += 960.0 * (1.0 + f64::from(drift) / 1e6);
                while played >= 240.0 {
                    output.queue.take(&mut taken);
                    played -= 240.0;
                }
                if frame > 50 * 120 {
                    let state = output.queue.lock();
                    assert!(state.playing && state.silence == 0, "{drift} {frame}");
                    // there's always enough for the next two times
                    assert!((480..=TARGET).contains(&state.samples.len()));
                    assert!((change - drift).abs() < 150, "{drift} {change}");
                }
            }
        }
    }
}
