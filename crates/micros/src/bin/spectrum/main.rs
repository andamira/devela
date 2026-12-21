//
//! View a .scr file or run a .bin at 0x8000. By default stop at return or HALT.
//! With spectrum_x11 on Linux, omit the output to view the display (Esc closes).
//! Usage: spectrum --boot --rom 48.rom [--frames N OUTPUT.scr|OUTPUT.ppm]
//!        spectrum [--live | --frames N] [--rom 48.rom] INPUT.bin|INPUT.scr [OUTPUT.ppm|OUTPUT.scr]
//

use devela_micros::{
    ComputerSpectrum48 as S, Spectrum48Bus, SpectrumKeys, SpectrumUlaOut, Z80Cpu, devela::Pnm,
};
use devela_micros::{Spectrum48Machine, Z80Unsupported};
use std::{env, fs, path::PathBuf};

#[cfg(all(feature = "spectrum_x11", target_os = "linux"))]
mod input;
#[cfg(all(feature = "spectrum_x11", target_os = "linux"))]
mod x11;

type Screen = [u8; S::SCREEN_LEN as usize];

// Simulate a caller just below the image, with a zero return address.
// Frame modes also execute the ROM interrupt service routine.
type Rom = [u8; S::ROM_LEN as usize];
const BLANK: &Rom = &[0; S::ROM_LEN as usize];

#[derive(Debug)]
struct Run {
    instructions: u64,
    cycles: u64,
    ula: SpectrumUlaOut,
    cpu: Z80Cpu,
}

const ENTRY: u16 = S::UNCONTENDED_RAM_ADDR;

fn load(image: &[u8], ram: &mut [u8; S::RAM_LEN as usize]) -> Result<(), String> {
    if image.is_empty() || image.len() > S::UNCONTENDED_RAM_LEN as usize {
        return Err("expected 1..=32768 bytes of raw code".into());
    }
    ram.fill(0);
    let offset = (ENTRY - S::RAM_ADDR) as usize;
    ram[offset..offset + image.len()].copy_from_slice(image);
    Ok(())
}

fn unsupported(e: Z80Unsupported) -> String {
    let suffix = e.second.map_or(String::new(), |v| format!(" {v:02X}"));
    format!("unsupported opcode {:02X}{suffix} at PC={:04X}", e.opcode, e.pc)
}

// Direct USR entry. Supply only the ROM keyboard workspace needed before
// the first interrupt. The ROM itself scans keys and updates FRAMES.
fn machine<'a>(
    image: &[u8],
    rom: &'a Rom,
    ram: &'a mut [u8; S::RAM_LEN as usize],
) -> Result<Spectrum48Machine<'a>, String> {
    load(image, ram)?;
    let vars = &mut ram[(0x5C00 - S::RAM_ADDR) as usize..];
    vars[0] = 0xFF;
    vars[4] = 0xFF;
    vars[9] = 35; // REPDEL
    vars[10] = 5; // REPPER
    let cpu = Z80Cpu {
        pc: ENTRY,
        sp: ENTRY - 2,
        iy: 0x5C3A,
        iff1: true,
        iff2: true,
        im: 1,
        ..Default::default()
    };
    let bus = Spectrum48Bus {
        rom,
        ram,
        keys: SpectrumKeys::NONE,
        ula: SpectrumUlaOut::default(),
    };
    Ok(Spectrum48Machine::new(cpu, bus))
}

// Stop when the synthetic caller regains control, even partway through a frame.
fn advance(machine: &mut Spectrum48Machine<'_>) -> Result<bool, String> {
    loop {
        let end = machine.step().map_err(unsupported)?;
        if machine.cpu.pc == 0 && machine.cpu.sp == ENTRY {
            return Ok(false);
        }
        if end {
            return Ok(true);
        }
    }
}

