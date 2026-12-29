//
//! Spectrum executable regression tests.
//

use super::{
    export::{Export, Screen, png, ppm, save_picture},
    host::prelude::*,
    program::{BLANK, BUILTIN, Run, has_returned, machine, run},
    volume::Volume,
};
use devela::{AudioChannels, Crc, PcmSample, PcmSpec, PcmWav, Zlib};
use devela_micros::{ComputerSpectrum48 as S, Spectrum48Machine, SpectrumColor, SpectrumKeys};
use devela_micros::{Spectrum48BorderFrame, Spectrum48Picture};
use std::{env, fs};

// CODE block from examples/computer/sinclair/spectrum48/demo/screen.tap.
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
fn saved_pictures() {
    let mut screen = [0; S::SCREEN_LEN as usize];
    screen[0] = 0x80;
    screen[6144] = 0b0100_0010; // bright red ink over black
    let mut picture = Spectrum48Picture::new();
    picture.draw(&screen, &Spectrum48BorderFrame::new(SpectrumColor::Blue), false);
    for border in [[0, 0], [32, 24]] {
        let image = png(&picture, border).unwrap();
        // the header, and where each chunk should be
        assert_eq!(&image[..8], b"\x89PNG\r\n\x1a\n");
        let (mut chunks, mut rest) = (vec![], &image[8..]);
        while let [a, b, c, d, more @ ..] = rest {
            let len = u32::from_be_bytes([*a, *b, *c, *d]) as usize;
            let (chunk, more) = more.split_at(4 + len);
            assert_eq!(more[..4], Crc::<u32>::checksum_bytes(chunk).to_be_bytes());
            chunks.push(chunk.split_at(4));
            rest = &more[4..];
        }
        let names: Vec<_> = chunks.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, [b"IHDR", b"PLTE", b"IDAT", b"IEND"]);
        let [w, h] = [256 + border[0] * 2, 192 + border[1] * 2].map(usize::from);
        assert_eq!(chunks[0].1[..8], [0, 0, (w >> 8) as u8, w as u8, 0, 0, 0, h as u8]);
        assert_eq!(chunks[1].1[30..33], [255, 0, 0]);
        let mut rows = vec![1; (w / 2 + 1) * h];
        assert_eq!(Zlib::decode_from_slice(chunks[2].1, &mut rows), Ok(rows.len()));
        // the first pixel of the screen is in the higher half
        let (x, y) = (usize::from(border[0]), usize::from(border[1]));
        assert_eq!(rows[y * (w / 2 + 1) + 1 + x / 2], 0xA8);
        assert_eq!(rows[..2], [0, if x == 0 { 0xA8 } else { 0x11 }]);
    }
    // each one with its name
    let dir = env::temp_dir().join(format!("devela-pictures-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let name = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    for expected in ["a.b-001.png", "a.b-002.png"] {
        let saved = save_picture(&name("a.b.tap"), &picture, [0; 2]);
        assert_eq!(saved, Ok(name(expected)));
        assert!(fs::read(name(expected)).unwrap().len() < 2000);
    }
    assert!(save_picture(&name("none/a"), &picture, [0; 2]).is_err());
    fs::remove_dir_all(dir).unwrap();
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

#[test]
fn exported_sound() {
    let path = env::temp_dir().join(format!("devela-sound-{}.wav", std::process::id()));
    // LD A,16; LD C,200
    // loop: XOR 16; OUT (FE),A; LD B,250; DJNZ; DEC C; JR NZ,loop; RET
    #[rustfmt::skip]
    let code = [
        0x3E, 16, 0x0E, 200,
        0xEE, 16, 0xD3, 0xFE, 6, 250, 0x10, 0xFE, 0x0D, 0x20, 0xF5, 0xC9,
    ];
    let mut ram = [0; 49152];
    let mut guest = machine(&code, BLANK, &mut ram).unwrap();
    guest.cpu.iff1 = false; // there isn't a ROM to handle the interrupts
    let mut export =
        Export::new(path.to_str().unwrap(), Volume::from_text("100").unwrap()).unwrap();
    let mut frames = 0_usize;
    while export.frame(&mut guest, has_returned).unwrap() {
        frames += 1;
    }
    assert_eq!(frames, 9);
    export.save(guest.bus.screen()).unwrap();
    let file = PcmWav::from_vec(fs::read(&path).unwrap()).unwrap();
    let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Mono, 48_000);
    assert_eq!(file.spec().unwrap(), spec);
    let whole = |frames| frames * 69_888 * 48 / 3500;
    assert!((whole(frames)..whole(frames + 1)).contains(&file.frames()));
    let samples = file.data_bytes().chunks(2).map(|s| i16::from_le_bytes([s[0], s[1]]));
    assert!(samples.max().unwrap() > 9_000);
    fs::remove_file(path).unwrap();
    assert!(["a.txt", "wav"].iter().all(|path| Export::new(path, Volume::default()).is_err()));
}

