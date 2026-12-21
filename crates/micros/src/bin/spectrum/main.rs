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
mod _test {
    use super::*;
    use devela_micros::SpectrumColor;

    // CODE block from examples/computer/zx/spectrum48/demo/screen.tap.
    // Keep the program fixed across compiler changes and packaged builds.
    #[rustfmt::skip]
    const SCREEN_BIN: &[u8] = &[
        0x11, 0x45, 0x80, 0x21, 0x45, 0x80, 0x7B, 0x95, 0x7A, 0x9C, 0x30, 0x0B,
        0xAF, 0x12, 0x13, 0x7A, 0xAC, 0x47, 0x7B, 0xAD, 0xB0, 0x20, 0xF5, 0x01,
        0xFE, 0x00, 0x3E, 0x01, 0xED, 0x79, 0x11, 0x00, 0x40, 0x3E, 0xAA, 0x12,
        0x13, 0x7A, 0xEE, 0x58, 0x47, 0x7B, 0xB0, 0x20, 0xF4, 0x11, 0x00, 0x00,
        0x21, 0x00, 0x58, 0x7B, 0xE6, 0x38, 0xF6, 0x47, 0x77, 0x13, 0x13, 0x23,
        0x7A, 0xEE, 0x06, 0x47, 0x7B, 0xB0, 0x20, 0xEF, 0xC9,
    ];
    #[test]
    fn screen_program() {
        let mut ram = [0; 49152];
        let Run { instructions, cycles, ula, cpu } = run(SCREEN_BIN, BLANK, &mut ram).unwrap();
        assert!(!cpu.halted);
        assert_eq!((instructions, cycles), (65_294, 397_931));
        assert_eq!(ula.border(), SpectrumColor::Blue);
        assert!(ram[..6144].iter().all(|&b| b == 0xAA));
        for (i, &attr) in ram[6144..6912].iter().enumerate() {
            assert_eq!(attr, 0x47 | ((i % 32 / 4) as u8) << 3);
        }
        let image = ppm(ram.first_chunk().unwrap()).unwrap();
        let pixels = image.strip_prefix(b"P6\n256 192\n255\n").unwrap();
        assert_eq!(pixels.len(), 256 * 192 * 3);
        for (i, pixel) in pixels.chunks_exact(3).enumerate() {
            let color = if i % 2 == 0 { 7 } else { i % 256 / 32 };
            assert_eq!(pixel, [2, 4, 1].map(|mask| if color & mask != 0 { 255 } else { 0 }));
        }
    }

    #[test]
    fn halt_with_rom_data() {
        let mut ram = [0; 49152];
        let mut rom = *BLANK;
        rom[0x3D00] = 0xA5;
        let code = [0x3A, 0, 0x3D, 0x32, 0, 0x40, 0xDD, 0x76, 0xFB];
        let result = run(&code, &rom, &mut ram).unwrap();
        assert_eq!((result.instructions, result.cycles, ram[0]), (3, 34, 0xA5));
        assert!(result.cpu.halted);
        assert_eq!(result.cpu.pc, 0x8008);
    }

    #[test]
    fn direct_loader_errors() {
        let mut ram = [0; 49152];
        assert!(run(&[], BLANK, &mut ram).is_err());
        assert!(run(&[0; 32769], BLANK, &mut ram).is_err());
        assert_eq!(
            run(&[0, 0xED, 1], BLANK, &mut ram).unwrap_err(),
            "unsupported opcode ED 01 at PC=8001"
        );
        assert!(run(&[0x18, 0xFE], BLANK, &mut ram).unwrap_err().contains("limit"));
    }
}

#[test]
#[ignore = "requires SPECTRUM_ROM and SPECTRUM_PAINT paths"]
fn paint_with_rom() {
    use devela_micros::SpectrumKey as K;
    let rom = fs::read(env::var_os("SPECTRUM_ROM").unwrap()).unwrap();
    let image = fs::read(env::var_os("SPECTRUM_PAINT").unwrap()).unwrap();
    let mut ram = [0; 49152];
    let mut guest = machine(&image, rom.as_slice().try_into().unwrap(), &mut ram).unwrap();
    for _ in 0..150 {
        assert!(advance(&mut guest).unwrap());
    }
    assert_eq!(guest.bus.ram[(S::ROM_FRAMES_ADDR - S::RAM_ADDR) as usize], 150);
    assert!(guest.cpu.halted);
    let initial = *guest.bus.screen();
    guest.bus.keys = SpectrumKeys::NONE.with(K::D).with(K::Space);
    for _ in 0..5 {
        assert!(advance(&mut guest).unwrap());
    }
    guest.bus.keys = SpectrumKeys::NONE;
    assert!(advance(&mut guest).unwrap());
    let painted = *guest.bus.screen();
    assert_ne!(painted, initial);
    assert!(advance(&mut guest).unwrap());
    assert_eq!(guest.bus.screen(), &painted);
}

#[test]
#[ignore = "requires the standard 48K SPECTRUM_ROM path"]
fn basic_with_rom() {
    use devela_micros::SpectrumKey as K;
    let rom = fs::read(env::var_os("SPECTRUM_ROM").unwrap()).unwrap();
    let mut ram = [0; 49152];
    let mut guest = boot(rom.as_slice().try_into().unwrap(), &mut ram);
    // FNV-1a fingerprints of independent SkoolKit screen snapshots (standard 48K ROM).
    fn fingerprint(screen: &Screen) -> u64 {
        screen
            .iter()
            .fold(0xCBF29CE484222325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100000001B3))
    }
    fn type_keys(guest: &mut Spectrum48Machine<'_>, keys: &[SpectrumKeys]) {
        for &keys in keys {
            guest.bus.keys = keys;
            for _ in 0..5 {
                guest.frame().unwrap();
            }
            guest.bus.keys = SpectrumKeys::NONE;
            for _ in 0..5 {
                guest.frame().unwrap();
            }
        }
    }
    for _ in 0..200 {
        guest.frame().unwrap();
    }
    assert_eq!(fingerprint(guest.bus.screen()), 0x2B5D602BF8BF9C93);
    let key = |k| SpectrumKeys::NONE.with(k);
    let print =
        [key(K::P), key(K::Num2), key(K::SymbolShift).with(K::K), key(K::Num3), key(K::Enter)];
    type_keys(&mut guest, &print);
    assert_eq!(fingerprint(guest.bus.screen()), 0x2C3437B5F5E73A37);
    // Store line 10, then execute it using RUN.
    type_keys(&mut guest, &[key(K::Num1), key(K::Num0)]);
    type_keys(&mut guest, &print);
    type_keys(&mut guest, &[key(K::R), key(K::Enter)]);
    assert_eq!(fingerprint(guest.bus.screen()), 0x4DD982C13E3AA6C9);
}
