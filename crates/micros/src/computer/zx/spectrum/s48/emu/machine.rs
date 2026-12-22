//
//! Instruction-boundary 48K timing.
//

use super::{S, Spectrum48Bus};
use crate::{SpectrumKeys, SpectrumUlaOut, Z80Cpu, Z80Unsupported};

/// CPU and borrowed bus, paced entirely in nominal guest T-states.
/// A frame starts with a 32-T-state INT pulse. No memory contention yet.
pub struct Spectrum48Machine<'a> {
    /// Guest registers.
    pub cpu: Z80Cpu,
    /// Memory, keyboard and ULA output.
    pub bus: Spectrum48Bus<'a>,
    phase: u32,
}

impl<'a> Spectrum48Machine<'a> {
    /// Starts at the leading edge of a frame interrupt.
    pub const fn new(cpu: Z80Cpu, bus: Spectrum48Bus<'a>) -> Self {
        Self { cpu, bus, phase: 0 }
    }

    /// Creates a cold-reset machine with a supplied ROM and zeroed RAM.
    ///
    /// The caller provides all memory. Starts at PC 0 with no keys held,
    /// default ULA output and the leading edge of a frame interrupt.
    /// The ROM performs its own initialization when the machine is stepped.
    pub fn boot(
        rom: &'a [u8; S::ROM_LEN as usize],
        ram: &'a mut [u8; S::RAM_LEN as usize],
    ) -> Self {
        ram.fill(0);
        let bus = Spectrum48Bus {
            rom,
            ram,
            keys: SpectrumKeys::NONE,
            tape: None,
            ula: SpectrumUlaOut::default(),
        };
        Self::new(Z80Cpu::default(), bus)
    }

    /// Current T-state offset in the video frame.
    pub const fn phase(&self) -> u32 {
        self.phase
    }

    /// Executes one interrupt acknowledge or instruction, returning whether
    /// the video frame ended. Excess T-states carry into the next frame.
    pub fn step(&mut self) -> Result<bool, Z80Unsupported> {
        let irq = if self.phase < 32 { self.cpu.interrupt(&mut self.bus, 0xFF) } else { 0 };
        let cost = if irq == 0 { self.cpu.step(&mut self.bus)? } else { irq };
        if let Some(tape) = &mut self.bus.tape {
            tape.advance(u32::from(cost));
        }
        self.phase += cost as u32;
        let end = self.phase >= S::FRAME_TSTATES;
        if end {
            self.phase -= S::FRAME_TSTATES;
        }
        Ok(end)
    }

    /// Runs through the next video frame boundary, including HALT wait cycles.
    pub fn frame(&mut self) -> Result<(), Z80Unsupported> {
        while !self.step()? {}
        Ok(())
    }
}

#[cfg(test)]
mod _test {
    use super::*;

    #[test]
    fn cold_boot() {
        let mut rom = [0; 16384];
        rom[..2].copy_from_slice(&[0x3E, 0x42]); // LD A, 42
        let mut ram = [0xFF; 49152];
        let mut machine = Spectrum48Machine::boot(&rom, &mut ram);
        assert!(machine.bus.ram.iter().all(|&b| b == 0));
        assert_eq!(machine.cpu, Z80Cpu::default());
        assert_eq!(machine.bus.keys, SpectrumKeys::NONE);
        assert_eq!(machine.bus.ula.to_u8(), SpectrumUlaOut::default().to_u8());
        assert_eq!(machine.phase(), 0);
        assert!(!machine.step().unwrap());
        assert_eq!((machine.cpu.a, machine.cpu.pc, machine.phase()), (0x42, 2, 7));
    }

    #[test]
    fn pulse_and_carry() {
        let mut rom = [0; 16384];
        rom[0x38..0x3A].copy_from_slice(&[0xFB, 0xC9]); // EI, RET
        let mut ram = [0; 49152];
        ram[..4].copy_from_slice(&[0x76, 0xC3, 0, 0x40]); // HALT, JP 4000
        let bus = Spectrum48Bus {
            rom: &rom,
            ram: &mut ram,
            keys: SpectrumKeys::NONE,
            tape: None,
            ula: SpectrumUlaOut::default(),
        };
        let cpu = Z80Cpu {
            pc: 0x4000,
            sp: 0x8000,
            im: 1,
            ..Default::default()
        };
        let mut machine = Spectrum48Machine::new(cpu, bus);
        for _ in 0..8 {
            machine.step().unwrap();
        }
        machine.cpu.iff1 = true;
        machine.step().unwrap();
        assert!(machine.cpu.halted); // pulse already ended
        machine.frame().unwrap();
        assert_eq!(machine.phase(), 0);
        machine.step().unwrap();
        assert_eq!((machine.cpu.pc, machine.phase()), (0x38, 13));
        machine.frame().unwrap();
        assert!(machine.cpu.halted);
        assert_eq!((machine.cpu.pc, machine.cpu.sp), (0x4001, 0x8000));
        // EI + RET finishes at T=27, so the still asserted line fires again.
        assert_eq!(machine.phase(), 0);
        machine.cpu.iff1 = false;
        machine.phase = S::FRAME_TSTATES - 3;
        assert!(machine.step().unwrap());
        assert_eq!(machine.phase(), 1);
    }
}
