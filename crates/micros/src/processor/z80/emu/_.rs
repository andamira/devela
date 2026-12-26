//
//! Instruction-level Z80 interpreter. Only a subset is implemented.
//

mod alu;
mod execute;
mod indexed;
mod interrupt;

#[doc = crate::_tags!(hw io)]
/// Memory and I/O operations used by the current instruction subset.
///
/// The calls follow the machine cycles of the processor, in order and with the address
/// it has on the bus, so an implementation can keep time and insert wait states.
/// Without them the T-states of the calls always add up to the ones the CPU returns.
#[doc = crate::_doc_meta!{location("processor/z80", trait Z80Bus)}]
pub trait Z80Bus {
    /// Reads a byte, including instruction operands, in 3 T-states.
    fn read(&mut self, address: u16) -> u8;
    /// Reads an opcode byte, in 4 T-states. By default the same as `read`.
    fn fetch(&mut self, address: u16) -> u8 {
        self.read(address)
    }
    /// Keeps the address on the bus for some T-states, without accessing it.
    /// Does nothing by default.
    fn idle(&mut self, _address: u16, _tstates: u8) {}
    /// Writes a byte, in 3 T-states.
    fn write(&mut self, address: u16, value: u8);
    /// Reads an I/O port, in 4 T-states. An undriven bus defaults to all bits high.
    fn input(&mut self, _port: u16) -> u8 {
        0xFF
    }
    /// Writes to the full 16-bit I/O address, in 4 T-states.
    fn output(&mut self, port: u16, value: u8);
}

#[doc = crate::_tags!(error)]
/// An unimplemented instruction, with the original fetch address.
#[doc = crate::_doc_meta!{
    location("processor/z80", struct Z80Unsupported),
    test_size_of(Z80Unsupported = 6),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Z80Unsupported {
    /// Address of the first byte.
    pub pc: u16,
    /// First byte.
    pub opcode: u8,
    /// Second byte for prefixed instructions.
    pub second: Option<u8>,
}

impl core::fmt::Display for Z80Unsupported {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "unsupported opcode {:02X}", self.opcode)?;
        if let Some(second) = self.second {
            write!(f, " {second:02X}")?;
        }
        write!(f, " at PC={:04X}", self.pc)
    }
}
impl devela::Error for Z80Unsupported {}

