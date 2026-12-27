//
//! The queue between the machine and the output.
//

use super::{super::volume::Volume, RATE};
use devela::is;
use std::{
    collections::VecDeque,
    mem,
    string::String,
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
};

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

/// Gives samples to an output, that takes them from another thread.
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
        self.queue.0.added.notify_one();

        // While it starts it can't be known.
        let usual = self.usual.unwrap_or(target << 6);
        let usual = usual + len - (usual >> 6);
        self.usual = Some(usual);
        let missing = target - (usual >> 6);
        (missing * MOST_CHANGE / target).clamp(-MOST_CHANGE, MOST_CHANGE)
    }
    /// Returns why it has stopped working, only once.
    pub(crate) fn failure(&mut self) -> Option<String> {
        self.queue.lock().failure.take()
    }
}
impl Drop for Output {
    fn drop(&mut self) {
        // It doesn't wait for the thread, that could be waiting for a server.
        self.queue.lock().closed = true;
        self.queue.0.added.notify_one();
    }
}

#[doc = crate::_tags!(audio concurrency)]
/// The sound of a machine, for the output that plays it in another thread.
#[doc = crate::_doc_meta!{ location("computer/sinclair/spectrum", struct SpectrumSoundQueue) }]
///
/// The output [takes][Self::take] the samples at its own pace. The machine follows it,
/// changing their rate very little so that there are always as many waiting.
///
/// The samples have a single channel, at [`RATE`][Self::RATE], with the volume already applied.
/// See [`Spectrum48Frontend::play`][crate::Spectrum48Frontend::play].
#[derive(Clone)]
pub struct SpectrumSoundQueue(Arc<Shared>);

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    added: Condvar,
}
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
}
impl SpectrumSoundQueue {
    /// The samples per second.
    pub const RATE: u32 = RATE;

    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.state.lock().unwrap_or_else(PoisonError::into_inner)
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
    /// After a second of silence, waits until there's something to take.
    ///
    /// It's for the outputs that write in their own thread, that otherwise would always
    /// be playing silence.
    ///
    /// Returns `false` when the machine has been closed, and there won't be any more.
    #[must_use]
    pub fn wait(&self) -> bool {
        let mut state = self.lock();
        while !state.closed && state.samples.is_empty() && state.silence >= RATE as usize {
            state = self.0.added.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
        !state.closed
    }
    /// Tells why it can't play, for the emulator to show it. It goes on without sound.
    pub fn fail(&self, reason: impl Into<String>) {
        self.lock().failure = Some(reason.into());
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use std::vec;

    #[test]
    fn taken_samples() {
        let mut output = Output::new();
        let full = Volume::from_text("100").unwrap();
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
        output.add(&[10_000; 960], Volume::from_text("0").unwrap());
        assert!(output.queue.lock().samples.iter().skip(TARGET).is_sorted_by(|a, b| a >= b));
        output.queue.fail("why");
        assert_eq!((output.failure().as_deref(), output.failure()), (Some("why"), None));
        let queue = output.queue.clone();
        drop(output);
        assert!(!queue.take(&mut taken) && !queue.wait());
    }

    #[test]
    fn more_when_needed() {
        let (mut output, full) = (Output::new(), Volume::from_text("100").unwrap());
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
                change = output.add(&samples, Volume::from_text("100").unwrap());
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
