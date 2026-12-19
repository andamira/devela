//
//! Z80 arithmetic. Flags are S Z 5 H 3 P/V N C.
//

use super::Z80Cpu;

const fn sz53(value: u8) -> u8 {
    (value & 0xA8) | ((value == 0) as u8) << 6
}

impl Z80Cpu {
    pub(super) fn add_hl(&mut self, rhs: u16) {
        let lhs = self.pair(2);
        let (sum, carry) = lhs.overflowing_add(rhs);
        self.set_pair(2, sum);
        self.f = (self.f & 0xC4)
            | (self.h & 0x28)
            | carry as u8
            | (((lhs ^ rhs ^ sum) >> 8) as u8 & 0x10);
    }

    pub(super) fn inc_dec(&mut self, value: u8, dec: bool) -> u8 {
        let result = if dec { value.wrapping_sub(1) } else { value.wrapping_add(1) };
        let overflow = value == if dec { 0x80 } else { 0x7F };
        self.f = sz53(result)
            | (self.f & 1)
            | ((value ^ result) & 0x10)
            | (overflow as u8) << 2
            | (dec as u8) << 1;
        result
    }

    pub(super) fn srl(&mut self, value: u8) -> u8 {
        let result = value >> 1;
        self.f = sz53(result) | ((result.count_ones() & 1 == 0) as u8) << 2 | (value & 1);
        result
    }

    pub(super) fn alu(&mut self, operation: u8, rhs: u8) {
        let lhs = self.a;
        let carry = if matches!(operation, 1 | 3) { self.f & 1 } else { 0 };
        match operation {
            // ADD, ADC
            0 | 1 => {
                let sum = u16::from(lhs) + u16::from(rhs) + u16::from(carry);
                self.a = sum as u8;
                self.f = sz53(self.a)
                    | ((lhs ^ rhs ^ self.a) & 0x10)
                    | (sum >> 8) as u8
                    | ((!(lhs ^ rhs) & (lhs ^ self.a) & 0x80) >> 5);
            }
            // SUB, SBC, CP
            2 | 3 | 7 => {
                let result = lhs.wrapping_sub(rhs).wrapping_sub(carry);
                let borrow = u16::from(lhs) < u16::from(rhs) + u16::from(carry);
                self.f = sz53(result)
                    | 2
                    | ((lhs ^ rhs ^ result) & 0x10)
                    | borrow as u8
                    | (((lhs ^ rhs) & (lhs ^ result) & 0x80) >> 5);
                if operation == 7 {
                    // CP takes flag bits 5 and 3 from the operand.
                    self.f = (self.f & !0x28) | (rhs & 0x28);
                } else {
                    self.a = result;
                }
            }
            // AND, XOR, OR
            _ => {
                self.a = match operation {
                    4 => lhs & rhs,
                    5 => lhs ^ rhs,
                    _ => lhs | rhs,
                };
                self.f = sz53(self.a)
                    | ((self.a.count_ones() & 1 == 0) as u8) << 2
                    | ((operation == 4) as u8) << 4;
            }
        }
    }
}
