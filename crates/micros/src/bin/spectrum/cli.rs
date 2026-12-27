//
//! The command line shared by every frontend: arguments, files and execution modes.
//

use super::{
    export::{Screen, save},
    program::{self, BUILTIN, Rom},
};
use devela::{EventKey, Key, KeyState, is};
use devela_micros::{
    ComputerSpectrum48 as S, Spectrum48Host, Spectrum48Machine, SpectrumColor, SpectrumTape,
    SpectrumUlaOut,
};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

/// Presents the emulator in some platform.
pub(super) trait Frontend {
    /// The options of its own, for the help.
    const OPTIONS: &str = "";

    /// Reads an option of its own, returning how many arguments it takes, or 0 if it's unknown.
    fn option(&mut self, _flag: &str, _value: Option<&str>) -> Result<usize, String> {
        Ok(0)
    }
    /// Runs a machine until the user closes it.
    fn live(&mut self, host: Spectrum48Host<'_>, name: &str) -> Result<(), String>;

    /// Shows a still display until the user closes it.
    fn view(&mut self, screen: &Screen, border: SpectrumColor, name: &str) -> Result<(), String>;
}

/// What is asked before closing a machine that is running, which waits for the answer.
#[allow(dead_code, reason = "unused without a frontend")]
pub(super) const QUIT_QUESTION: &str = "Quit? y/n";

/// Returns the answer to [`QUIT_QUESTION`], if the key is one.
#[allow(dead_code, reason = "unused without a frontend")]
pub(super) fn quit_answer(key: &EventKey) -> Option<bool> {
    is! { key.state != KeyState::Press, return None }
    match key.semantic {
        Key::Char('y' | 'Y') => Some(true),
        Key::Char('n' | 'N') | Key::Escape => Some(false),
        _ => None,
    }
}

/// Only exports files, for the platforms without a frontend.
#[cfg(not(target_os = "linux"))]
pub(super) struct Headless;
#[cfg(not(target_os = "linux"))]
impl Frontend for Headless {
    fn live(&mut self, _: Spectrum48Host<'_>, _: &str) -> Result<(), String> {
        Err("this platform needs --frames N OUTPUT".into())
    }
    fn view(&mut self, _: &Screen, _: SpectrumColor, _: &str) -> Result<(), String> {
        Err("this platform needs an output path".into())
    }
}

#[derive(Default)]
struct Options<'a> {
    rom: Option<&'a Path>,
    tape: Option<&'a Path>,
    boot: bool,
    live: bool,
    autoload: bool,
    fast_load: bool,
    manual_tape: bool,
    turbo_tape: bool,
    frames: Option<u32>,
    paths: &'a [PathBuf],
}

impl<'a> Options<'a> {
    fn parse(mut args: &'a [PathBuf], front: &mut impl Frontend) -> Result<Self, String> {
        let mut o = Self::default();
        while let [flag, rest @ ..] = args {
            let value = rest.first().map(PathBuf::as_path);
            let mut taken = 1;
            match flag.to_str() {
                Some("--boot") => o.boot = true,
                Some("--live") => o.live = true,
                Some("--autoload") => o.autoload = true,
                Some("--fast-load") => (o.autoload, o.fast_load) = (true, true),
                Some("--manual-tape") => o.manual_tape = true,
                Some("--turbo-tape") => o.turbo_tape = true,
                Some("--tape") => {
                    o.tape = Some(value.ok_or("expected --tape FILE")?);
                    taken = 2;
                }
                Some("--rom") => {
                    o.rom = Some(value.ok_or("expected --rom FILE")?);
                    taken = 2;
                }
                Some("--frames") => {
                    let count = value.ok_or("expected --frames N")?.to_str();
                    let count = count.and_then(|v| v.parse().ok()).filter(|&v| v != 0);
                    o.frames = Some(count.ok_or("expected a positive frame count")?);
                    taken = 2;
                }
                Some(flag) if flag.starts_with("--") => {
                    taken = front.option(flag, value.and_then(Path::to_str))?;
                    is! { taken == 0, return Err(format!("unknown option {flag}\n{}", usage(front))) }
                }
                _ => break,
            }
            args = args.get(taken..).unwrap_or_default();
        }
        o.paths = args;
        // A tape file alone boots and loads it.
        if let [file, rest @ ..] = o.paths
            && file.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("tap"))
        {
            is! { o.tape.replace(file).is_some(), return Err("expected a single tape".into()) }
            (o.boot, o.autoload, o.paths) = (true, true, rest);
        }
        // Without any file it boots into BASIC, if there's a ROM.
        let rom = o.rom.is_some() || BUILTIN.is_some();
        o.boot |= o.paths.is_empty() && rom && !o.live && o.frames.is_none();
        is! { o.live && o.frames.is_some(), return Err("--live and --frames are exclusive".into()) }
        Ok(o)
    }
}

