//
//! ZX Spectrum 48K emulator, in a window with SDL3.
//!
//! It's the same as `devela-spectrum-x11`, also outside Linux, and with gamepads. See its
//! [documentation](../../../micros/src/bin/spectrum/README.md).
//!
//! `cargo run --release -p devela_extend --features emu_sdl3,emu_roms`
//

use devela::{Duration, Event, RasterByteSlice, RasterFormat, RunWait, TimeDeadline, ext};
use devela_extend::Sdl3Backend;
use devela_micros::{
    Spectrum48App, Spectrum48Frontend, Spectrum48Session, Spectrum48Window, Spectrum48WindowHost,
    SpectrumColor, SpectrumSoundQueue,
};
use std::time::Instant;

fn main() -> std::process::ExitCode {
    // How the mixer of the system calls it.
    sdl3::hint::set("SDL_APP_NAME", "ZX Spectrum 48K");
    Spectrum48App::run(env!("CARGO_BIN_NAME"), Front).into()
}

struct Front;
impl Spectrum48Frontend for Front {
    const PLACE: &str = "in a window";

    fn play(queue: SpectrumSoundQueue) -> bool {
        sound::play(queue);
        true
    }
    fn run(&mut self, session: Spectrum48Session<'_>) -> Result<(), String> {
        let [w, h] = Spectrum48Window::SIZE.map(u32::from);
        let mut window = Sdl3Backend::open("", w, h).map_err(|e| e.to_string())?;
        // It's possible to play without them.
        let _ = window.enable_gamepads();
        Spectrum48Window::run(
            session,
            &mut Host { window, pixels: vec![], checked: Instant::now() },
        )
    }
}

struct Host {
    window: Sdl3Backend,
    /// The last drawing, with its colors.
    pixels: Vec<u8>,
    /// When the sound was last checked.
    checked: Instant,
}
impl Spectrum48WindowHost for Host {
    fn set_title(&mut self, title: &str) {
        let _ = self.window.set_title(title);
    }
    fn present(&mut self, view: &Spectrum48Window) -> Result<(), String> {
        /// The palette in the format that is usually the one of the screen.
        const BGRX: [[u8; 4]; 16] = {
            let (mut colors, mut i) = ([[0; 4]; 16], 0);
            while i < 16 {
                let [r, g, b] = SpectrumColor::PALETTE_RGB8[i];
                (colors[i], i) = ([b, g, r, 0], i + 1);
            }
            colors
        };
        let [w, h] = view.size().map(|n| n as u32);
        self.pixels.clear();
        for row in view.rows() {
            self.pixels.extend(row.iter().flat_map(|&color| BGRX[usize::from(color & 15)]));
        }
        let raster = RasterByteSlice::dense(RasterFormat::BGRX8, ext![w, h], &self.pixels[..]);
        self.window.present(raster.ok_or("the window has no size")?).map_err(|e| e.to_string())
    }
    fn wait_event(&mut self, limit: Option<Duration>) -> Result<Option<Event>, String> {
        /// How often to see whether there's still a device for the sound.
        const CHECK: Duration = Duration::from_millis(500);
        if self.checked.elapsed() >= CHECK {
            sound::check();
            self.checked = Instant::now();
        }
        let deadline =
            limit.and_then(TimeDeadline::after::<Instant>).unwrap_or(TimeDeadline::Never);
        self.window.wait_event_until(deadline).map_err(|e| e.to_string())
    }
}

mod sound {
    use devela_micros::SpectrumSoundQueue;
    use sdl3::AudioSubsystem;
    use sdl3::audio::{
        AudioCallback, AudioFormat, AudioSpec, AudioStream, AudioStreamWithCallback,
    };
    use std::cell::RefCell;

    thread_local! {
        /// SDL doesn't allow to give it to the queue, that can change of thread.
        static OUTPUT: RefCell<Option<Output>> = const { RefCell::new(None) };
    }
    struct Output {
        _stream: AudioStreamWithCallback<Feed>,
        system: AudioSubsystem,
        queue: SpectrumSoundQueue,
    }
    /// Closes the output with the machine.
    struct Close;
    impl Drop for Close {
        fn drop(&mut self) {
            let _ = OUTPUT.try_with(|output| output.take());
        }
    }

    /// Plays the samples of the queue in the default device.
    pub(super) fn play(queue: SpectrumSoundQueue) {
        // The one before has to be closed first, as it would close the new one.
        drop(Close);
        match open(queue.clone()) {
            Ok(output) => {
                OUTPUT.set(Some(output));
                queue.keep(Close);
            }
            Err(error) => queue.fail(error.to_string()),
        }
    }
    fn open(queue: SpectrumSoundQueue) -> Result<Output, sdl3::Error> {
        let rate = SpectrumSoundQueue::RATE as i32;
        let spec = AudioSpec::new(Some(rate), Some(1), Some(AudioFormat::s16_sys()));
        let system = sdl3::init()?.audio()?;
        let stream = system.open_playback_stream(&spec, Feed(queue.clone()))?;
        stream.resume()?;
        Ok(Output { _stream: stream, system, queue })
    }
    /// Tells the queue when there aren't any devices left, like after the server restarts.
    ///
    /// SDL would go on in silence, and only finds the new ones when it's opened again.
    /// If there are others left, it already plays in one of them.
    pub(super) fn check() {
        OUTPUT.with_borrow(|output| {
            if let Some(Output { system, queue, .. }) = output
                && system.audio_playback_device_ids().is_ok_and(|ids| ids.is_empty())
            {
                queue.fail("there isn't any device");
            }
        });
    }

    /// Gives the samples to SDL, that converts them for the device.
    struct Feed(SpectrumSoundQueue);
    impl AudioCallback<i16> for Feed {
        fn callback(&mut self, stream: &mut AudioStream, requested: i32) {
            let (mut samples, mut left) = ([0; 512], requested.max(0) as usize);
            while left > 0 {
                let count = left.min(samples.len());
                self.0.take(&mut samples[..count]);
                if let Err(error) = stream.put_data_i16(&samples[..count]) {
                    return self.0.fail(error.to_string());
                }
                left -= count;
            }
        }
    }
}
