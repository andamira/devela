//
//! Keeps the output open, also when its server restarts.
//

use super::{Output, SpectrumSoundQueue};
use alloc::{format, string::String};
use devela::{Duration, is};

/// How long it has to work to believe it. Some outputs take a while to fail.
const SETTLED: Duration = Duration::from_millis(500);
/// How long it waits to open it again, that is doubled each time, and until when.
const FIRST_WAIT: Duration = Duration::from_secs(1);
const LAST_WAIT: Duration = Duration::from_secs(32);

/// Plays the sound of a machine, opening its output again when it's lost.
///
/// It only insists for around a minute, and only if it had worked before.
/// Without a server there's no reason to be always looking for it.
pub(crate) struct Player {
    play: fn(SpectrumSoundQueue) -> bool,
    state: State,
}
enum State {
    Open {
        output: Output,
        /// When it was first updated. Before that, a frontend can take long to start.
        since: Option<Duration>,
        /// Whether to tell that it works, after it didn't.
        tell: bool,
        /// How long it waited, if it was opened by itself.
        waited: Option<Duration>,
    },
    Lost {
        error: String,
        /// When to open it again, and how long that is since the last time.
        next: Option<[Duration; 2]>,
    },
}

impl Player {
    /// Opens an output, or returns `None` if there isn't any in this program.
    pub(crate) fn new(play: fn(SpectrumSoundQueue) -> bool) -> Option<Self> {
        let output = Output::new();
        is! { !play(output.queue()), return None }
        let state = State::Open { output, since: None, tell: false, waited: None };
        Some(Self { play, state })
    }
    fn open(&mut self, waited: Option<Duration>) {
        let output = Output::new();
        (self.play)(output.queue());
        self.state = State::Open { output, since: None, tell: true, waited };
    }

    /// Returns the output, if it's open.
    pub(crate) fn output(&mut self) -> Option<&mut Output> {
        is![let State::Open { output, .. } = &mut self.state, Some(output), None]
    }
    /// Returns why it isn't open, and whether it will be tried again.
    pub(crate) fn error(&self) -> Option<(&str, bool)> {
        is![let State::Lost { error, next } = &self.state, Some((error, next.is_some())), None]
    }

    /// Tries it again now, if it isn't open.
    pub(crate) fn retry(&mut self) {
        is! { self.error().is_some(), self.open(None) }
    }
    /// Opens it again if it's time to do it, and returns what there is to tell.
    pub(crate) fn update(&mut self, now: Duration) -> Option<String> {
        if let State::Lost { next: Some([at, waited]), .. } = self.state
            && now >= at
        {
            self.open(Some(waited));
        }
        let State::Open { output, since, tell, waited } = &mut self.state else {
            return None;
        };
        let settled = now >= *since.get_or_insert(now) + SETTLED;
        if let Some(error) = output.failure() {
            let wait = match *waited {
                _ if settled => Some(FIRST_WAIT),
                Some(waited) => Some(waited * 2).filter(|&wait| wait <= LAST_WAIT),
                None => None,
            };
            // It's told once, not each time that it's tried.
            let message =
                is![settled || waited.is_none(), Some(format!("No sound: {error}")), None];
            self.state = State::Lost { error, next: wait.map(|wait| [now + wait, wait]) };
            return message;
        }
        is! { !(settled && *tell), return None }
        *tell = false;
        Some("The sound is back".into())
    }
    /// Returns how long it can wait to be updated, or its output to be fed.
    pub(crate) fn wait(&self, now: Duration) -> Option<Duration> {
        match &self.state {
            State::Open { output, since, tell, .. } => {
                let settled = tell.then(|| (since.unwrap_or(now) + SETTLED).saturating_sub(now));
                settled.into_iter().chain(output.feed_interval()).min()
            }
            State::Lost { next, .. } => next.map(|[at, _]| at.saturating_sub(now)),
        }
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

    const S: Duration = Duration::from_secs(1);

    #[test]
    fn opened_again() {
        /// How many times it has been opened, and since which one it works again.
        static OPENED: AtomicU32 = AtomicU32::new(0);
        static WORKS: AtomicU32 = AtomicU32::new(4);
        fn play(queue: SpectrumSoundQueue) -> bool {
            let opened = OPENED.fetch_add(1, Relaxed) + 1;
            is! { opened > 1 && opened < WORKS.load(Relaxed), queue.fail("no server") }
            true
        }
        let opened = || OPENED.load(Relaxed);
        let mut player = Player::new(play).unwrap();
        assert_eq!((player.update(S * 2), player.wait(S * 2)), (None, None));
        let lose = |player: &mut Player| player.output().unwrap().queue().fail("it left");

        // it's told once, and tried after 1, 2 and 4 seconds
        lose(&mut player);
        assert_eq!(player.update(S * 10).as_deref(), Some("No sound: it left"));
        assert_eq!((player.error(), player.wait(S * 10)), (Some(("it left", true)), Some(S)));
        assert_eq!((player.update(S * 10 + S / 2), opened()), (None, 1));
        assert_eq!((player.update(S * 11), opened()), (None, 2));
        assert_eq!((player.error(), player.wait(S * 11)), (Some(("no server", true)), Some(S * 2)));
        assert_eq!((player.update(S * 13), opened(), player.wait(S * 13)), (None, 3, Some(S * 4)));
        assert_eq!((player.update(S * 17), opened()), (None, 4));
        // it's told when it's sure
        assert!(player.output().is_some());
        assert_eq!(player.wait(S * 17), Some(SETTLED));
        assert_eq!(player.update(S * 17 + SETTLED).as_deref(), Some("The sound is back"));
        assert_eq!((player.update(S * 18), player.wait(S * 18)), (None, None));

        // it gives up in the end
        WORKS.store(u32::MAX, Relaxed);
        lose(&mut player);
        let (start, mut now) = (S * 20, S * 20);
        assert!(player.update(now).is_some());
        while let Some(wait) = player.wait(now) {
            now += wait;
            assert_eq!(player.update(now), None);
        }
        assert_eq!((now - start, opened()), (S * 63, 4 + 6));
        assert_eq!(player.error(), Some(("no server", false)));
        // and it can still be asked
        player.retry();
        assert_eq!(player.update(now).as_deref(), Some("No sound: no server"));
        assert_eq!(player.wait(now), None);
        WORKS.store(0, Relaxed);
        player.retry();
        assert_eq!((player.update(now), player.wait(now)), (None, Some(SETTLED)));
        assert_eq!(player.update(now + S).as_deref(), Some("The sound is back"));
    }
    #[test]
    fn never_there() {
        // there's no reason to insist, however long it takes to be known
        let fails = |queue: SpectrumSoundQueue| {
            queue.fail("why");
            true
        };
        let mut player = Player::new(fails).unwrap();
        assert_eq!(player.update(S).as_deref(), Some("No sound: why"));
        assert_eq!((player.wait(S), player.update(S * 100)), (None, None));
        assert!(Player::new(|_| false).is_none());
    }
}
