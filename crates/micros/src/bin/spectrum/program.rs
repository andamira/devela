//
//! Direct execution of raw programs, with a synthetic caller.
//

use devela::is;
use devela_micros::{
    ComputerSpectrum48 as S, Spectrum48Border, Spectrum48Bus, Spectrum48Machine, SpectrumKeys,
    SpectrumUlaOut, Z80Cpu,
};

// Simulate a caller just below the image, with a zero return address.
// Frame modes also execute the ROM interrupt service routine.
pub(super) type Rom = [u8; S::ROM_LEN as usize];
pub(super) const BLANK: &Rom = &[0; S::ROM_LEN as usize];
/// The ROM inside the executable, if any.
#[cfg(feature = "spectrum48_rom")]
pub(super) const BUILTIN: Option<&Rom> = Some(S::ROM);
#[cfg(not(feature = "spectrum48_rom"))]
pub(super) const BUILTIN: Option<&Rom> = None;

#[derive(Debug)]
pub(super) struct Run {
    pub(super) instructions: u64,
    pub(super) cycles: u64,
    pub(super) ula: SpectrumUlaOut,
    pub(super) cpu: Z80Cpu,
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

// Direct USR entry. Supply only the ROM keyboard workspace needed before
// the first interrupt. The ROM itself scans keys and updates FRAMES.
pub(super) fn machine<'a>(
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
        tape: None,
        ula: SpectrumUlaOut::default(),
    };
    Ok(Spectrum48Machine::new(cpu, bus))
}

// Stop when the synthetic caller regains control, even partway through a frame.
pub(super) fn advance(machine: &mut Spectrum48Machine<'_>) -> Result<bool, String> {
    advance_inner(machine, None)
}

#[cfg(all(feature = "spectrum_x11", target_os = "linux"))]
pub(super) fn advance_with_border(
    machine: &mut Spectrum48Machine<'_>,
    border: &mut Spectrum48Border,
) -> Result<bool, String> {
    advance_inner(machine, Some(border))
}

fn advance_inner(
    machine: &mut Spectrum48Machine<'_>,
    mut border: Option<&mut Spectrum48Border>,
) -> Result<bool, String> {
    loop {
        let end = match border.as_deref_mut() {
            Some(border) => machine.step_with_border(border),
            None => machine.step(),
        }
        .map_err(|e| e.to_string())?;
        is! { machine.cpu.pc == 0 && machine.cpu.sp == ENTRY, return Ok(false) }
        is! { end, return Ok(true) }
    }
}

pub(super) fn run(
    image: &[u8],
    rom: &Rom,
    ram: &mut [u8; S::RAM_LEN as usize],
) -> Result<Run, String> {
    load(image, ram)?;
    let mut bus = Spectrum48Bus {
        rom,
        ram,
        keys: SpectrumKeys::NONE,
        tape: None,
        ula: SpectrumUlaOut::default(),
    };
    let mut cpu = Z80Cpu { pc: ENTRY, sp: ENTRY - 2, ..Default::default() };
    let mut cycles = 0;
    for count in 1..=1_000_000 {
        if cpu.pc < S::RAM_ADDR {
            return Err(format!("ROM execution unsupported at PC={:04X}", cpu.pc));
        }
        let cost = cpu.step(&mut bus).map_err(|e| e.to_string())?;
        cycles += u64::from(cost);
        if cpu.halted || (cpu.pc == 0 && cpu.sp == ENTRY) {
            return Ok(Run { instructions: count, cycles, ula: bus.ula, cpu });
        }
    }
    Err(format!("instruction limit reached at PC={:04X}", cpu.pc))
}
