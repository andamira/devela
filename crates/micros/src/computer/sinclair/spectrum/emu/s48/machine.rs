//
//! Instruction-boundary 48K timing.
//

use super::{S, Spectrum48Border, Spectrum48Bus};
use crate::SpectrumSound;
use crate::{SpectrumKeys, SpectrumUlaOut, Z80Bus, Z80Cpu, Z80Unsupported};

#[doc = crate::_tags!(hw state)]
/// CPU and borrowed bus, paced entirely in guest T-states.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", struct Spectrum48Machine),
    #[cfg(target_pointer_width = "32")]
    test_size_of(Spectrum48Machine<'_> = 112),
    #[cfg(target_pointer_width = "64")]
    test_size_of(Spectrum48Machine<'_> = 152),
}]
/// A frame starts with a 32-T-state INT pulse.
///
/// While the ULA draws the bitmap it delays the accesses to the lower 16 KiB of RAM
/// and to its port. The delays are added at the machine cycle where they happen.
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
        let bus = Spectrum48Bus {
            rom,
            ram,
            keys: SpectrumKeys::NONE,
            kempston: None,
            tape: None,
            ula: SpectrumUlaOut::default(),
        };
        let mut machine = Self::new(Z80Cpu::default(), bus);
        machine.reset();
        machine
    }

    /// Leaves the machine as in [`boot`][Self::boot], like turning it off and on.
    ///
    /// The tape stays as it is.
    pub fn reset(&mut self) {
        self.bus.ram.fill(0);
        (self.bus.keys, self.bus.ula) = (SpectrumKeys::NONE, SpectrumUlaOut::default());
        (self.cpu, self.phase) = (Z80Cpu::default(), 0);
    }

    /// Current T-state offset in the video frame.
    pub const fn phase(&self) -> u32 {
        self.phase
    }
    /// Sets the T-state offset in the video frame.
    pub(super) const fn set_phase(&mut self, phase: u32) {
        self.phase = phase;
    }

    /// Executes one interrupt acknowledge or instruction, returning whether
    /// the video frame ended. Excess T-states carry into the next frame.
    pub fn step(&mut self) -> Result<bool, Z80Unsupported> {
        let mut bus = ContendedBus { bus: &mut self.bus, now: self.phase };
        let irq = if self.phase < 32 { self.cpu.interrupt(&mut bus, 0xFF) } else { 0 };
        if irq == 0 {
            self.cpu.step(&mut bus)?;
        }
        let now = bus.now;
        if let Some(tape) = &mut self.bus.tape {
            tape.advance(now - self.phase);
        }
        self.phase = now;
        let end = self.phase >= S::FRAME_TSTATES;
        if end {
            self.phase -= S::FRAME_TSTATES;
        }
        Ok(end)
    }

    /// Executes one step and captures the border latch over its guest T-states.
    ///
    /// Start capture with the current ULA border color, then use the same
    /// capture for consecutive steps. A new OUT value takes effect at the
    /// end of the instruction, not at an individually timed I/O bus cycle.
    pub fn step_with_border(
        &mut self,
        border: &mut Spectrum48Border,
    ) -> Result<bool, Z80Unsupported> {
        let (phase, color) = (self.phase, self.bus.ula.border());
        let (end, elapsed) = self.timed_step()?;
        border.record(phase, elapsed, color);
        Ok(end)
    }
    /// Executes one step, also returning how many T-states it took.
    fn timed_step(&mut self) -> Result<(bool, u32), Z80Unsupported> {
        let phase = self.phase;
        let end = self.step()?;
        let elapsed = if end { S::FRAME_TSTATES - phase + self.phase } else { self.phase - phase };
        Ok((end, elapsed))
    }

    /// Runs to the next frame boundary, capturing a completed border raster.
    pub fn frame_with_border(
        &mut self,
        border: &mut Spectrum48Border,
    ) -> Result<(), Z80Unsupported> {
        while !self.step_with_border(border)? {}
        Ok(())
    }

    /// Executes one step and adds the level of the speaker over its T-states.
    ///
    /// Like the border, it changes at the end of the instruction.
    pub fn step_with_sound(&mut self, sound: &mut SpectrumSound) -> Result<bool, Z80Unsupported> {
        let level = self.bus.sound_level();
        let (end, elapsed) = self.timed_step()?;
        sound.add(level, elapsed);
        Ok(end)
    }
    /// Runs to the next frame boundary, adding its sound.
    pub fn frame_with_sound(&mut self, sound: &mut SpectrumSound) -> Result<(), Z80Unsupported> {
        while !self.step_with_sound(sound)? {}
        Ok(())
    }

    /// Runs through the next video frame boundary, including HALT wait cycles.
    pub fn frame(&mut self) -> Result<(), Z80Unsupported> {
        while !self.step()? {}
        Ok(())
    }
}