fn usage<F: Frontend>(_: &F) -> String {
    let (name, options) = (env!("CARGO_BIN_NAME"), F::OPTIONS);
    format!(
        "usage: {name} [--rom 48.rom] [--turbo-tape] FILE.tap\n       \
        {name} --boot [--rom 48.rom] [--tape FILE.tap]\n       \
        {name} [--live | --frames N] [--rom 48.rom] INPUT.bin|INPUT.scr \
        [OUTPUT.ppm|OUTPUT.scr]{options}"
    )
}

pub(super) fn run(mut front: impl Frontend) -> ExitCode {
    match start(&mut front) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn start(front: &mut impl Frontend) -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    let options = Options::parse(&args, front)?;
    is![options.boot, boot(&options, front), open(&options, front)]
}

/// Reads a ROM file, or without a path returns the embedded ROM, if any.
fn read_rom(path: Option<&Path>) -> Result<Option<Box<Rom>>, String> {
    let Some(path) = path else { return Ok(BUILTIN.map(|rom| Box::new(*rom))) };
    let data = fs::read(path).map_err(|e| format!("ROM: {e}"))?;
    data.try_into().map(Some).map_err(|_| "expected a 16384-byte ROM".into())
}

/// Returns an error if the output is the same file as one of the inputs.
fn check_output(output: &Path, input: Option<&Path>, what: &str) -> Result<(), String> {
    let same = input.is_some_and(|input| {
        output == input
            || (output.exists() && fs::canonicalize(output).ok() == fs::canonicalize(input).ok())
    });
    is![same, Err(format!("choose an output separate from the {what}")), Ok(())]
}

/// Starts the machine from its ROM.
fn boot(o: &Options<'_>, front: &mut impl Frontend) -> Result<(), String> {
    if (o.autoload || o.manual_tape || o.turbo_tape) && o.tape.is_none() {
        return Err("tape options require --tape FILE".into());
    }
    if o.turbo_tape && o.frames.is_some() {
        return Err("--turbo-tape requires a live machine; without it nothing is paced".into());
    }
    if o.tape.is_some() && o.frames.is_some() && !o.autoload {
        return Err("--frames with --tape requires --autoload".into());
    }
    let headless_load = o.fast_load && o.frames.is_some();
    let rom = read_rom(o.rom)?.ok_or("this build has no ROM: use --rom FILE")?;
    let mut ram = [0; S::RAM_LEN as usize];
    let tape_data = o.tape.map(fs::read).transpose().map_err(|e| format!("TAP: {e}"))?;
    let mut machine = Spectrum48Machine::boot(&rom, &mut ram);
    if let Some(data) = tape_data.as_deref() {
        let mut tape = SpectrumTape::new(data).map_err(|e| e.to_string())?;
        eprintln!("TAP duration at normal speed: {:.1}s", tape.duration().as_secs_f64());
        // Preserve the deterministic, complete-tape headless fast-load mode.
        tape.set_auto_play(!o.manual_tape && !headless_load);
        machine.bus.tape = Some(tape);
    }
    if o.autoload {
        machine.type_load().map_err(|e| e.to_string())?;
        let tape = machine.bus.tape.as_mut().unwrap();
        is! { !tape.is_auto_play(), tape.play() }
        if headless_load {
            eprintln!("Loading tape at full host speed (all guest pulses and instructions)...");
            while !machine.bus.tape.as_ref().unwrap().is_finished() {
                machine.frame().map_err(|e| e.to_string())?;
            }
            eprintln!("End of tape");
        }
    }
    let Some(n) = o.frames else {
        if !o.paths.is_empty() {
            return Err("--boot takes only a tape, or --frames N OUTPUT".into());
        }
        let name = o.tape.and_then(Path::file_name).map(|s| s.to_string_lossy());
        let host = Spectrum48Host::new(machine).with_tape_turbo(o.turbo_tape || o.fast_load);
        return front.live(host, name.as_deref().unwrap_or("BASIC"));
    };
    let [output] = o.paths else {
        return Err("--boot --frames requires one output path".into());
    };
    check_output(output, o.rom, "ROM")?;
    check_output(output, o.tape, "tape")?;
    for _ in 0..n {
        machine.frame().map_err(|e| e.to_string())?;
    }
    eprintln!("{n} frames, PC={:04X}", machine.cpu.pc);
    save(machine.bus.screen(), output)
}

