//
//! Command-line arguments, file access and execution modes.
//

#[cfg(all(feature = "spectrum_x11", target_os = "linux"))]
use super::x11;
use super::{
    program,
    screen::{Screen, ppm},
};
use devela::is;
use devela_micros::{ComputerSpectrum48 as S, Spectrum48Machine, SpectrumUlaOut};
use std::{env, fs, path::PathBuf};

fn boot_command(path: &PathBuf, frames: Option<u32>, paths: &[PathBuf]) -> Result<(), String> {
    let data = fs::read(path).map_err(|e| format!("ROM: {e}"))?;
    let rom = data.as_slice().try_into().map_err(|_| "expected a 16384-byte ROM")?;
    let mut ram = [0; S::RAM_LEN as usize];
    let mut guest = Spectrum48Machine::boot(rom, &mut ram);
    if let Some(n) = frames {
        let [output] = paths else {
            return Err("--boot --frames requires one output path".into());
        };
        if output == path
            || (output.exists() && fs::canonicalize(output).ok() == fs::canonicalize(path).ok())
        {
            return Err("choose an output separate from the ROM".into());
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
            return Err("--boot takes only --rom FILE, or --frames N OUTPUT".into());
        }
        #[cfg(all(feature = "spectrum_x11", target_os = "linux"))]
        return x11::live(&mut guest, "BASIC", true);
        #[cfg(not(all(feature = "spectrum_x11", target_os = "linux")))]
        Err("--boot requires spectrum_x11 or --frames N OUTPUT".into())
    }
}

pub(super) fn run() -> Result<(), String> {
    let paths: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    let mut paths = paths.as_slice();
    let mut cold = false;
    let (mut live, mut frames, mut rom_path) = (false, None, None);
    while let [flag, rest @ ..] = paths {
        match flag.to_str() {
            Some("--boot") => {
                cold = true;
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
    if cold {
        if live && frames.is_some() {
            return Err("--live and --frames are exclusive".into());
        }
        return boot_command(rom_path.ok_or("--boot requires --rom FILE")?, frames, paths);
    }
    if (live || frames.is_some()) && rom_path.is_none() {
        return Err("continuous execution requires --rom 48.rom".into());
    }
    let (input, output) = match paths {
        [input, output] if input == output => return Err("choose a separate output file".into()),
        [input, output] => (input, Some(output)),
        [input] => (input, None),
        _ => {
            return Err(
                "usage: spectrum [--live | --frames N] [--rom 48.rom] INPUT.bin|INPUT.scr [OUTPUT.ppm|OUTPUT.scr]".into(),
            );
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
            let data = rom_path.map(fs::read).transpose().map_err(|e| format!("ROM: {e}"))?;
            let rom = match data.as_deref() {
                Some(bytes) => bytes.try_into().map_err(|_| "expected a 16384-byte ROM")?,
                None => program::BLANK,
            };
            if live {
                #[cfg(all(feature = "spectrum_x11", target_os = "linux"))]
                {
                    let name = input.file_name().unwrap_or_default().to_string_lossy();
                    let mut guest = program::machine(&bytes, rom, &mut ram)?;
                    return x11::live(&mut guest, &name, false);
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
                if cpu.halted && rom_path.is_none() {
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
