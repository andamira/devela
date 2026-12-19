//
//! Instruction execution and nominal timings.
//

use super::{Z80Bus, Z80Cpu, Z80Unsupported};

impl Z80Cpu {
    fn fetch(&mut self, bus: &mut impl Z80Bus) -> u8 {
        let byte = bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        byte
    }
    fn pair(&self, n: u8) -> u16 {
        match n {
            0 => u16::from_be_bytes([self.b, self.c]),
            1 => u16::from_be_bytes([self.d, self.e]),
            2 => u16::from_be_bytes([self.h, self.l]),
            _ => self.sp,
        }
    }
    fn set_pair(&mut self, n: u8, value: u16) {
        let bytes = value.to_be_bytes();
        match n {
            0 => [self.b, self.c] = bytes,
            1 => [self.d, self.e] = bytes,
            2 => [self.h, self.l] = bytes,
            _ => self.sp = value,
        }
    }
    #[rustfmt::skip]
    fn get(&self, bus: &mut impl Z80Bus, n: u8) -> u8 {
        match n {
            0 => self.b, 1 => self.c, 2 => self.d, 3 => self.e,
            4 => self.h, 5 => self.l, 6 => bus.read(self.pair(2)), _ => self.a,
        }
    }
    #[rustfmt::skip]
    fn put(&mut self, bus: &mut impl Z80Bus, n: u8, value: u8) {
        match n {
            0 => self.b = value, 1 => self.c = value, 2 => self.d = value, 3 => self.e = value,
            4 => self.h = value, 5 => self.l = value, 6 => bus.write(self.pair(2), value),
            _ => self.a = value,
        }
    }

    /// Executes one instruction and returns nominal T-states without wait states.
    ///
    /// On an unsupported opcode, registers (including PC) remain unchanged.
    /// Instruction fetches are still visible to the bus.
    #[rustfmt::skip]
    pub fn step(&mut self, bus: &mut impl Z80Bus) -> Result<u8, Z80Unsupported> {
        let pc = self.pc;
        let op = self.fetch(bus);
        let (dst, src) = (op >> 3 & 7, op & 7);
        let rr = op >> 4;
        Ok(match op {
            0x00 => 4,
            0x01 | 0x11 | 0x21 | 0x31 => { // LD rr,nn
                let value = u16::from_le_bytes([self.fetch(bus), self.fetch(bus)]);
                self.set_pair(rr, value);
                10
            }
            0x02 | 0x12 => { bus.write(self.pair(rr), self.a); 7 }
            0x03 | 0x13 | 0x23 | 0x33 => {
                self.set_pair(rr, self.pair(rr).wrapping_add(1));
                6
            }
            _ if op & 0xC7 == 0x06 => { // LD r,n
                let value = self.fetch(bus);
                self.put(bus, dst, value);
                if dst == 6 { 10 } else { 7 }
            }
            0x18 | 0x20 | 0x28 | 0x30 | 0x38 => { // JR [cc,]e
                let offset = self.fetch(bus) as i8;
                let mask = if op & 0x10 == 0 { 0x40 } else { 1 };
                if op == 0x18 || (self.f & mask != 0) == (op & 8 != 0) {
                    self.pc = self.pc.wrapping_add_signed(offset as i16);
                    12
                } else { 7 }
            }
            0x40..=0x7F if op != 0x76 => { // LD r,r, excluding HALT
                let value = self.get(bus, src);
                self.put(bus, dst, value);
                if src == 6 || dst == 6 { 7 } else { 4 }
            }
            0x90..=0xB7 | 0xD6 | 0xDE | 0xE6 | 0xEE | 0xF6 => {
                let immediate = op >= 0xC0;
                let value = if immediate { self.fetch(bus) } else { self.get(bus, src) };
                self.alu(dst, value);
                if immediate || src == 6 { 7 } else { 4 }
            }
            0xC9 => { // RET
                let lo = bus.read(self.sp);
                let hi = bus.read(self.sp.wrapping_add(1));
                self.sp = self.sp.wrapping_add(2);
                self.pc = u16::from_le_bytes([lo, hi]);
                10
            }
            _ => {
                let second = (op == 0xED).then(|| self.fetch(bus));
                if second == Some(0x79) { // OUT (C),A
                    bus.output(self.pair(0), self.a);
                    return Ok(12);
                }
                self.pc = pc;
                return Err(Z80Unsupported { pc, opcode: op, second });
            }
        })
    }

    // SUB, SBC, AND, XOR, OR. Flag order is S Z 5 H 3 P/V N C.
    fn alu(&mut self, operation: u8, rhs: u8) {
        let lhs = self.a;
        let mut flags = 0;
        if operation <= 3 {
            let carry = if operation == 3 { self.f & 1 } else { 0 };
            let result = lhs.wrapping_sub(rhs).wrapping_sub(carry);
            flags |= 2 | ((lhs ^ rhs ^ result) & 0x10);
            flags |= ((lhs ^ rhs) & (lhs ^ result) & 0x80) >> 5;
            flags |= (u16::from(lhs) < u16::from(rhs) + u16::from(carry)) as u8;
            self.a = result;
        } else {
            self.a = match operation {
                4 => {
                    flags |= 0x10;
                    lhs & rhs
                }
                5 => lhs ^ rhs,
                _ => lhs | rhs,
            };
            flags |= ((self.a.count_ones() & 1 == 0) as u8) << 2;
        }
        self.f = flags | (self.a & 0xA8) | ((self.a == 0) as u8) << 6;
    }
}
