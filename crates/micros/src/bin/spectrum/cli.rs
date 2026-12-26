//
//! Command-line arguments, file access and execution modes.
//

#[cfg(all(feature = "spectrum_x11", target_os = "linux"))]
use super::x11;
use super::{
    basic,
    program::{self, BUILTIN, Rom},
    screen::{Screen, ppm},
};
use devela::is;
use devela_micros::{ComputerSpectrum48 as S, Spectrum48Machine, SpectrumTape, SpectrumUlaOut};
use std::{env, fs, path::PathBuf};

/// Reads a ROM file, or without a path returns the embedded ROM, if any.
fn read_rom(path: Option<&PathBuf>) -> Result<Option<Box<Rom>>, String> {
    let Some(path) = path else { return Ok(BUILTIN.map(|rom| Box::new(*rom))) };
    let data = fs::read(path).map_err(|e| format!("ROM: {e}"))?;
    data.try_into().map(Some).map_err(|_| "expected a 16384-byte ROM".into())
}

fn boot_command(
    path: Option<&PathBuf>,
    tape_path: Option<&PathBuf>,
    autoload: bool,
    fast_load: bool,
    manual_tape: bool,
    turbo_tape: bool,
    frames: Option<u32>,
    paths: &[PathBuf],
) -> Result<(), String> {
    if (autoload || manual_tape || turbo_tape) && tape_path.is_none() {
        return Err("tape options require --tape FILE".into());
    }
    if turbo_tape && frames.is_some() {
        return Err(
            "--turbo-tape requires a live window; headless execution is already unpaced".into()
        );
    }
    if tape_path.is_some() && frames.is_some() && !autoload {
        return Err("--frames with --tape requires --autoload".into());
    }
    let rom = read_rom(path)?
        .ok_or("this build has no ROM: use --rom FILE or the feature spectrum48_rom")?;
    let mut ram = [0; S::RAM_LEN as usize];
    let tape_data = tape_path.map(fs::read).transpose().map_err(|e| format!("TAP: {e}"))?;
    let mut guest = Spectrum48Machine::boot(&rom, &mut ram);
    if let Some(data) = tape_data.as_deref() {
        let mut tape = SpectrumTape::new(data).map_err(|e| e.to_string())?;
        eprintln!("TAP duration at normal speed: {:.1}s", tape.duration().as_secs_f64());
        // Preserve the deterministic, complete-tape headless fast-load mode.
        tape.set_auto_play(!manual_tape && !(fast_load && frames.is_some()));
        guest.bus.tape = Some(tape);
    }
    if autoload {
        basic::load_command(&mut guest).map_err(|e| e.to_string())?;
        let tape = guest.bus.tape.as_mut().unwrap();
        if !tape.is_auto_play() {
            tape.play();
        }
        if fast_load && frames.is_some() {
            eprintln!("Loading tape at full host speed (all guest pulses and instructions)...");
            while !guest.bus.tape.as_ref().unwrap().is_finished() {
                guest.frame().map_err(|e| e.to_string())?;
            }
            eprintln!("End of tape");
        }
    }
    if let Some(n) = frames {
        let [output] = paths else {
            return Err("--boot --frames requires one output path".into());
        };
        if path.is_some_and(|path| {
            output == path
                || (output.exists() && fs::canonicalize(output).ok() == fs::canonicalize(path).ok())
        }) {
            return Err("choose an output separate from the ROM".into());
        }
        if tape_path.is_some_and(|tape| {
            output == tape
                || (output.exists() && fs::canonicalize(output).ok() == fs::canonicalize(tape).ok())
        }) {
            return Err("choose an output separate from the tape".into());
        }
        for _ in 0..n {
            guest.frame().map_err(|e| e.to_string())?;
        }
        eprintln!("{n} frames, PC={:04X}", guest.cpu.pc);
        match output.extension().and_then(|s| s.to_str()) {
            Some("scr") => fs::write(output, guest.bus.screen()),
            Some("ppm") => fs::write(output, ppm(guest.bus.screen())?),
            _ => return Err("expected .scr or .ppm output".into()),
        }
        .map_err(|e| e.to_string())
    } else {
        if !paths.is_empty() {
            return Err("--boot takes only a tape, or --frames N OUTPUT".into());
        }
        #[cfg(all(feature = "spectrum_x11", target_os = "linux"))]
        {
            if tape_path.is_some() {
                eprintln!(
                    "TAP mounted ({}). F5 play/pause, F6 rewind, F7 auto, F8 turbo.",
                    if manual_tape { "manual" } else { "auto" }
                );
            }
            let name = tape_path.and_then(|path| path.file_name()).map(|s| s.to_string_lossy());
            return x11::live(
                &mut guest,
                name.as_deref().unwrap_or("BASIC"),
                true,
                turbo_tape || fast_load,
            );
        }
        #[cfg(not(all(feature = "spectrum_x11", target_os = "linux")))]
        Err("--boot requires spectrum_x11 or --frames N OUTPUT".into())
    }
}