/// The machine bus during an instruction, keeping time and adding the ULA delays.
struct ContendedBus<'b, 'a> {
    bus: &'b mut Spectrum48Bus<'a>,
    /// T-states since the start of the frame.
    now: u32,
}
impl ContendedBus<'_, '_> {
    /// The first T-state that can be delayed, one before the first pixel is drawn.
    const START: u32 = 14_335;
    const LINE: u32 = 224;

    /// Whether the address is in the RAM shared with the ULA.
    const fn is_contended(address: u16) -> bool {
        address >> 14 == 1
    }
    /// The wait of a contended access starting at the given T-state.
    ///
    /// In each line the ULA reads the bitmap during 128 T-states, in groups of 8.
    const fn delay(now: u32) -> u32 {
        let t = now.wrapping_sub(Self::START);
        if t < 192 * Self::LINE && t % Self::LINE < 128 {
            6_u32.saturating_sub(t % 8)
        } else {
            0
        }
    }
    /// Waits for the ULA, if the access is contended, and lets the T-states pass.
    fn pass(&mut self, contended: bool, tstates: u8) {
        if contended {
            self.now += Self::delay(self.now);
        }
        self.now += u32::from(tstates);
    }
    /// Ports are delayed for having an address like the shared RAM, and for being of the ULA.
    fn pass_port(&mut self, port: u16) {
        let (contended, ula) = (Self::is_contended(port), port & 1 == 0);
        self.pass(contended, 1);
        if contended && !ula {
            for _ in 0..3 {
                self.pass(true, 1);
            }
        } else {
            self.pass(ula, 3);
        }
    }
}
impl Z80Bus for ContendedBus<'_, '_> {
    fn read(&mut self, address: u16) -> u8 {
        self.pass(Self::is_contended(address), 3);
        self.bus.read(address)
    }
    fn fetch(&mut self, address: u16) -> u8 {
        self.pass(Self::is_contended(address), 4);
        self.bus.fetch(address)
    }
    fn idle(&mut self, address: u16, tstates: u8) {
        for _ in 0..tstates {
            self.pass(Self::is_contended(address), 1);
        }
    }
    fn write(&mut self, address: u16, value: u8) {
        self.pass(Self::is_contended(address), 3);
        self.bus.write(address, value);
    }
    fn input(&mut self, port: u16) -> u8 {
        self.pass_port(port);
        self.bus.input(port)
    }
    fn output(&mut self, port: u16, value: u8) {
        self.pass_port(port);
        self.bus.output(port, value);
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
        machine.bus.ram[5] = 1;
        machine.step().unwrap();
        assert_ne!((machine.cpu, machine.phase), (Z80Cpu::default(), 0));
        machine.reset();
        assert_eq!((machine.cpu, machine.phase), (Z80Cpu::default(), 0));
        assert!(machine.bus.ram.iter().all(|&b| b == 0));
        assert_eq!(machine.phase(), 0);
        assert!(!machine.step().unwrap());
        assert_eq!((machine.cpu.a, machine.cpu.pc, machine.phase()), (0x42, 2, 7));
    }
    #[test]
    fn border_output_timing() {
        use crate::SpectrumColor::{Black, Blue, Yellow};
        let mut rom = [0; 16384];
        // LD A,1; OUT (FE),A; LD A,6; OUT (FE),A
        rom[..8].copy_from_slice(&[0x3E, 1, 0xD3, 0xFE, 0x3E, 6, 0xD3, 0xFE]);
        let mut ram = [0; 49152];
        let mut machine = Spectrum48Machine::boot(&rom, &mut ram);
        machine.phase = 14304;
        let mut border = Spectrum48Border::new(Black);
        machine.frame_with_border(&mut border).unwrap();
        let frame = border.completed();
        assert_eq!(frame.color_at(-32, 0), Some(Black));
        assert_eq!(frame.color_at(-24, 0), Some(Blue));
        assert_eq!(frame.color_at(0, 0), Some(Blue));
        assert_eq!(frame.color_at(8, 0), Some(Blue)); // the ULA delays its port 4 T-states
        assert_eq!(frame.color_at(16, 0), Some(Yellow));
        assert_eq!(frame.color_at(-32, 1), Some(Yellow));
    }
    #[test]
    fn speaker() {
        let mut rom = [0; 16384];
        // LD A,16; loop: XOR 16; OUT (FE),A; LD B,250; DJNZ; JR loop
        let code = [0x3E, 16, 0xEE, 16, 0xD3, 0xFE, 6, 250, 0x10, 0xFE, 0x18, 0xF6];
        rom[..code.len()].copy_from_slice(&code);
        let mut ram = [0; 49152];
        let mut machine = Spectrum48Machine::boot(&rom, &mut ram);
        let mut sound = SpectrumSound::new(48_000).unwrap();
        let (mut samples, mut buf) = ([0; 48_000], [0; 1000]);
        let mut len = 0;
        for _ in 0..50 {
            machine.frame_with_sound(&mut sound).unwrap();
            let read = sound.read(&mut buf);
            samples[len..][..read].copy_from_slice(&buf[..read]);
            len += read;
        }
        assert_eq!(len, 50 * 69_888 * 48 / 3500);
        // 3282 T-states for each change, and a few more for the delays of the port
        // once it's centered, in the second half
        let half = samples[len / 2..len].windows(2);
        let crossings = half.filter(|s| (s[0] < 0) != (s[1] < 0)).count();
        assert!((530..=533).contains(&crossings), "{crossings}");
        let highest = *samples[len / 2..len].iter().max().unwrap();
        assert!((11_000..13_500).contains(&highest), "{highest}"); // 12% over each step
    }
    #[test]
    fn pulse_and_carry() {
        let mut rom = [0; 16384];
        rom[0x38..0x3A].copy_from_slice(&[0xFB, 0xC9]); // EI, RET
        let mut ram = [0; 49152];
        ram[0x4000..0x4004].copy_from_slice(&[0x76, 0xC3, 0, 0x80]); // HALT, JP 8000
        let bus = Spectrum48Bus {
            rom: &rom,
            ram: &mut ram,
            keys: SpectrumKeys::NONE,
            kempston: None,
            tape: None,
            ula: SpectrumUlaOut::default(),
        };
        let cpu = Z80Cpu {
            pc: 0x8000,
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
        assert_eq!((machine.cpu.pc, machine.cpu.sp), (0x8001, 0x8000));
        // EI + RET finishes at T=27, so the still asserted line fires again.
        assert_eq!(machine.phase(), 0);
        machine.cpu.iff1 = false;
        machine.phase = S::FRAME_TSTATES - 3;
        assert!(machine.step().unwrap());
        assert_eq!(machine.phase(), 1);
    }

    /// Runs one instruction at the given address and T-state, returning its duration.
    fn duration(code: &[u8], pc: u16, phase: u32, cpu: Z80Cpu) -> u32 {
        let (rom, mut ram) = ([0; 16384], [0; 49152]);
        let mut machine = Spectrum48Machine::boot(&rom, &mut ram);
        machine.bus.ram[(pc - 0x4000) as usize..][..code.len()].copy_from_slice(code);
        (machine.cpu, machine.phase) = (Z80Cpu { pc, ..cpu }, phase);
        machine.step().unwrap();
        machine.phase - phase
    }
    #[test]
    fn contention_pattern() {
        let cpu = Z80Cpu::default();
        let nop = |phase| duration(&[0], 0x4000, phase, cpu) - 4;
        // before, and in the 8 T-states of each group
        assert_eq!(nop(14334), 0);
        for (i, wait) in [6, 5, 4, 3, 2, 1, 0, 0, 6].into_iter().enumerate() {
            assert_eq!(nop(14335 + i as u32), wait);
            assert_eq!(nop(14335 + 191 * 224 + i as u32), wait);
        }
        // in the border at the right, and below the bitmap
        assert_eq!([nop(14335 + 127), nop(14335 + 128), nop(14335 + 224)], [0, 0, 6]);
        assert_eq!(nop(14335 + 192 * 224), 0);
        // only between 0x4000 and 0x7FFF
        assert_eq!(duration(&[0], 0x7FFF, 14335, cpu), 10);
        assert_eq!(duration(&[0], 0x8000, 14335, cpu), 4);
    }
    #[test]
    #[allow(clippy::identity_op, reason = "shows the waits of zero")]
    fn contention_by_machine_cycle() {
        // Each contended cycle is written as (wait + duration).
        // PUSH BC in fast memory, with the stack in both.
        let push = |sp| duration(&[0xC5], 0x8000, 14335, Z80Cpu { sp, ..Default::default() });
        assert_eq!([push(0xFFFF), push(0x8000)], [11, 5 + (1 + 3) + (5 + 3)]);
        // ADD HL,BC only has the refresh address in the bus, for 7 T-states.
        let add = |i| duration(&[9], 0x8000, 14335, Z80Cpu { i, ..Default::default() });
        assert_eq!([add(0x3F), add(0x40)], [11, 4 + (2 + 1) + 3 * ((0 + 1) + (6 + 1))]);
        // OUT (C),B, with the port cycle starting with a group.
        let out =
            |b, c| duration(&[0xED, 0x41], 0x8000, 14335, Z80Cpu { b, c, ..Default::default() });
        assert_eq!(out(0x80, 0xFF), 12); // neither
        assert_eq!(out(0x80, 0xFE), 8 + 1 + (5 + 3)); // ULA
        assert_eq!(out(0x40, 0xFE), 8 + (6 + 1) + (0 + 3)); // both
        assert_eq!(out(0x40, 0xFF), 8 + 2 * ((6 + 1) + (0 + 1))); // like RAM
    }
}
