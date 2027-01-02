//
//! The command line shared by every frontend: arguments, files and execution modes.
//

use super::{
    args::{self, Group, Spectrum48Option, Spectrum48Option as Opt},
    config,
    export::{Export, Screen},
    host::{self, prelude::*},
    joystick,
    program::{self, BUILTIN, Rom},
    session::{self, Spectrum48Session},
    sound::{Player, SpectrumSoundQueue},
    tapes::{Media, Shelf, is_tape, snapshot_format},
    volume::Volume,
};
use Spectrum48Frontend as Frontend;
use devela::{BuildInfo, build_info, is};
use devela_micros::{
    ComputerSpectrum48 as S, Spectrum48Host, Spectrum48Machine, SpectrumTape, SpectrumUlaOut,
};

const BUILD: BuildInfo = build_info!();

#[doc = crate::_tags!(runtime)]
/// Presents the emulator in some platform.
#[doc = crate::_doc_meta!{ location("computer/sinclair/spectrum/emu", trait Spectrum48Frontend) }]
///
/// `()` doesn't present anything. It's for the platforms where a program doesn't have
/// a frontend, but can still save the screen or the sound.
///
/// # Example
/// ```no_run
/// use devela_micros::{Spectrum48App, Spectrum48Frontend, Spectrum48Session};
///
/// /// Tells what is running, and closes it.
/// struct Name;
///
/// impl Spectrum48Frontend for Name {
///     const PLACE: &str = "without its picture";
///
///     fn run(&mut self, session: Spectrum48Session<'_>) -> Result<(), String> {
///         println!("{}", session.name());
///         Ok(())
///     }
/// }
///
/// fn main() -> std::process::ExitCode {
///     Spectrum48App::run("name", Name).into()
/// }
/// ```
pub trait Spectrum48Frontend {
    /// Where it's shown, to describe the program.
    const PLACE: &str;
    /// The options of its own, besides the ones that they all have.
    const OPTIONS: &[Spectrum48Option] = &[];
    /// The table of the configuration file where its own options can be set, if any.
    const TABLE: &str = "";
    /// How many frames the machine can be late and catch up. Beyond that it slows down.
    const LATE_FRAMES: u32 = 4;

    /// Sets one of its options.
    ///
    /// # Errors
    /// Returns an error if the `value` isn't one of the expected.
    fn option(&mut self, name: &str, value: &str) -> Result<(), String> {
        let _ = value;
        Err(format!("unknown option {name}"))
    }

    /// Plays the sound from now on. Returns whether there's any way of doing it.
    ///
    /// The output can take the samples from another thread, at its own pace,
    /// and the queue [keeps][SpectrumSoundQueue::keep] it.
    ///
    /// It's called again when an output that was playing [fails][SpectrumSoundQueue::fail],
    /// like when its server restarts.
    ///
    /// By default it uses PulseAudio, with the feature `emu_pulse` or `emu_pulse_wire`.
    fn play(queue: SpectrumSoundQueue) -> bool {
        play(queue)
    }

    /// Shows a session until it's closed.
    ///
    /// # Errors
    /// Returns an error if it can't be shown, or can't continue.
    fn run(&mut self, session: Spectrum48Session<'_>) -> Result<(), String>;
}

#[cfg(any(
    feature = "emu_pulse",
    all(feature = "emu_pulse_wire", any(target_os = "linux", target_os = "none"))
))]
use super::sound::play;
#[cfg(not(any(
    feature = "emu_pulse",
    all(feature = "emu_pulse_wire", any(target_os = "linux", target_os = "none"))
)))]
fn play(_: SpectrumSoundQueue) -> bool {
    false
}

impl Spectrum48Frontend for () {
    const PLACE: &str = "without showing it";

    fn run(&mut self, _: Spectrum48Session<'_>) -> Result<(), String> {
        Err("this program needs an output, like --frames 50 output.ppm".into())
    }
}