fn run(image: &[u8], rom: &Rom, ram: &mut [u8; S::RAM_LEN as usize]) -> Result<Run, String> {
    load(image, ram)?;
    let mut bus = Spectrum48Bus {
        rom,
        ram,
        keys: SpectrumKeys::NONE,
        ula: SpectrumUlaOut::default(),
    };
    let mut cpu = Z80Cpu { pc: ENTRY, sp: ENTRY - 2, ..Default::default() };
    let mut cycles = 0;
    for count in 1..=1_000_000 {
        if cpu.pc < S::RAM_ADDR {
            return Err(format!("ROM execution unsupported at PC={:04X}", cpu.pc));
        }
        let cost = cpu.step(&mut bus).map_err(unsupported)?;
        cycles += u64::from(cost);
        if cpu.halted || (cpu.pc == 0 && cpu.sp == ENTRY) {
            return Ok(Run { instructions: count, cycles, ula: bus.ula, cpu });
        }
    }
    Err(format!("instruction limit reached at PC={:04X}", cpu.pc))
}

fn ppm(screen: &Screen) -> Result<Vec<u8>, String> {
    let (w, h) = (S::SCREEN_WIDTH as usize, S::SCREEN_HEIGHT as usize);
    let mut rgb = vec![[[0; 3]; S::SCREEN_WIDTH as usize]; h];
    for (y, line) in rgb.iter_mut().enumerate() {
        assert!(S::screen_line_rgb8(screen, y as u8, false, line));
    }
    let bytes = rgb.as_flattened().as_flattened();
    let mut out = vec![0; bytes.len() + 32];
    let len = Pnm::encode_p6_rgb8(bytes, w, h, &mut out).map_err(|e| format!("{e:?}"))?;
    out.truncate(len);
    Ok(out)
}

fn boot<'a>(rom: &'a Rom, ram: &'a mut [u8; S::RAM_LEN as usize]) -> Spectrum48Machine<'a> {
    ram.fill(0);
    let bus = Spectrum48Bus {
        rom,
        ram,
        keys: SpectrumKeys::NONE,
        ula: SpectrumUlaOut::default(),
    };
    Spectrum48Machine::new(Z80Cpu::default(), bus)
}

fn boot_command(path: &PathBuf, frames: Option<u32>, paths: &[PathBuf]) -> Result<(), String> {
    let data = fs::read(path).map_err(|e| format!("ROM: {e}"))?;
    let rom = data.as_slice().try_into().map_err(|_| "expected a 16384-byte ROM")?;
    let mut ram = [0; S::RAM_LEN as usize];
    let mut guest = boot(rom, &mut ram);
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
            guest.frame().map_err(unsupported)?;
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

fn main() -> Result<(), String> {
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
                None => BLANK,
            };
            if live {
                #[cfg(all(feature = "spectrum_x11", target_os = "linux"))]
                {
                    let name = input.file_name().unwrap_or_default().to_string_lossy();
                    let mut guest = machine(&bytes, rom, &mut ram)?;
                    return x11::live(&mut guest, &name, false);
                }
                #[cfg(not(all(feature = "spectrum_x11", target_os = "linux")))]
                return Err("--live requires spectrum_x11 on Linux".into());
            }
            if let Some(n) = frames {
                let mut guest = machine(&bytes, rom, &mut ram)?;
                let mut done = 0;
                for _ in 0..n {
                    if !advance(&mut guest)? {
                        break;
                    }
                    done += 1;
                }
                let base = (S::ROM_FRAMES_ADDR - S::RAM_ADDR) as usize;
                let [lo, mid, hi] = guest.bus.ram[base..base + 3].try_into().unwrap();
                let counter = u32::from_le_bytes([lo, mid, hi, 0]);
                eprintln!("{done} frames, ROM FRAMES={counter}, PC={:04X}", guest.cpu.pc);
                let ula = guest.bus.ula;
                (ram.first_chunk().unwrap(), ula)
            } else {
                let Run { instructions, cycles, ula, cpu } = run(&bytes, rom, &mut ram)?;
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

#[cfg(test)]
mod _test;
