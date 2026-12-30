//
//! Defines [`Spectrum48Host`].
//

use crate::SpectrumSound;
use crate::{ComputerSpectrum48 as S, SpectrumColor, SpectrumKeyboard, Z80Unsupported, is};
use crate::{Spectrum48Border, Spectrum48BorderFrame, Spectrum48Machine, Spectrum48Picture};
use crate::{SpectrumSnapshot, SpectrumSnapshotError};
use devela::{Duration, Key, RunClock};

/// The nanoseconds of a frame.
const FRAME_NS: u64 = S::FRAME_TSTATES as u64 * 1_000_000_000 / S::CPU_HZ as u64;

#[doc = crate::_tags!(hw runtime)]
/// Runs a [`Spectrum48Machine`] in real time, apart from how it's presented.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", struct Spectrum48Host),
    #[cfg(target_pointer_width = "32")]
    test_size_of(Spectrum48Host<'_> = 153168|1225344; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(Spectrum48Host<'_> = 153224|1225792; niche Option),
}]
/// It does everything that a frontend needs except talking to the platform:
/// it knows how many frames to run, which keys are held, and what the picture is.
/// It doesn't allocate, read the time or do any I/O.
///
/// In each turn of its loop a frontend:
/// 1. calls [`advance`][Self::advance] with the time elapsed since the last turn;
/// 2. calls [`refresh`][Self::refresh], and presents the [`picture`][Self::picture] if it changed;
/// 3. waits for events, no longer than [`wait`][Self::wait],
///    and gives the keys to the [`keyboard`][Self::keyboard].
///
/// # Example
/// ```
/// use devela::Duration;
/// use devela_micros::{Spectrum48Host, Spectrum48Machine};
///
/// let (mut rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
/// rom[..6].copy_from_slice(&[0x3E, 2, 0xD3, 0xFE, 0x18, 0xFE]); // a red border, forever
/// let mut host = Spectrum48Host::new(Spectrum48Machine::boot(&rom, &mut ram));
///
/// assert_eq!(host.advance(Duration::from_millis(50)).unwrap(), 2); // frames
/// assert!(host.refresh());
/// assert_eq!(host.picture().index_at(-1, 0), Some(2));
/// ```
pub struct Spectrum48Host<'a> {
    /// The machine.
    pub machine: Spectrum48Machine<'a>,
    /// The keyboard of the machine, as seen from the host.
    pub keyboard: SpectrumKeyboard,
    /// The sound of the machine, if it's wanted. There isn't any while it's accelerated.
    ///
    /// It has to be read each time that the machine advances.
    pub sound: Option<SpectrumSound>,
    border: Spectrum48Border,
    picture: Spectrum48Picture,
    clock: RunClock,
    frames: u32,
    turbo: bool,
    /// The program counter and stack pointer where it stops.
    exit: Option<(u16, u16)>,
    stopped: bool,
}

impl<'a> Spectrum48Host<'a> {
    /// The duration of a frame.
    pub const FRAME: Duration = Duration::from_nanos(FRAME_NS);

    /// The frames to run together while a tape is accelerated.
    const TURBO_FRAMES: u32 = 4;
    /// The frames that it can be late and catch up, by default.
    const LATE_FRAMES: u32 = 4;

    /// Creates a host for the machine, without running it.
    #[must_use]
    pub fn new(machine: Spectrum48Machine<'a>) -> Self {
        let border = Spectrum48Border::new(machine.bus.ula.border());
        Self {
            machine,
            keyboard: SpectrumKeyboard::new(),
            sound: None,
            border,
            picture: Spectrum48Picture::new(),
            clock: RunClock::new(FRAME_NS).unwrap().with_max_steps(Self::LATE_FRAMES),
            frames: 0,
            turbo: false,
            exit: None,
            stopped: false,
        }
    }
    /// Stops the machine when it reaches the program counter `pc` with the stack in `sp`.
    ///
    /// Useful to know when a program returns.
    #[must_use]
    pub const fn with_exit(mut self, pc: u16, sp: u16) -> Self {
        self.exit = Some((pc, sp));
        self
    }
    /// Sets how many frames it can be late and catch up. Beyond that the machine slows down.
    #[must_use]
    pub const fn with_late_frames(mut self, frames: u32) -> Self {
        self.clock.set_max_steps(frames);
        self
    }
    /// Sets whether to run at full speed while the tape plays.
    #[must_use]
    pub const fn with_tape_turbo(mut self, turbo: bool) -> Self {
        self.turbo = turbo;
        self
    }