#[doc = crate::_tags!(hw state)]
/// Main registers for the implemented Z80 subset. Default zeroes all registers.
#[doc = crate::_doc_meta!{
    location("processor/z80", struct Z80Cpu),
    test_size_of(Z80Cpu = 32),
}]
/// Undocumented flag behaviour and some prefixed operations remain incomplete.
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
    pub ix: u16,
    pub iy: u16,
    pub i: u8,
    pub r: u8,
    /// Alternate AF, BC, DE, HL register pairs.
    pub alternate: [u16; 4],
    /// Interrupt mode (0, 1 or 2).
    pub im: u8,
    pub iff1: bool,
    pub iff2: bool,
    /// EI prevents INT acceptance until one more instruction completes.
    pub ei_delay: bool,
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
        bus.0[1] = 0xED;
        bus.0[2] = 0;
        assert!(cpu.step(&mut bus).is_err());
        assert_eq!(cpu.pc, 1);
    }

    #[test]
    fn index_bytes() {
        for prefix in [0xDD, 0xFD] {
            let mut bus = Bus([0; 65536], None);
            let mut cpu = Z80Cpu { d: 0x40, h: 0xAB, ..Default::default() };
            // LD XH,D; LD XL,0xFF; INC XL; DEC XL; LD B,XH; LD A,XL; ADD A,XH
            // LD (X+1),H; LD L,(X+1)
            bus.0[..23].copy_from_slice(&[
                prefix, 0x62, prefix, 0x2E, 0xFF, prefix, 0x2C, prefix, 0x2D, prefix, 0x44, prefix,
                0x7D, prefix, 0x84, prefix, 0x74, 1, prefix, 0x6E, 1, 0, 0,
            ]);
            for cost in [8, 11, 8, 8, 8, 8, 8, 19, 19] {
                assert_eq!(cpu.step(&mut bus), Ok(cost));
            }
            assert_eq!(if prefix == 0xDD { cpu.ix } else { cpu.iy }, 0x40FF);
            assert_eq!((cpu.b, cpu.a, cpu.h, cpu.l), (0x40, 0x3F, 0xAB, 0xAB));
            assert_eq!(cpu.f & 1, 1);
            assert_eq!(bus.0[0x4100], 0xAB);
        }
    }

    #[test]
    fn out_c_registers() {
        let mut bus = Bus([0; 65536], None);
        let mut cpu = Z80Cpu {
            b: 0x12,
            c: 0xFE,
            d: 3,
            e: 4,
            h: 5,
            l: 6,
            a: 7,
            f: 0xFF,
            ..Default::default()
        };
        for (r, value) in [0x12, 0xFE, 3, 4, 5, 6, 0, 7].into_iter().enumerate() {
            cpu.pc = 0;
            bus.0[..2].copy_from_slice(&[0xED, 0x41 | (r as u8) << 3]);
            assert_eq!(cpu.step(&mut bus), Ok(12));
            assert_eq!(bus.1, Some((0x12FE, value)));
            assert_eq!(cpu.f, 0xFF);
        }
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
        assert_eq!(cpu.r, halted.r.wrapping_add(1) & 0x7F);
        assert_eq!(Z80Cpu { r: halted.r, ..cpu }, halted);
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

    #[test]
    fn ei_halt_interrupt_return() {
        let mut bus = Bus([0; 65536], None);
        bus.0[..5].copy_from_slice(&[0xED, 0x56, 0xFB, 0x76, 0xF3]);
        bus.0[0x38..0x3B].copy_from_slice(&[0xFB, 0xED, 0x4D]);
        let mut cpu = Z80Cpu::default();
        assert_eq!(cpu.step(&mut bus), Ok(8));
        assert_eq!(cpu.step(&mut bus), Ok(4));
        assert_eq!(cpu.interrupt(&mut bus, 0), 0);
        assert_eq!(cpu.step(&mut bus), Ok(4));
        assert!(cpu.halted);
        assert_eq!(cpu.interrupt(&mut bus, 0), 13);
        assert_eq!((cpu.pc, cpu.sp), (0x38, 0xFFFE));
        assert!(!cpu.halted && !cpu.iff1 && !cpu.iff2);
        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.interrupt(&mut bus, 0), 0);
        assert_eq!(cpu.step(&mut bus), Ok(14));
        assert_eq!((cpu.pc, cpu.sp), (4, 0));
        assert!(cpu.iff1);
        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.interrupt(&mut bus, 0), 0);
    }

    #[test]
    fn interrupt_vectors() {
        let mut bus = Bus([0; 65536], None);
        let mut cpu = Z80Cpu { iff1: true, sp: 0x8000, ..Default::default() };
        assert_eq!(cpu.interrupt(&mut bus, 0xCF), 13);
        assert_eq!(cpu.pc, 8);
        cpu.iff1 = true;
        cpu.im = 2;
        cpu.i = 255;
        bus.0[65535] = 0xCD;
        bus.0[0] = 0xAB;
        assert_eq!(cpu.interrupt(&mut bus, 255), 19);
        assert_eq!(cpu.pc, 0xABCD);
    }
}

#[cfg(test)]
mod _bit_test {
    use super::*;

    #[test]
    fn indexed_and_register_flags() {
        let mut cpu = Z80Cpu { f: 1, ..Default::default() };
        assert_eq!(cpu.bit_op(0x19, 3, 0), Some(0x81)); // RR C
        assert_eq!(cpu.f, 0x85);
        assert_eq!(cpu.bit_op(0x46, 0, 0x28), None);
        assert_eq!(cpu.f, 0x7D);
        assert_eq!(cpu.bit_op(0xBE, 0x81, 0), Some(1));
        assert_eq!(cpu.f, 0x7D);
    }
}

#[cfg(test)]
mod _basic_test {
    use super::*;
    struct Bus([u8; 65536]);
    impl Z80Bus for Bus {
        fn read(&mut self, a: u16) -> u8 {
            self.0[a as usize]
        }
        fn write(&mut self, a: u16, v: u8) {
            self.0[a as usize] = v;
        }
        fn output(&mut self, _: u16, _: u8) {}
    }