const TAPE: Group = (
    "Tape",
    &[
        Opt::value("--tape", "FILE", "Insert a tape, without loading it").short('t'),
        Opt::flag("--autoload", "Load the tape"),
        Opt::flag("--turbo-tape", "Run at full speed while the tape plays").short('T'),
        Opt::flag("--fast-load", "The same as --autoload --turbo-tape"),
        Opt::flag("--manual-tape", "Don't play and pause it when the machine reads it"),
    ],
);
const SOUND: Group = ("Sound", &[Volume::OPTION]);
const MACHINE: Group = (
    "Machine",
    &[
        Opt::value("--rom", "FILE", ROM).short('r'),
        Opt::flag("--live", "Run a program.bin with interrupts, until it's closed"),
        Opt::flag("--boot", "Start from the ROM, when there isn't a tape"),
        joystick::OPTION,
        Opt::value("--frames", "N", "Run N frames, 50 each second, and save the output"),
    ],
);
const ROM: &str = is![
    BUILTIN.is_some(),
    "Use another 16 KiB ROM instead of the original one",
    "The 16 KiB ROM. It's needed, as there isn't any inside"
];
const OTHER: Group = (
    "Other",
    &[
        Opt::value("--config", "FILE", "Read the settings from another file"),
        Opt::flag("--no-config", "Don't read the configuration file"),
        Opt::flag("--help", "Show this help").short('h'),
        Opt::flag("--version", "Show the version").short('V'),
    ],
);

const fn groups<F: Frontend>() -> [Group; 6] {
    [TAPE, ("Picture", F::OPTIONS), ("", session::Options::ALL), SOUND, MACHINE, OTHER]
}

/// What is asked for in the command line.
enum Request<'a> {
    Help,
    Version,
    Run(Options<'a>),
}

#[derive(Default)]
struct Options<'a> {
    rom: Option<&'a str>,
    tape: Option<&'a str>,
    snapshot: Option<&'a str>,
    boot: bool,
    live: bool,
    autoload: bool,
    fast_load: bool,
    manual_tape: bool,
    turbo_tape: bool,
    frames: Option<u32>,
    volume: Volume,
    session: session::Options,
    paths: Vec<&'a str>,
    /// The settings of the file that only apply when they can.
    config_rom: Option<String>,
    config_turbo: bool,
    warnings: Vec<String>,
}

impl<'a> Options<'a> {
    /// The ROM file that was asked for, if any.
    fn rom_path(&self) -> Option<&str> {
        self.rom.or(self.config_rom.as_deref())
    }

    /// Sets one of the options that have a value or change something.
    fn set(&mut self, name: &str, value: &str, front: &mut impl Frontend) -> Result<(), String> {
        match name {
            "--volume" => self.volume = Volume::from_text(value)?,
            "--joystick" => self.session.joystick = joystick::from_text(value)?,
            _ if self.session.option(name, value)? => {}
            _ => front.option(name, value)?,
        }
        Ok(())
    }

    /// Applies the settings of a configuration file, before those of the arguments.
    fn configure<F: Frontend>(&mut self, file: &config::File, front: &mut F) -> Result<(), String> {
        self.warnings = config::read(file, &groups::<F>(), F::TABLE, F::OPTIONS, |name, value| {
            match name {
                "--rom" => self.config_rom = Some(config::path_in(&file.path, value)),
                "--turbo-tape" => self.config_turbo = true,
                _ => self.set(name, value, front)?,
            }
            Ok(())
        })?;
        Ok(())
    }
}