/// Shows a display file, or runs a program directly.
fn open(o: &Options<'_>, front: &mut impl Frontend) -> Result<(), String> {
    if o.tape.is_some() || o.autoload || o.manual_tape || o.turbo_tape {
        return Err("tape options require --boot".into());
    }
    if (o.live || o.frames.is_some()) && o.rom.is_none() && BUILTIN.is_none() {
        return Err("continuous execution requires --rom 48.rom".into());
    }
    let (input, output) = match o.paths {
        [input, output] => (input, Some(output)),
        [input] => (input, None),
        _ => return Err(usage(front)),
    };
    if o.live && output.is_some() {
        return Err("--live doesn't take an output path".into());
    }
    if let Some(output) = output {
        check_output(output, Some(input), "input")?;
        check_output(output, o.rom, "ROM")?;
    }
    let kind = input.extension().and_then(|s| s.to_str());
    is! { o.rom.is_some() && kind != Some("bin"), return Err("--rom requires a .bin input".into()) }
    let name = input.file_name().unwrap_or_default().to_string_lossy();
    let bytes = fs::read(input).map_err(|e| format!("{}: {e}", input.display()))?;

    let mut ram = [0; S::RAM_LEN as usize];
    let (screen, ula): (&Screen, SpectrumUlaOut) = match kind {
        Some("scr") => (
            bytes.as_slice().try_into().map_err(|_| "expected 6912 screen bytes")?,
            SpectrumUlaOut::default(), // .scr omits the border
        ),
        Some("bin") => {
            let data = read_rom(o.rom)?;
            let rom = data.as_deref().unwrap_or(program::BLANK);
            if o.live {
                let (pc, sp) = program::EXIT;
                let machine = program::machine(&bytes, rom, &mut ram)?;
                return front.live(Spectrum48Host::new(machine).with_exit(pc, sp), &name);
            }
            let ula = match o.frames {
                Some(n) => run_frames(program::machine(&bytes, rom, &mut ram)?, n)?,
                None => {
                    let program::Run { instructions, cycles, ula, cpu } =
                        program::run(&bytes, rom, &mut ram)?;
                    let stop = if cpu.halted { "HALT" } else { "returned" };
                    eprintln!(
                        "{instructions} instructions, {cycles} T-states, \
                        border {:?}, {stop} PC={:04X}",
                        ula.border(),
                        cpu.pc
                    );
                    if cpu.halted && data.is_none() {
                        eprintln!("ROM reads returned zero. Use --rom 48.rom for ROM glyphs.");
                    }
                    ula
                }
            };
            (ram.first_chunk().unwrap(), ula)
        }
        _ => return Err("expected .bin or .scr input".into()),
    };
    match output {
        Some(output) => save(screen, output),
        None => front.view(screen, ula.border(), &name),
    }
}

/// Runs a program for some frames, or until it returns.
fn run_frames(mut machine: Spectrum48Machine<'_>, n: u32) -> Result<SpectrumUlaOut, String> {
    let mut done = 0;
    for _ in 0..n {
        is! { !program::advance(&mut machine)?, break }
        done += 1;
    }
    let base = (S::ROM_FRAMES_ADDR - S::RAM_ADDR) as usize;
    let [lo, mid, hi] = machine.bus.ram[base..base + 3].try_into().unwrap();
    let counter = u32::from_le_bytes([lo, mid, hi, 0]);
    eprintln!("{done} frames, ROM FRAMES={counter}, PC={:04X}", machine.cpu.pc);
    Ok(machine.bus.ula)
}
