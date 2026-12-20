//
//! Decode a .scr display file or run a .bin at 0x8000 until return or HALT.
//! With spectrum_x11 on Linux, omit the output to view the display (Esc closes).
//! Usage: spectrum [--rom 48.rom] INPUT.bin|INPUT.scr [OUTPUT.ppm|OUTPUT.scr]
//

use devela_micros::{ComputerSpectrum48 as S, Spectrum48Bus, SpectrumKeys, SpectrumUlaOut, Z80Cpu, devela::Pnm};
use std::{env, fs, path::PathBuf};

#[cfg(all(feature = "spectrum_x11", target_os = "linux"))]
mod x11;

type Screen = [u8; S::SCREEN_LEN as usize];

// Simulate a caller just below the image, with a zero return address.
// The optional ROM supplies data (e.g. glyphs). We still enter directly in RAM.
type Rom = [u8; S::ROM_LEN as usize];
const BLANK: &Rom = &[0; S::ROM_LEN as usize];

#[derive(Debug)]
struct Run {
    instructions: u64,
    cycles: u64,
    ula: SpectrumUlaOut,
    cpu: Z80Cpu,
}

fn run(image: &[u8], rom: &Rom, ram: &mut [u8; S::RAM_LEN as usize]) -> Result<Run, String> {
    const ENTRY: u16 = S::UNCONTENDED_RAM_ADDR;
    if image.is_empty() || image.len() > S::UNCONTENDED_RAM_LEN as usize {
        return Err("expected 1..=32768 bytes of raw code".into());
    }
    ram.fill(0);
    let offset = (ENTRY - S::RAM_ADDR) as usize;
    ram[offset..offset + image.len()].copy_from_slice(image);
    let mut bus = Spectrum48Bus { rom, ram, keys: SpectrumKeys::NONE, ula: SpectrumUlaOut::default() };
    let mut cpu = Z80Cpu { pc: ENTRY, sp: ENTRY - 2, ..Default::default() };
    let mut cycles = 0;
    for count in 1..=1_000_000 {
        if cpu.pc < S::RAM_ADDR {
            return Err(format!("ROM execution unsupported at PC={:04X}", cpu.pc));
        }
        let cost = cpu.step(&mut bus).map_err(|e| {
            let suffix = e.second.map_or(String::new(), |v| format!(" {v:02X}"));
            format!("unsupported opcode {:02X}{suffix} at PC={:04X}", e.opcode, e.pc)
        })?;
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

fn main() -> Result<(), String> {
    let paths: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    let (rom_path, paths) = match paths.as_slice() {
        [flag, file, rest @ ..] if flag == "--rom" => (Some(file), rest),
        [flag] if flag == "--rom" => return Err("expected --rom FILE INPUT [OUTPUT]".into()),
        paths => (None, paths),
    };
    let (input, output) = match paths {
        [input, output] if input == output => return Err("choose a separate output file".into()),
        [input, output] => (input, Some(output)),
        [input] => (input, None),
        _ => {
            return Err(
                "usage: spectrum [--rom 48.rom] INPUT.bin|INPUT.scr [OUTPUT.ppm|OUTPUT.scr]".into(),
            );
        }
    };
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
