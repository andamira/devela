//
//! ZX Spectrum 48K emulator, in the terminal with Crossterm.
//!
//! It's the same as `devela-spectrum-tui`, also outside Linux. See its
//! [documentation](../../../micros/src/bin/spectrum/README.md).
//!
//! `cargo run --release -p devela_extend --features spectrum_crossterm,spectrum_roms,cpal`
//

use devela::TermBackend;
use devela_extend::TermCrossterm;
use devela_micros::{
    Spectrum48App, Spectrum48Frontend, Spectrum48Option, Spectrum48Session, Spectrum48Term,
};

fn main() -> std::process::ExitCode {
    let front = Front {
        term: Spectrum48Term::new(TermCrossterm::open),
        #[cfg(feature = "cpal")]
        stream: None,
    };
    Spectrum48App::run(env!("CARGO_BIN_NAME"), front).into()
}

type Term = Spectrum48Term<TermCrossterm>;

struct Front {
    term: Term,
    /// It plays until it's dropped.
    #[cfg(feature = "cpal")]
    stream: Option<devela_extend::CpalStream>,
}
impl Spectrum48Frontend for Front {
    const PLACE: &str = Term::PLACE;
    const OPTIONS: &[Spectrum48Option] = Term::OPTIONS;
    const LATE_FRAMES: u32 = Term::LATE_FRAMES;

    fn option(&mut self, name: &str, value: &str) -> Result<(), String> {
        self.term.option(name, value)
    }
    #[cfg(feature = "cpal")]
    fn play(&mut self, queue: devela_micros::SpectrumSoundQueue) -> bool {
        match sound::play(&queue) {
            Ok(stream) => self.stream = Some(stream),
            Err(error) => queue.fail(error.to_string()),
        }
        true
    }
    fn run(&mut self, session: Spectrum48Session<'_>) -> Result<(), String> {
        self.term.run(session)
    }
}

#[cfg(feature = "cpal")]
mod sound {
    use devela::IoResult;
    use devela_extend::{CpalHost, CpalStream};
    use devela_micros::SpectrumSoundQueue;

    /// Plays the samples of the queue in the first host that works.
    pub(super) fn play(queue: &SpectrumSoundQueue) -> IoResult<CpalStream> {
        // The default one can be ALSA, that isn't what is used when there's a server.
        let servers = ["pipewire", "pulseaudio"].map(CpalHost::named);
        for host in servers.into_iter().flatten() {
            if let Ok(stream) = play_in(&host, queue) {
                return Ok(stream);
            }
        }
        play_in(&CpalHost::open(), queue)
    }
    fn play_in(host: &CpalHost, queue: &SpectrumSoundQueue) -> IoResult<CpalStream> {
        // 10 ms, or whatever it has
        const PERIOD: u32 = SpectrumSoundQueue::RATE / 100;
        open(host, Some(PERIOD), queue.clone()).or_else(|_| open(host, None, queue.clone()))
    }
    fn open(
        host: &CpalHost,
        period: Option<u32>,
        queue: SpectrumSoundQueue,
    ) -> IoResult<CpalStream> {
        let (errors, mut rate) = (queue.clone(), Rate::default());
        let stream = host.output_with(
            period,
            move |mut buf| {
                let step = SpectrumSoundQueue::RATE as f32 / buf.sample_rate() as f32;
                let channels = buf.channel_count();
                for frame in buf.data_mut().chunks_exact_mut(channels) {
                    let next = || {
                        let mut sample = [0];
                        queue.take(&mut sample);
                        f32::from(sample[0]) / 32_768.0
                    };
                    frame.fill(rate.next(step, next));
                }
            },
            move |error| errors.fail(error.to_string()),
        )?;
        stream.play()?;
        Ok(stream)
    }

    /// Changes the rate of the samples to the one of the device, with straight lines.
    #[derive(Default)]
    struct Rate {
        /// The samples before and after the current moment.
        around: [f32; 2],
        /// Where it is between them.
        at: f32,
    }
    impl Rate {
        /// Returns the next sample, `step` samples of the source later.
        fn next(&mut self, step: f32, mut source: impl FnMut() -> f32) -> f32 {
            self.at += step;
            while self.at >= 1.0 {
                self.at -= 1.0;
                self.around = [self.around[1], source()];
            }
            self.around[0] + (self.around[1] - self.around[0]) * self.at
        }
    }

    #[cfg(test)]
    #[test]
    fn rates() {
        // the same rate doesn't change anything, only delays a sample
        let (mut rate, mut n) = (Rate::default(), 0.0);
        let mut count = || {
            n += 1.0;
            n
        };
        let same: Vec<_> = (0..5).map(|_| rate.next(1.0, &mut count)).collect();
        assert_eq!(same, [0.0, 1.0, 2.0, 3.0, 4.0]);
        // and others follow the same line
        for (step, frames) in [(0.5, 100), (48_000.0 / 44_100.0, 100), (2.0, 100)] {
            let (mut rate, mut n) = (Rate::default(), 0.0);
            let mut count = || {
                n += 1.0;
                n
            };
            for i in 1..=frames {
                let expected = (i as f32 * step - 1.0).max(0.0);
                assert!((rate.next(step, &mut count) - expected).abs() < 0.01, "{step} {i}");
            }
        }
    }
}
