//
//! Instruction-level Z80 interpreter. Only a subset is implemented.
//

mod alu;
mod execute;

/// Memory and I/O operations used by the current instruction subset.
pub trait Z80Bus {
    /// Reads a byte, including opcode and operand fetches.
    fn read(&mut self, address: u16) -> u8;
    /// Writes a byte.
    fn write(&mut self, address: u16, value: u8);
    /// Writes to the full 16-bit I/O address.
    fn output(&mut self, port: u16, value: u8);
}

/// An unimplemented instruction, with the original fetch address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Z80Unsupported {
    /// Address of the first byte.
    pub pc: u16,
    /// First byte.
    pub opcode: u8,
    /// Second byte for prefixed instructions.
    pub second: Option<u8>,
}

/// Main registers for the implemented Z80 subset. Default zeroes all registers.
/// Interrupts, alternate registers, refresh and indexed operations are pending.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct Z80Cpu {
    pub a: u8,
    pub f: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub pc: u16,
    pub sp: u16,
    /// HALT is active. PC already points to the instruction that will resume.
    pub halted: bool,
}

#[cfg(test)]
mod _test {
    use super::*;

    struct Bus([u8; 65536], Option<(u16, u8)>);
    #[rustfmt::skip]
    impl Z80Bus for Bus {
        fn read(&mut self, a: u16) -> u8 { self.0[a as usize] }
        fn write(&mut self, a: u16, v: u8) { self.0[a as usize] = v; }
        fn output(&mut self, p: u16, v: u8) { self.1 = Some((p, v)); }
    }

    #[test]
    fn flags_and_branch() {
        let mut bus = Bus([0; 65536], None);
        bus.0[..6].copy_from_slice(&[0xDE, 0x7F, 0x30, 0xFC, 0xAF, 0]);
        let mut cpu = Z80Cpu { f: 1, ..Default::default() };
        assert_eq!(cpu.step(&mut bus), Ok(7));
        assert_eq!((cpu.a, cpu.f), (0x80, 0x93));
        assert_eq!(cpu.step(&mut bus), Ok(7));
        assert_eq!(cpu.step(&mut bus), Ok(4));
        assert_eq!((cpu.a, cpu.f), (0, 0x44));
        cpu.pc = 2;
        assert_eq!(cpu.step(&mut bus), Ok(12));
        assert_eq!(cpu.pc, 0);
        cpu.a = 0x80;
        assert_eq!(cpu.step(&mut bus), Ok(7));
        assert_eq!((cpu.a, cpu.f), (1, 0x16));
    }

    #[test]
    fn wrapping_fetch_and_trap() {
        let mut bus = Bus([0; 65536], None);
        let mut cpu = Z80Cpu {
            pc: 0xFFFF,
            a: 3,
            b: 0x81,
            c: 0xFE,
            ..Default::default()
        };
        bus.0[65535] = 0xED;
        let before = cpu;
        assert_eq!(
            cpu.step(&mut bus),
            Err(Z80Unsupported { pc: 65535, opcode: 0xED, second: Some(0) })
        );
        assert_eq!(cpu, before);
        bus.0[0] = 0x79;
        assert_eq!(cpu.step(&mut bus), Ok(12));
        assert_eq!(bus.1, Some((0x81FE, 3)));
        assert_eq!(cpu.pc, 1);
        bus.0[1] = 0xFB;
        assert!(cpu.step(&mut bus).is_err());
        assert_eq!(cpu.pc, 1);
    }

    #[test]
    fn stack_wrap_and_halt() {
        let mut bus = Bus([0; 65536], None);
        let mut cpu = Z80Cpu { pc: 0x8000, sp: 1, ..Default::default() };
        bus.0[0x8000..0x8005].copy_from_slice(&[0xCD, 4, 0x80, 0x76, 0xC9]);
        assert_eq!(cpu.step(&mut bus), Ok(17));
        assert_eq!((cpu.sp, bus.0[65535], bus.0[0]), (65535, 3, 0x80));
        assert_eq!(cpu.step(&mut bus), Ok(10));
        assert_eq!((cpu.pc, cpu.sp), (0x8003, 1));
        assert_eq!(cpu.step(&mut bus), Ok(4));
        assert!(cpu.halted);
        let halted = cpu;
        assert_eq!(cpu.step(&mut bus), Ok(4));
        assert_eq!(cpu, halted);
    }

    #[test]
    fn alu_edges() {
        let mut bus = Bus([0; 65536], None);
        for (op, a, f, rhs, result, flags) in [
            (0xC6, 0x7F, 1, 1, 0x80, 0x94),    // ADD overflow
            (0xCE, 0xFF, 1, 0, 0, 0x51),       // ADC carry
            (0xFE, 0x28, 0, 0x28, 0x28, 0x6A), // CP preserves A
            (0x3D, 0x80, 1, 0, 0x7F, 0x3F),    // DEC preserves carry
            (0x3C, 0xFF, 1, 0, 0, 0x51),
            (0xCB, 1, 0, 0x3F, 0, 0x45), // SRL
        ] {
            let mut cpu = Z80Cpu { a, f, ..Default::default() };
            bus.0[..2].copy_from_slice(&[op, rhs]);
            cpu.step(&mut bus).unwrap();
            assert_eq!((cpu.a, cpu.f), (result, flags));
        }
    }

    #[test]
    fn pair_transfers() {
        let mut bus = Bus([0; 65536], None);
        let mut cpu = Z80Cpu {
            pc: 8,
            h: 0xFF,
            l: 0xFF,
            f: 0xC4,
            c: 1,
            ..Default::default()
        };
        bus.0[8..17].copy_from_slice(&[9, 0xED, 0x43, 255, 255, 0xED, 0x5B, 255, 255]);
        assert_eq!(cpu.step(&mut bus), Ok(11));
        assert_eq!((cpu.h, cpu.l, cpu.f), (0, 0, 0xD5));
        assert_eq!(cpu.step(&mut bus), Ok(20));
        assert_eq!((bus.0[65535], bus.0[0]), (1, 0));
        assert_eq!(cpu.step(&mut bus), Ok(20));
        assert_eq!((cpu.d, cpu.e), (0, 1));
    }
}