impl<'a> Request<'a> {
    /// Reads the arguments, and the configuration file that `find` returns.
    fn parse<F: Frontend>(
        args: &'a [String],
        front: &mut F,
        find: impl FnOnce(Option<&str>) -> Result<Option<config::File>, String>,
    ) -> Result<Self, String> {
        let (mut o, mut other) = (Options::default(), None);
        let (mut given, mut file, mut no_file) = (vec![], None, false);
        o.paths = args::parse(args, &groups::<F>(), |name, value| {
            match name {
                "--help" => other = Some(Self::Help),
                "--version" => other = Some(Self::Version),
                "--config" => file = Some(value),
                "--no-config" => no_file = true,
                _ => given.push((name, value)),
            }
            Ok(other.is_none())
        })?;
        is! { file.is_some() && no_file, return Err("--config and --no-config are exclusive".into()) }
        // The help and the version don't depend on the file.
        if other.is_none()
            && !no_file
            && let Some(file) = find(file)?
        {
            o.configure(&file, front)?;
        }
        for (name, value) in given {
            match name {
                "--boot" => o.boot = true,
                "--live" => o.live = true,
                "--autoload" => o.autoload = true,
                "--fast-load" => (o.autoload, o.fast_load) = (true, true),
                "--manual-tape" => o.manual_tape = true,
                "--turbo-tape" => o.turbo_tape = true,
                "--tape" => o.tape = Some(value),
                "--rom" => o.rom = Some(value),
                "--frames" => {
                    let count = value.parse().ok().filter(|&v| v != 0);
                    o.frames = Some(count.ok_or("expected --frames with a positive number")?);
                }
                _ => o.set(name, value, front)?,
            }
        }
        is! { let Some(other) = other, return Ok(other) }
        // A tape file alone boots and loads it.
        if let [file, ..] = o.paths[..]
            && is_tape(file)
        {
            is! { o.tape.replace(file).is_some(), return Err("expected a single tape".into()) }
            o.autoload = true;
            o.paths.remove(0);
        }
        if let [file, ..] = o.paths[..]
            && snapshot_format(file).is_some()
        {
            is! { o.live, return Err("--live needs a program.bin".into()) }
            is! { o.autoload, return Err("a snapshot can't load a tape at the same time".into()) }
            o.snapshot = Some(file);
            o.paths.remove(0);
        }
        o.boot |= o.tape.is_some() || o.snapshot.is_some();
        // Without any file it boots into BASIC, if there's a ROM.
        let rom = o.rom_path().is_some() || BUILTIN.is_some();
        o.boot |= o.paths.is_empty() && rom && !o.live && o.frames.is_none();
        is! { o.live && o.frames.is_some(), return Err("--live and --frames are exclusive".into()) }
        Ok(Self::Run(o))
    }
}

fn help<F: Frontend>(name: &str, styles: [&str; 2]) -> String {
    let [bold, normal] = styles;
    let mut text = format!(
        "{bold}{name}{normal}, a ZX Spectrum 48K {}

{bold}Usage{normal}
  {name} [OPTIONS] [FILE] [OUTPUT]

  Without a file it starts in BASIC. It can be:
    game.tap     A tape, to load it and run it
    game.z80     A snapshot, to go on from there. Also a .sna
    program.bin  Machine code, to run it at 32768
    picture.scr  A screen, to show it

  With an output.png, .ppm or .scr it saves the screen instead of showing it.
  With an output.wav and --frames it saves the sound.

  Settings can be kept in devela-spectrum/config.toml, inside ~/.config
  (or %APPDATA% in Windows), like `volume = -20` or `turbo-tape = true`.
",
        F::PLACE
    );
    text += &args::describe(&groups::<F>(), styles);
    text += "\nPress F1 while it runs to see its menu, and its keys.\n";
    text
}

#[doc = crate::_tags!(runtime namespace)]
/// The emulator as a program, with its command line.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", struct Spectrum48App),
    test_size_of(Spectrum48App = 0),
}]
#[derive(Debug)]
pub struct Spectrum48App;

impl Spectrum48App {
    /// Runs the program with the arguments that it was given, and returns its exit code.
    ///
    /// `name` is how the program calls itself, like `env!("CARGO_BIN_NAME")`.
    #[must_use]
    pub fn run(name: &str, mut front: impl Spectrum48Frontend) -> u8 {
        let Err(error) = start(name, &mut front) else { return 0 };
        host::tell(&format!("{name}: {error}"));
        1
    }
}

