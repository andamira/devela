//
//! Maskable interrupts at instruction boundaries.
//

use super::{Z80Bus, Z80Cpu};

impl Z80Cpu {
    /// Samples INT with the supplied data bus byte. Returns acknowledge and
    /// dispatch T-states, or zero when masked. Mode 0 accepts RST opcodes only
    /// (the Spectrum supplies 0xFF). Other mode 0 opcodes are declined.
    pub fn interrupt(&mut self, bus: &mut impl Z80Bus, data: u8) -> u8 {
        if !self.iff1 || self.ei_delay {
            return 0;
        }
        let target = match self.im {
            0 if data & 0xC7 == 0xC7 => u16::from(data & 0x38),
            1 => 0x38,
            2 => u16::from_be_bytes([self.i, data]),
            _ => return 0,
        };
        self.refresh(1);
        self.halted = false;
        self.iff1 = false;
        self.iff2 = false;
        bus.idle(self.pc, 7);
        self.push(bus, self.pc);
        if self.im == 2 {
            self.pc = Self::read_word(bus, target);
            19
        } else {
            self.pc = target;
            13
        }
    }
}
