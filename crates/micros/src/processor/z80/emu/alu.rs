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

    pub(super) fn adc_sbc_hl(&mut self, rhs: u16, sub: bool) {
        let lhs = self.pair(2);
        let carry = u32::from(self.f & 1);
        let full = if sub {
            u32::from(lhs).wrapping_sub(u32::from(rhs) + carry)
        } else {
            u32::from(lhs) + u32::from(rhs) + carry
        };
        let result = full as u16;
        let overflow = (lhs ^ result) & if sub { lhs ^ rhs } else { !(lhs ^ rhs) };
        self.set_pair(2, result);
        self.f = (self.h & 0xA8)
            | ((result == 0) as u8) << 6
            | (((lhs ^ rhs ^ result) >> 8) as u8 & 0x10)
            | ((overflow >> 13) as u8 & 4)
            | ((sub as u8) << 1)
            | ((full >> 16) as u8 & 1);
    }

    pub(super) fn daa(&mut self) {
        let old = self.a;
        let sub = self.f & 2 != 0;
        let carry = self.f & 1 != 0 || old > 0x99;
        let correction =
            (if self.f & 0x10 != 0 || old & 15 > 9 { 6 } else { 0 }) | if carry { 0x60 } else { 0 };
        self.a = if sub { old.wrapping_sub(correction) } else { old.wrapping_add(correction) };
        self.f = (self.f & 2) | carry as u8 | ((old ^ self.a) & 0x10);
        let flags = self.f & 0x12;
        self.input_flags(self.a);
        self.f |= flags;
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

    pub(super) fn input_flags(&mut self, value: u8) {
        self.f = sz53(value) | ((value.count_ones() & 1 == 0) as u8) << 2 | (self.f & 1);
    }

    // CB groups. BIT has no writeback. For indexed BIT, bits 5 and 3
    // are taken from the high byte of the effective address.
    pub(super) fn bit_op(&mut self, code: u8, value: u8, xy: u8) -> Option<u8> {
        let n = (code >> 3) & 7;
        let mask = 1 << n;
        match code >> 6 {
            0 => {
                let (result, carry) = match n {
                    0 => (value.rotate_left(1), value >> 7),
                    1 => (value.rotate_right(1), value & 1),
                    2 => (value << 1 | (self.f & 1), value >> 7),
                    3 => (value >> 1 | self.f << 7, value & 1),
                    4 => (value << 1, value >> 7),
                    5 => (value >> 1 | (value & 0x80), value & 1),
                    6 => (value << 1 | 1, value >> 7),
                    _ => (value >> 1, value & 1),
                };
                self.f = carry;
                self.input_flags(result);
                Some(result)
            }
            1 => {
                let bits = value & mask;
                self.f = (self.f & 1)
                    | 0x10
                    | (xy & 0x28)
                    | (bits & 0x80)
                    | if bits == 0 { 0x44 } else { 0 };
                None
            }
            2 => Some(value & !mask),
            _ => Some(value | mask),
        }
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