fn start<F: Frontend>(name: &str, front: &mut F) -> Result<(), String> {
    let args = host::args()?;
    let request = Request::parse(&args, front, config::find);
    let text = match request.map_err(|error| format!("{error}\nTry {name} --help"))? {
        Request::Run(o) => {
            o.warnings.iter().for_each(|warning| host::tell(&format!("{name}: {warning}")));
            return is![o.boot, boot(&o, front), open(&o, front)];
        }
        Request::Version => format!("{name} {}\n{}\n", BUILD.version, BUILD.stamps()),
        Request::Help => {
            let styled = host::is_terminal() && host::variable("NO_COLOR").is_none();
            help::<F>(name, is![styled, ["\x1b[1m", "\x1b[0m"], [""; 2]])
        }
    };
    host::print(&text);
    Ok(())
}

/// Reads a ROM file, or without a path returns the embedded ROM, if any.
fn read_rom(path: Option<&str>) -> Result<Option<Box<Rom>>, String> {
    let Some(path) = path else { return Ok(BUILTIN.map(|rom| Box::new(*rom))) };
    let error = |_| format!("{}: a ROM has 16384 bytes", path);
    read(path)?.try_into().map(Some).map_err(error)
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    host::read(path).map_err(|e| format!("{}: {e}", path))
}

/// Returns an error if the output is the same file as one of the inputs.
fn check_output(output: &str, input: Option<&str>, what: &str) -> Result<(), String> {
    let same = input.is_some_and(|input| output == input || host::is_same_file(output, input));
    is![same, Err(format!("choose an output separate from the {what}")), Ok(())]
}

/// Starts the machine from its ROM.
fn boot(o: &Options<'_>, front: &mut impl Frontend) -> Result<(), String> {
    if (o.autoload || o.manual_tape || o.turbo_tape) && o.tape.is_none() {
        return Err("the options of the tape need one".into());
    }
    if o.turbo_tape && o.frames.is_some() {
        return Err(
            "--turbo-tape isn't needed with --frames, which always runs at full speed".into()
        );
    }
    if o.tape.is_some() && o.frames.is_some() && !o.autoload && o.snapshot.is_none() {
        return Err("--frames with --tape requires --autoload".into());
    }
    let headless_load = o.fast_load && o.frames.is_some();
    let rom = read_rom(o.rom_path())?.ok_or("this build has no ROM: use --rom FILE")?;
    let shelf = Shelf::default();
    let mut ram = [0; S::RAM_LEN as usize];
    let tape_data = o.tape.map(read).transpose()?;
    let mut machine = Spectrum48Machine::boot(&rom, &mut ram);
    if let Some(data) = tape_data {
        let path = o.tape.unwrap_or_default();
        let mut tape = SpectrumTape::new(shelf.put(data)).map_err(|e| format!("{path}: {e}"))?;
        // The frontends show it in their status.
        if o.frames.is_some() {
            host::tell(&format!(
                "TAP duration at normal speed: {:.1}s",
                tape.duration().as_secs_f64()
            ));
        }
        // Preserve the deterministic, complete-tape headless fast-load mode.
        tape.set_auto_play(!o.manual_tape && !headless_load);
        machine.bus.tape = Some(tape);
    }
    if o.autoload {
        machine.type_load().map_err(|e| e.to_string())?;
        let tape = machine.bus.tape.as_mut().unwrap();
        is! { !tape.is_auto_play(), tape.play() }
        if headless_load {
            host::tell("Loading tape at full host speed (all guest pulses and instructions)...");
            while !machine.bus.tape.as_ref().unwrap().is_finished() {
                machine.frame().map_err(|e| e.to_string())?;
            }
            host::tell("End of tape");
        }
    }
    if let Some(path) = o.snapshot
        && let Some(format) = snapshot_format(path)
    {
        machine.load_snapshot(format, &read(path)?).map_err(|e| format!("{path}: {e}"))?;
    }
    let Some(n) = o.frames else {
        if !o.paths.is_empty() {
            return Err(
                "a tape, a snapshot or --boot don't go with another file, except with --frames N"
                    .into(),
            );
        }
        let host = Spectrum48Host::new(machine)
            .with_tape_turbo(o.turbo_tape || o.fast_load || o.config_turbo);
        let media = Media {
            name: "BASIC",
            tape: o.tape,
            snapshot: o.snapshot,
            shelf: &shelf,
            volume: o.volume,
        };
        return live(front, host, media, o.session);
    };
    let [output] = o.paths[..] else {
        return Err("--frames needs an output.png, .ppm, .scr or .wav".into());
    };
    check_output(output, o.rom_path(), "ROM")?;
    check_output(output, o.tape, "tape")?;
    check_output(output, o.snapshot, "snapshot")?;
    let mut export = Export::new(output, o.volume)?;
    for _ in 0..n {
        export.frame(&mut machine, |_| false)?;
    }
    host::tell(&format!("{n} frames, PC={:04X}", machine.cpu.pc));
    export.save(machine.bus.screen())
}