#[test]
#[ignore = "requires SPECTRUM_ROM and SPECTRUM_PAINT paths"]
fn paint_with_rom() {
    use devela_micros::SpectrumKey as K;
    let rom = fs::read(env::var_os("SPECTRUM_ROM").unwrap()).unwrap();
    let image = fs::read(env::var_os("SPECTRUM_PAINT").unwrap()).unwrap();
    let mut ram = [0; 49152];
    let mut guest = machine(&image, rom.as_slice().try_into().unwrap(), &mut ram).unwrap();
    let mut export = Export::new("a.scr", Volume::default()).unwrap();
    for _ in 0..150 {
        assert!(export.frame(&mut guest, has_returned).unwrap());
    }
    assert_eq!(guest.bus.ram[(S::ROM_FRAMES_ADDR - S::RAM_ADDR) as usize], 150);
    assert!(guest.cpu.halted);
    let initial = *guest.bus.screen();
    guest.bus.keys = SpectrumKeys::NONE.with(K::D).with(K::Space);
    for _ in 0..5 {
        assert!(export.frame(&mut guest, has_returned).unwrap());
    }
    guest.bus.keys = SpectrumKeys::NONE;
    assert!(export.frame(&mut guest, has_returned).unwrap());
    let painted = *guest.bus.screen();
    assert_ne!(painted, initial);
    assert!(export.frame(&mut guest, has_returned).unwrap());
    assert_eq!(guest.bus.screen(), &painted);
}

#[test]
#[cfg_attr(not(feature = "emu_roms"), ignore = "requires the feature emu_roms")]
fn basic_with_rom() {
    use devela_micros::SpectrumKey as K;
    let Some(rom) = BUILTIN else { return }; // the package in crates.io has none
    let mut ram = [0; 49152];
    let mut guest = Spectrum48Machine::boot(rom, &mut ram);
    // FNV-1a fingerprints of independent SkoolKit screen snapshots (standard 48K ROM).
    fn fingerprint(screen: &Screen) -> u64 {
        screen
            .iter()
            .fold(0xCBF29CE484222325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100000001B3))
    }
    for _ in 0..200 {
        guest.frame().unwrap();
    }
    assert_eq!(fingerprint(guest.bus.screen()), 0x2B5D602BF8BF9C93);
    let key = |k| SpectrumKeys::NONE.with(k);
    let print =
        [key(K::P), key(K::Num2), key(K::SymbolShift).with(K::K), key(K::Num3), key(K::Enter)];
    guest.type_keys(&print).unwrap();
    assert_eq!(fingerprint(guest.bus.screen()), 0x2C3437B5F5E73A37);
    // Store line 10, then execute it using RUN.
    guest.type_keys(&[key(K::Num1), key(K::Num0)]).unwrap();
    guest.type_keys(&print).unwrap();
    guest.type_keys(&[key(K::R), key(K::Enter)]).unwrap();
    assert_eq!(fingerprint(guest.bus.screen()), 0x4DD982C13E3AA6C9);
}

#[test]
#[cfg_attr(not(feature = "emu_roms"), ignore = "requires the feature emu_roms")]
fn tape_with_rom() {
    check_tape_with_rom(false, false);
}

#[test]
#[cfg_attr(not(feature = "emu_roms"), ignore = "requires the feature emu_roms")]
fn auto_tape_with_rom() {
    check_tape_with_rom(true, false);
    check_tape_with_rom(true, true);
}