    /// Returns how many frames have run.
    #[must_use]
    pub const fn frames(&self) -> u32 {
        self.frames
    }
    /// Returns whether the machine has reached its exit.
    #[must_use]
    pub const fn is_stopped(&self) -> bool {
        self.stopped
    }
    /// Returns whether it runs at full speed while the tape plays.
    ///
    /// See also [`is_accelerated`][Self::is_accelerated].
    #[must_use]
    pub const fn is_tape_turbo(&self) -> bool {
        self.turbo
    }
    /// Returns whether it's running at full speed because of the tape.
    ///
    /// In that case it's better to present one picture each [`FRAME`][Self::FRAME] at most.
    #[must_use]
    pub fn is_accelerated(&self) -> bool {
        self.turbo
            && !self.stopped
            && self.machine.bus.tape.as_ref().is_some_and(|tape| tape.is_playing())
    }

    /// Runs the frames that fit in the `elapsed` time, returning how many.
    ///
    /// # Errors
    /// Returns an error if the machine finds an unsupported instruction.
    pub fn advance(&mut self, elapsed: Duration) -> Result<u32, Z80Unsupported> {
        let mut pending = self.clock.advance(u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX));
        if self.is_accelerated() {
            // Its time isn't owed later: when the tape stops the next frame is paced again.
            self.clock.reset();
            pending = Self::TURBO_FRAMES;
        }
        let mut done = 0;
        while done < pending && !self.stopped {
            self.frame()?;
            done += 1;
        }
        Ok(done)
    }

    /// Runs a frame, or until the exit.
    fn frame(&mut self) -> Result<(), Z80Unsupported> {
        self.machine.bus.keys = self.keyboard.keys();
        self.machine.bus.kempston = self.keyboard.kempston();
        let accelerated = self.is_accelerated();
        loop {
            let (phase, level) = (self.machine.phase(), self.machine.bus.sound_level());
            let end = self.machine.step_with_border(&mut self.border)?;
            if let Some(sound) = self.sound.as_mut().filter(|_| !accelerated) {
                let now = self.machine.phase() + is![end, S::FRAME_TSTATES, 0];
                sound.add(level, now - phase);
            }
            if self.exit == Some((self.machine.cpu.pc, self.machine.cpu.sp)) {
                self.stopped = true;
            }
            is! { end || self.stopped, break }
        }
        self.frames = self.frames.wrapping_add(1);
        self.keyboard.tick();
        Ok(())
    }

    /// Returns how long to wait until the next frame, or `None` if the machine has stopped.
    ///
    /// It's never less than a millisecond, to always leave some time for the events.
    #[must_use]
    pub fn wait(&self) -> Option<Duration> {
        const LEAST: Duration = Duration::from_millis(1);
        is! { self.stopped, return None }
        is! { self.is_accelerated(), return Some(LEAST) }
        Some(Duration::from_nanos(FRAME_NS - self.clock.remainder().min(FRAME_NS)).max(LEAST))
    }

    /// Draws the picture again, returning whether it changed.
    pub fn refresh(&mut self) -> bool {
        let (bus, flash) = (&self.machine.bus, self.frames & 16 != 0);
        if self.stopped {
            let border = Spectrum48BorderFrame::new(bus.ula.border());
            return self.picture.draw(bus.screen(), &border, flash);
        }
        self.picture.draw(bus.screen(), self.border.completed(), flash)
    }
    /// Returns the last picture drawn.
    #[must_use]
    pub const fn picture(&self) -> &Spectrum48Picture {
        &self.picture
    }

    /// Turns the machine off and on. The tape stays as it is.
    ///
    /// It forgets the exit, that only makes sense for the program that was running.
    pub fn reset(&mut self) {
        self.machine.reset();
        self.restart();
    }
    /// Restores the state of the machine from a snapshot. The tape stays as it is.
    ///
    /// It also forgets the exit.
    ///
    /// # Errors
    /// Returns an error, leaving the machine as it was, if the snapshot can't be used.
    pub fn load_snapshot(
        &mut self,
        format: SpectrumSnapshot,
        data: &[u8],
    ) -> Result<(), SpectrumSnapshotError> {
        self.machine.load_snapshot(format, data)?;
        self.restart();
        Ok(())
    }
    /// Starts to run the machine from its current state.
    fn restart(&mut self) {
        self.keyboard.release_all();
        self.clock.reset();
        self.border = Spectrum48Border::new(self.machine.bus.ula.border());
        (self.exit, self.stopped) = (None, false);
    }

    /// Turns the machine off and on, and loads the tape from its beginning.
    ///
    /// It doesn't return until the command to load it is entered.
    /// Then the tape plays, unless it waits for the machine to read it.
    ///
    /// # Errors
    /// Returns an error if the machine finds an unsupported instruction.
    pub fn load_tape(&mut self) -> Result<(), Z80Unsupported> {
        self.reset();
        let mut auto = true;
        if let Some(tape) = &mut self.machine.bus.tape {
            auto = tape.is_auto_play();
            tape.rewind();
            tape.set_auto_play(auto);
        }
        self.machine.type_load()?;
        self.border = Spectrum48Border::new(self.machine.bus.ula.border());
        if let Some(tape) = &mut self.machine.bus.tape {
            is! { !auto, tape.play() }
        }
        Ok(())
    }

    /// Controls the tape with the function keys, returning a message for the user.
    ///
    /// F5 plays or pauses, F6 rewinds, F7 changes the automatic play and F8 the turbo.
    /// Returns `None`, without doing anything, with any other key or without a tape.
    pub fn tape_key(&mut self, key: Key) -> Option<&'static str> {
        let tape = self.machine.bus.tape.as_mut()?;
        Some(match key {
            Key::Fn(5) if tape.is_playing() => {
                tape.pause();
                "Tape paused (manual)"
            }
            Key::Fn(5) => {
                tape.play();
                is![tape.is_finished(), "End of tape", "Tape playing (manual)"]
            }
            Key::Fn(6) => {
                tape.rewind();
                "Tape rewound (manual)"
            }
            Key::Fn(7) => {
                tape.set_auto_play(!tape.is_auto_play());
                is![tape.is_auto_play(), "Tape auto on", "Tape auto off"]
            }
            Key::Fn(8) => {
                self.turbo = !self.turbo;
                self.clock.reset();
                is![self.turbo, "Tape turbo on", "Tape turbo off"]
            }
            _ => return None,
        })
    }

    /// Returns the current color of the border.
    #[must_use]
    pub const fn border(&self) -> SpectrumColor {
        self.machine.bus.ula.border()
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use crate::{SpectrumKey as K, SpectrumTape};
    use devela::EventKey;

    #[test]
    fn pace_keys_and_exit() {
        let (rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
        let mut machine = Spectrum48Machine::boot(&rom, &mut ram);
        // HALT forever, without interrupts
        machine.bus.ram[0x4000] = 0x76;
        (machine.cpu.pc, machine.cpu.sp) = (0x8000, 0x9000);
        let mut host = Spectrum48Host::new(machine);
        assert_eq!(Spectrum48Host::FRAME, Duration::from_nanos(19_968_000));

        host.keyboard.tap(EventKey::press(Key::Char('a')));
        assert_eq!(host.advance(Duration::from_millis(10)), Ok(0));
        assert_eq!(host.wait(), Some(Duration::from_nanos(9_968_000)));
        assert_eq!(host.advance(Duration::from_millis(10)), Ok(1));
        assert_eq!(host.machine.bus.keys, crate::SpectrumKeys::NONE.with(K::A));
        // late, up to a limit
        assert_eq!(host.advance(Duration::from_millis(41)), Ok(2));
        host.sound = SpectrumSound::new(48_000);
        assert_eq!(host.advance(Duration::from_secs(9)), Ok(4));
        assert_eq!(host.frames(), 7);
        assert_eq!(host.sound.as_ref().unwrap().len(), 4 * 69_888 * 48 / 3500);

        // the tape at full speed, in any time
        host.machine.bus.tape = Some(SpectrumTape::new(&[2, 0, 0, 0]).unwrap());
        assert_eq!(host.tape_key(Key::Fn(8)), Some("Tape turbo on"));
        assert!(!host.is_accelerated());
        assert_eq!(host.tape_key(Key::Fn(5)), Some("Tape playing (manual)"));
        assert_eq!(host.advance(Duration::ZERO), Ok(4));
        assert_eq!(host.sound.as_ref().unwrap().len(), 4 * 69_888 * 48 / 3500); // silent
        assert_eq!(host.wait(), Some(Duration::from_millis(1)));
        assert_eq!(host.tape_key(Key::Fn(5)), Some("Tape paused (manual)"));
        assert_eq!(host.advance(Duration::ZERO), Ok(0));
        assert_eq!(host.tape_key(Key::Fn(1)), None);

        // it stops when it gets there, even in the middle of a frame
        let (rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
        let machine = Spectrum48Machine::boot(&rom, &mut ram);
        let sp = machine.cpu.sp;
        let mut host = Spectrum48Host::new(machine).with_exit(9, sp);
        assert_eq!(host.advance(Duration::from_millis(60)), Ok(1));
        assert_eq!((host.machine.cpu.pc, host.is_stopped(), host.wait()), (9, true, None));
        assert_eq!(host.advance(Duration::from_millis(60)), Ok(0));
        assert_eq!(host.border(), SpectrumColor::Black);
        // and forgets it when it starts again
        host.reset();
        assert_eq!((host.machine.cpu.pc, host.is_stopped()), (0, false));
        assert_eq!(host.advance(Duration::from_millis(20)), Ok(1));
        // the tape plays from the beginning, once its command is entered
        for auto in [true, false] {
            let mut tape = SpectrumTape::new(&[2, 0, 0, 0]).unwrap();
            tape.play();
            tape.advance(100);
            is! { auto, tape.set_auto_play(true) }
            host.machine.bus.tape = Some(tape);
            host.load_tape().unwrap();
            let tape = host.machine.bus.tape.as_ref().unwrap();
            assert_eq!((tape.is_auto_play(), tape.is_playing()), (auto, !auto));
            assert_eq!(tape.position(), Duration::ZERO);
        }
    }
}