/// Shows a machine until it's closed.
fn live<'a, F: Frontend>(
    front: &mut F,
    machine: Spectrum48Host<'a>,
    media: Media<'a>,
    options: session::Options,
) -> Result<(), String> {
    let machine = machine.with_late_frames(F::LATE_FRAMES);
    let player = Player::new(F::play);
    front.run(Spectrum48Session::live(machine, media, player, options))
}

/// Shows a display file, or runs a program directly.
fn open(o: &Options<'_>, front: &mut impl Frontend) -> Result<(), String> {
    if o.autoload || o.manual_tape || o.turbo_tape {
        return Err("the options of the tape need one".into());
    }
    if (o.live || o.frames.is_some()) && o.rom_path().is_none() && BUILTIN.is_none() {
        return Err("continuous execution requires --rom 48.rom".into());
    }
    let (input, output) = match o.paths[..] {
        [input, output] => (input, Some(output)),
        [input] => (input, None),
        [] => return Err("expected a file".into()),
        _ => return Err("too many files".into()),
    };
    if o.live && output.is_some() {
        return Err("--live doesn't take an output path".into());
    }
    if let Some(output) = output {
        check_output(output, Some(input), "input")?;
        check_output(output, o.rom_path(), "ROM")?;
    }
    let kind = host::extension(input);
    is! { o.rom.is_some() && kind != Some("bin"), return Err("--rom requires a .bin input".into()) }
    let name = host::file_name(input);
    let bytes = read(input)?;

    let mut export = output.map(|path| Export::new(path, o.volume)).transpose()?;
    if o.frames.is_none() && matches!(export, Some(Export::Sound(..))) {
        return Err("a .wav needs --frames N".into());
    }

    let shelf = Shelf::default();
    let mut ram = [0; S::RAM_LEN as usize];
    let (screen, ula): (&Screen, SpectrumUlaOut) = match kind {
        Some("scr") => (
            bytes.as_slice().try_into().map_err(|_| "expected 6912 screen bytes")?,
            SpectrumUlaOut::default(), // .scr omits the border
        ),
        Some("bin") => {
            let data = read_rom(o.rom_path())?;
            let rom = data.as_deref().unwrap_or(program::BLANK);
            if o.live {
                let (pc, sp) = program::EXIT;
                let machine = program::machine(&bytes, rom, &mut ram)?;
                let host = Spectrum48Host::new(machine).with_exit(pc, sp);
                let media = Media {
                    name,
                    tape: None,
                    snapshot: None,
                    shelf: &shelf,
                    volume: o.volume,
                };
                return live(front, host, media, o.session);
            }
            let ula = match o.frames {
                Some(n) => {
                    run_frames(program::machine(&bytes, rom, &mut ram)?, n, export.as_mut())?
                }
                None => {
                    let program::Run { instructions, cycles, ula, cpu } =
                        program::run(&bytes, rom, &mut ram)?;
                    let stop = if cpu.halted { "HALT" } else { "returned" };
                    host::tell(&format!(
                        "{instructions} instructions, {cycles} T-states, \
                        border {:?}, {stop} PC={:04X}",
                        ula.border(),
                        cpu.pc
                    ));
                    if cpu.halted && data.is_none() {
                        host::tell("ROM reads returned zero. Use --rom 48.rom for ROM glyphs.");
                    }
                    ula
                }
            };
            (ram.first_chunk().unwrap(), ula)
        }
        _ => return Err("expected a .tap, .z80, .sna, .bin or .scr file".into()),
    };
    match export {
        Some(export) => export.save(screen),
        None => front.run(Spectrum48Session::still(screen, ula.border(), name, o.session)),
    }
}