fn check_tape_with_rom(auto: bool, trailing: bool) {
    use devela_micros::{Spectrum48Border, SpectrumTape};

    // Same BASIC loader as mk-spectrum-tap.py, with a tiny observable payload.
    // 10 CLEAR VAL "32767":LOAD "" CODE:RANDOMIZE USR VAL "32768"
    let basic = b"\x00\x0A\x1A\x00\xFD\xB0\"32767\":\xEF\"\"\xAF:\xF9\xC0\xB0\"32768\"\r";
    let code = [0x3E, 0xA5, 0x32, 0x00, 0x90, 0x76, 0x18, 0xFD]; // LD (9000),A; HALT loop
    fn block(tape: &mut Vec<u8>, flag: u8, data: &[u8]) {
        tape.extend_from_slice(&((data.len() + 2) as u16).to_le_bytes());
        tape.push(flag);
        tape.extend_from_slice(data);
        tape.push(data.iter().fold(flag, |a, b| a ^ b));
    }
    fn header(tape: &mut Vec<u8>, kind: u8, len: u16, p1: u16, p2: u16) {
        let mut data = vec![kind];
        data.extend_from_slice(b"TEST      ");
        for v in [len, p1, p2] {
            data.extend_from_slice(&v.to_le_bytes());
        }
        block(tape, 0, &data);
    }
    let mut image = Vec::new();
    header(&mut image, 0, basic.len() as u16, 10, basic.len() as u16);
    block(&mut image, 0xFF, basic);
    header(&mut image, 3, code.len() as u16, 0x8000, 0x8000);
    block(&mut image, 0xFF, &code);
    let Some(rom) = BUILTIN else { return }; // the package in crates.io has none
    // Verify that the ROM rejects the very same tape if the checksum is corrupted.
    for corrupt in [false, true] {
        let mut image = image.clone();
        if corrupt {
            *image.last_mut().unwrap() ^= 1;
        }
        // A second, unrelated file should stay on the tape until requested.
        if trailing {
            header(&mut image, 3, 1, 0x9000, 0x9000);
            block(&mut image, 0xFF, &[0xFF]);
        }
        let mut ram = [0; 49152];
        let mut guest = Spectrum48Machine::boot(rom, &mut ram);
        guest.bus.tape = Some(SpectrumTape::new(&image).unwrap());
        if auto {
            guest.bus.tape.as_mut().unwrap().set_auto_play(true);
            for _ in 0..200 {
                guest.frame().unwrap();
                assert!(!guest.bus.tape.as_ref().unwrap().is_playing());
            }
        }
        guest.type_load().unwrap();
        if !auto {
            guest.bus.tape.as_mut().unwrap().play();
        }

        let mut raster = Spectrum48Border::new(guest.bus.ula.border());
        let mut saw_pilot = false;
        let mut saw_data = false;
        for _ in 0..1200 {
            if auto && !trailing && !corrupt {
                guest.frame_with_border(&mut raster).unwrap();
                // Both loading colors must coexist in a single frame, with
                // multiple transitions down a visible side of the border.
                let mut colors = 0u8;
                let mut changes = 0;
                let mut last = None;
                for y in -24..216 {
                    let color = raster.completed().color_at(-24, y).unwrap();
                    colors |= 1 << color as u8;
                    changes += usize::from(last.is_some_and(|c| c != color));
                    last = Some(color);
                }
                let pair = |a: SpectrumColor, b: SpectrumColor| {
                    let mask = (1 << a as u8) | (1 << b as u8);
                    colors & mask == mask && changes >= 5
                };
                saw_pilot |= pair(SpectrumColor::Red, SpectrumColor::Cyan);
                saw_data |= pair(SpectrumColor::Blue, SpectrumColor::Yellow);
            } else {
                guest.frame().unwrap();
            }
        }
        if auto && !trailing && !corrupt {
            assert!(saw_pilot, "missing red/cyan pilot stripes");
            assert!(saw_data, "missing blue/yellow data stripes");
        }
        let tape = guest.bus.tape.as_ref().unwrap();
        assert_eq!(tape.is_finished(), !trailing);
        assert!(!tape.is_playing());
        assert_eq!(&guest.bus.ram[0x4000..0x4000 + code.len()], &code);
        assert_eq!(guest.bus.ram[0x5000], if corrupt { 0 } else { 0xA5 });
    }
}