    #[test]
    fn decimal_adjust_and_word_arithmetic() {
        let mut bus = Bus([0; 65536]);
        bus.0[..6].copy_from_slice(&[0xC6, 0x55, 0x27, 0xED, 0x52, 0]);
        let mut cpu = Z80Cpu { a: 0x45, h: 0x80, d: 0, e: 1, ..Default::default() };
        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.step(&mut bus), Ok(4));
        assert_eq!((cpu.a, cpu.f), (0, 0x55)); // 45+55 in packed decimal
        assert_eq!(cpu.step(&mut bus), Ok(15));
        assert_eq!((cpu.h, cpu.l, cpu.f), (0x7F, 0xFE, 0x3E));
    }

    /// Adds up the T-states of the bus calls.
    struct TimedBus(Bus, u32);
    #[rustfmt::skip]
    impl Z80Bus for TimedBus {
        fn read(&mut self, a: u16) -> u8 { self.1 += 3; self.0.read(a) }
        fn fetch(&mut self, a: u16) -> u8 { self.1 += 4; self.0.read(a) }
        fn idle(&mut self, _: u16, n: u8) { self.1 += u32::from(n); }
        fn write(&mut self, a: u16, v: u8) { self.1 += 3; self.0.write(a, v); }
        fn input(&mut self, _: u16) -> u8 { self.1 += 4; 0xFF }
        fn output(&mut self, _: u16, _: u8) { self.1 += 4; }
    }
    #[test]
    fn bus_calls_add_up_to_the_cost() {
        let mut bus = TimedBus(Bus([0; 65536]), 0);
        let mut check = |code: [u8; 4]| {
            for f in [0, 0xFF] {
                bus.0.0[0x100..0x104].copy_from_slice(&code);
                bus.1 = 0;
                let mut cpu = Z80Cpu {
                    pc: 0x100,
                    sp: 0x8000,
                    h: 0x90,
                    b: 2,
                    f,
                    ..Default::default()
                };
                (cpu.ix, cpu.iy) = (0x9000, 0x9000);
                if let Ok(cost) = cpu.step(&mut bus) {
                    assert_eq!(bus.1, u32::from(cost), "{code:02X?}");
                }
            }
        };
        for op in 0..=255 {
            check([op, 1, 0x90, 0]);
            for prefix in [0xCB, 0xDD, 0xED, 0xFD] {
                check([prefix, op, 1, 0x90]);
            }
            check([0xDD, 0xCB, 1, op]);
        }
        let mut cpu = Z80Cpu {
            iff1: true,
            im: 2,
            sp: 0x8000,
            ..Default::default()
        };
        bus.1 = 0;
        assert_eq!((cpu.interrupt(&mut bus, 0xFF), bus.1), (19, 19));
    }

    #[test]
    fn negate_and_block_search() {
        let mut bus = Bus([0; 65536]);
        // NEG; CPIR; CPD
        bus.0[..6].copy_from_slice(&[0xED, 0x44, 0xED, 0xB1, 0xED, 0xA9]);
        bus.0[0x9000..0x9003].copy_from_slice(&[1, 2, 0xFB]);
        let mut cpu = Z80Cpu { a: 5, h: 0x90, c: 9, ..Default::default() };
        assert_eq!(cpu.step(&mut bus), Ok(8));
        assert_eq!((cpu.a, cpu.f & 0xD7), (0xFB, 0x93));
        for (cost, pc) in [(21, 2), (21, 2), (16, 4)] {
            assert_eq!(cpu.step(&mut bus), Ok(cost));
            assert_eq!(cpu.pc, pc);
        }
        assert_eq!((cpu.h, cpu.l, cpu.c), (0x90, 3, 6));
        assert_eq!(cpu.f & 0xD7, 0x47); // found, more left, and the carry is kept
        assert_eq!(cpu.step(&mut bus), Ok(16));
        assert_eq!((cpu.l, cpu.c, cpu.f & 0x40), (2, 5, 0));
    }

    #[test]
    fn block_ports() {
        let mut bus = Bus([0; 65536]);
        // INI; INIR, from an undriven port
        bus.0[..4].copy_from_slice(&[0xED, 0xA2, 0xED, 0xB2]);
        let mut cpu = Z80Cpu { b: 3, c: 0xFF, h: 0x90, ..Default::default() };
        for cost in [16, 21, 16] {
            assert_eq!(cpu.step(&mut bus), Ok(cost));
        }
        assert_eq!(bus.0[0x9000..0x9004], [0xFF, 0xFF, 0xFF, 0]);
        assert_eq!((cpu.pc, cpu.b, cpu.l, cpu.f & 0x42), (4, 0, 3, 0x42));
    }

    #[test]
    fn index_and_block_repeat() {
        let mut bus = Bus([0; 65536]);
        bus.0[..14].copy_from_slice(&[
            0xFD, 0x21, 0, 0, 0xFD, 0x36, 0xFF, 0xA5, 0xFD, 0xCB, 0xFF, 0x46, 0xED, 0xB0,
        ]);
        let mut cpu = Z80Cpu {
            b: 0,
            c: 2,
            h: 0xFF,
            l: 0xFF,
            d: 0x80,
            ..Default::default()
        };
        assert_eq!(cpu.step(&mut bus), Ok(14));
        assert_eq!(cpu.step(&mut bus), Ok(19));
        assert_eq!(bus.0[65535], 0xA5);
        assert_eq!(cpu.step(&mut bus), Ok(20));
        assert_eq!(cpu.f & 0x7C, 0x38); // indexed BIT uses effective address high byte
        assert_eq!(cpu.step(&mut bus), Ok(21));
        assert_eq!((cpu.pc, cpu.c, bus.0[0x8000]), (12, 1, 0xA5));
        assert_eq!(cpu.step(&mut bus), Ok(16));
        assert_eq!((cpu.pc, cpu.c, bus.0[0x8001]), (14, 0, 0xFD));
        assert_eq!(cpu.r, 10); // each prefixed instruction fetches two opcodes
    }
}