/// Runs a program for some frames, or until it returns.
fn run_frames(
    mut machine: Spectrum48Machine<'_>,
    n: u32,
    export: Option<&mut Export<'_>>,
) -> Result<SpectrumUlaOut, String> {
    let (mut done, mut none) = (0, Export::Screen(""));
    let export = export.unwrap_or(&mut none);
    for _ in 0..n {
        is! { !export.frame(&mut machine, program::has_returned)?, break }
        done += 1;
    }
    let base = (S::ROM_FRAMES_ADDR - S::RAM_ADDR) as usize;
    let [lo, mid, hi] = machine.bus.ram[base..base + 3].try_into().unwrap();
    let counter = u32::from_le_bytes([lo, mid, hi, 0]);
    host::tell(&format!("{done} frames, ROM FRAMES={counter}, PC={:04X}", machine.cpu.pc));
    Ok(machine.bus.ula)
}

#[cfg(test)]
mod _test {
    use super::*;

    #[derive(Default)]
    struct Front(String);
    impl Frontend for Front {
        const PLACE: &str = "in a test";
        const TABLE: &str = "test";
        const OPTIONS: &[Opt] = &[Opt::value("--look", "NAME", "How it looks")];

        fn option(&mut self, _: &str, value: &str) -> Result<(), String> {
            self.0 = value.into();
            is![value == "bad", Err("a bad look".into()), Ok(())]
        }
        fn run(&mut self, _: Spectrum48Session<'_>) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn requests() {
        let read = |args: &str| {
            let args: Vec<_> = args.split_whitespace().map(String::from).collect();
            let mut front = Front::default();
            let text = match Request::parse(&args, &mut front, |given| {
                let text = match given {
                    Some("wrong") => "look = 'red'\n[test]\nlook = 'bad'",
                    _ => "turbo-tape = true\n[test]\nlook = 'blue'",
                };
                Ok(Some(config::File { path: "c".into(), text: text.into() }))
            })? {
                Request::Help => "help".into(),
                Request::Version => "version".into(),
                Request::Run(o) => {
                    let path = |path: Option<&str>| path.map(String::from);
                    let flags = [o.boot, o.autoload, o.turbo_tape, o.live];
                    format!("{:?} {:?} {:?}", flags.map(u8::from), path(o.tape), o.paths)
                }
            };
            Ok::<_, String>(text + &front.0)
        };
        for (args, expected) in [
            ("-h", "help"),
            ("a b c --help --other", "help"),
            ("-TV", "version"),
            ("a.TAP", "[1, 1, 0, 0] Some(\"a.TAP\") []blue"),
            ("a.tap -T --look red", "[1, 1, 1, 0] Some(\"a.tap\") []red"),
            ("a.tap --no-config", "[1, 1, 0, 0] Some(\"a.tap\") []"),
            ("-T a.tap b.ppm --frames=2", "[1, 1, 1, 0] Some(\"a.tap\") [\"b.ppm\"]blue"),
            ("-t a.tap", "[1, 0, 0, 0] Some(\"a.tap\") []blue"),
            ("a.bin --live", "[0, 0, 0, 1] None [\"a.bin\"]blue"),
            ("a.scr b.ppm", "[0, 0, 0, 0] None [\"a.scr\", \"b.ppm\"]blue"),
        ] {
            assert_eq!(read(args).as_deref(), Ok(expected), "{args}");
        }
        for args in [
            "--look bad",
            "--look",
            "--frames 0",
            "a.tap -t b.tap",
            "-x",
            "--live --frames 1",
            "--config wrong",
            "--config a --no-config",
        ] {
            assert!(read(args).is_err(), "{args}");
        }
    }
    #[test]
    fn help_fits() {
        let help = help::<Front>("devela-spectrum-test", ["", ""]);
        for line in help.lines() {
            assert!(line.chars().count() <= 80, "{line}");
        }
        for (_, opts) in groups::<Front>() {
            assert!(opts.iter().all(|opt| help.contains(opt.name)));
        }
    }
}