pub(super) fn run() -> Result<(), String> {
    let paths: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    let mut paths = paths.as_slice();
    let (mut cold, mut tape_path, mut autoload, mut fast_load) = (false, None, false, false);
    let (mut manual_tape, mut turbo_tape) = (false, false);
    let (mut live, mut frames, mut rom_path) = (false, None, None);
    while let [flag, rest @ ..] = paths {
        match flag.to_str() {
            Some("--boot") => {
                cold = true;
                paths = rest;
            }
            Some("--tape") => {
                let (file, tail) = rest.split_first().ok_or("expected --tape FILE")?;
                tape_path = Some(file);
                paths = tail;
            }
            Some("--autoload") => {
                autoload = true;
                paths = rest;
            }
            Some("--fast-load") => {
                autoload = true;
                fast_load = true;
                paths = rest;
            }
            Some("--manual-tape") => {
                manual_tape = true;
                paths = rest;
            }
            Some("--turbo-tape") => {
                turbo_tape = true;
                paths = rest;
            }
            Some("--live") => {
                live = true;
                paths = rest;
            }
            Some("--frames") => {
                let (n, tail) = rest.split_first().ok_or("expected --frames N")?;
                let count = n
                    .to_str()
                    .and_then(|v| v.parse::<u32>().ok())
                    .filter(|&v| v != 0)
                    .ok_or("expected a positive frame count")?;
                frames = Some(count);
                paths = tail;
            }
            Some("--rom") => {
                let (file, tail) = rest.split_first().ok_or("expected --rom FILE")?;
                rom_path = Some(file);
                paths = tail;
            }
            _ => break,
        }
    }
    // A tape file alone boots and loads it, and nothing boots into BASIC.
    if let [file, rest @ ..] = paths
        && file.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("tap"))
    {
        if tape_path.replace(file).is_some() {
            return Err("expected a single tape".into());
        }
        (cold, autoload, paths) = (true, true, rest);
    } else if env::args_os().len() == 1 && BUILTIN.is_some() {
        cold = true;
    }
    if cold {
        if live && frames.is_some() {
            return Err("--live and --frames are exclusive".into());
        }
        return boot_command(
            rom_path,
            tape_path,
            autoload,
            fast_load,
            manual_tape,
            turbo_tape,
            frames,
            paths,
        );
    }
    if tape_path.is_some() || autoload || manual_tape || turbo_tape {
        return Err("tape options require --boot".into());
    }
    if (live || frames.is_some()) && rom_path.is_none() && BUILTIN.is_none() {
        return Err("continuous execution requires --rom 48.rom".into());
    }
    let (input, output) = match paths {
        [input, output] if input == output => return Err("choose a separate output file".into()),
        [input, output] => (input, Some(output)),
        [input] => (input, None),
        _ => {
            let name = env!("CARGO_BIN_NAME");
            return Err(format!(
                "usage: {name} [--rom 48.rom] [--turbo-tape] FILE.tap\n       \
                {name} --boot [--rom 48.rom] [--tape FILE.tap]\n       \
                {name} [--live | --frames N] [--rom 48.rom] INPUT.bin|INPUT.scr \
                [OUTPUT.ppm|OUTPUT.scr]"
            ));
        }
    };
    if live && (frames.is_some() || output.is_some()) {
        return Err("--live requires a window without --frames or an output path".into());
    }
    if let Some(path) = rom_path {
        if input.extension().is_none_or(|ext| ext != "bin") {
            return Err("--rom requires a .bin input".into());
        }
        if output == Some(path)
            || output.is_some_and(|out| {
                out.exists() && fs::canonicalize(out).ok() == fs::canonicalize(path).ok()
            })
        {
            return Err("choose an output separate from the ROM".into());
        }
    }
    let bytes = fs::read(input).map_err(|e| format!("{}: {e}", input.display()))?;
    let mut ram = [0; S::RAM_LEN as usize];
    let (screen, ula): (&Screen, SpectrumUlaOut) = match input.extension().and_then(|s| s.to_str())
    {
        Some("scr") => (
            bytes.as_slice().try_into().map_err(|_| "expected 6912 screen bytes")?,
            SpectrumUlaOut::default(), // .scr omits the border
        ),
        Some("bin") => {
            let data = read_rom(rom_path)?;
            let rom = data.as_deref().unwrap_or(program::BLANK);
            if live {
                #[cfg(all(feature = "spectrum_x11", target_os = "linux"))]
                {
                    let name = input.file_name().unwrap_or_default().to_string_lossy();
                    let mut guest = program::machine(&bytes, rom, &mut ram)?;
                    return x11::live(&mut guest, &name, false, false);
                }
                #[cfg(not(all(feature = "spectrum_x11", target_os = "linux")))]
                return Err("--live requires spectrum_x11 on Linux".into());
            }
            if let Some(n) = frames {
                let mut guest = program::machine(&bytes, rom, &mut ram)?;
                let mut done = 0;
                for _ in 0..n {
                    is! { !program::advance(&mut guest)?, break }
                    done += 1;
                }
                let base = (S::ROM_FRAMES_ADDR - S::RAM_ADDR) as usize;
                let [lo, mid, hi] = guest.bus.ram[base..base + 3].try_into().unwrap();
                let counter = u32::from_le_bytes([lo, mid, hi, 0]);
                eprintln!("{done} frames, ROM FRAMES={counter}, PC={:04X}", guest.cpu.pc);
                let ula = guest.bus.ula;
                (ram.first_chunk().unwrap(), ula)
            } else {
                let program::Run { instructions, cycles, ula, cpu } =
                    program::run(&bytes, rom, &mut ram)?;
                let stop = if cpu.halted { "HALT" } else { "returned" };
                eprintln!(
                    "{instructions} instructions, {cycles} T-states, border {:?}, {stop} PC={:04X}",
                    ula.border(),
                    cpu.pc
                );
                if cpu.halted && data.is_none() {
                    eprintln!("ROM reads returned zero. Use --rom 48.rom for ROM glyphs.");
                }
                (ram.first_chunk().unwrap(), ula)
            }
        }
        _ => return Err("expected .bin or .scr input".into()),
    };
    let Some(output) = output else {
        #[cfg(all(feature = "spectrum_x11", target_os = "linux"))]
        {
            let name = input.file_name().unwrap_or_default().to_string_lossy();
            return x11::view(screen, ula.border(), &name).map_err(|e| e.to_string());
        }
        #[cfg(not(all(feature = "spectrum_x11", target_os = "linux")))]
        {
            let _ = ula;
            return Err("supply an output path or enable spectrum_x11 on Linux".into());
        }
    };
    match output.extension().and_then(|s| s.to_str()) {
        Some("scr") => fs::write(output, screen),
        Some("ppm") => fs::write(output, ppm(screen)?),
        _ => return Err("expected .scr or .ppm output".into()),
    }
    .map_err(|e| format!("{}: {e}", output.display()))
}
