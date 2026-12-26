//
//! IX/IY instruction groups used by the ROM.
//

use super::{Z80Bus, Z80Cpu};

impl Z80Cpu {
    pub(super) fn indexed(&mut self, bus: &mut impl Z80Bus, prefix: u8, op: u8) -> Option<u8> {
        let mut index = if prefix == 0xDD { self.ix } else { self.iy };
        let cost = match op {
            0x21 => {
                index = self.word(bus);
                14
            }
            0x22 => {
                let addr = self.word(bus);
                let [lo, hi] = index.to_le_bytes();
                bus.write(addr, lo);
                bus.write(addr.wrapping_add(1), hi);
                20
            }
            0x2A => {
                let addr = self.word(bus);
                index = Self::read_word(bus, addr);
                20
            }
            0x23 => {
                index = index.wrapping_add(1);
                self.idle_refresh(bus, 2);
                10
            }
            0x2B => {
                index = index.wrapping_sub(1);
                self.idle_refresh(bus, 2);
                10
            }
            0x09 | 0x19 | 0x29 | 0x39 => {
                let rhs = if op == 0x29 { index } else { self.pair(op >> 4) };
                let (sum, carry) = index.overflowing_add(rhs);
                self.f = (self.f & 0xC4)
                    | ((sum >> 8) as u8 & 0x28)
                    | carry as u8
                    | (((index ^ rhs ^ sum) >> 8) as u8 & 0x10);
                index = sum;
                self.idle_refresh(bus, 7);
                15
            }
            0xE1 => {
                index = self.pop(bus);
                14
            }
            0xE5 => {
                self.idle_refresh(bus, 1);
                self.push(bus, index);
                15
            }
            0xE3 => {
                index = Self::exchange_word(bus, self.sp, index);
                23
            }
            0xE9 => {
                self.pc = index;
                8
            }
            0xF9 => {
                self.sp = index;
                self.idle_refresh(bus, 2);
                10
            }
            0x76 => {
                self.halted = true;
                8
            }
            0xCB => {
                let addr = index.wrapping_add_signed(self.fetch(bus) as i8 as i16);
                let sub = self.fetch(bus);
                self.idle_operand(bus, 2);
                let value = bus.read(addr);
                bus.idle(addr, 1);
                if let Some(result) = self.bit_op(sub, value, (addr >> 8) as u8) {
                    bus.write(addr, result);
                    if sub & 7 != 6 {
                        self.put(bus, sub & 7, result);
                    }
                    23
                } else {
                    20
                }
            }
            // The undocumented index-byte forms replace H/L with IXH/IXL
            // or IYH/IYL, but only when no indexed memory operand is present.
            0x24 | 0x25 | 0x2C | 0x2D => {
                let r = (op >> 3) & 7;
                let value = self.inc_dec(Self::index_byte(index, r), op & 1 != 0);
                Self::set_index_byte(&mut index, r, value);
                8
            }
            0x26 | 0x2E => {
                let value = self.fetch(bus);
                Self::set_index_byte(&mut index, (op >> 3) & 7, value);
                11
            }
            0x40..=0x7F
                if {
                    let (d, s) = (op >> 3 & 7, op & 7);
                    d != 6 && s != 6 && (matches!(d, 4 | 5) || matches!(s, 4 | 5))
                } =>
            {
                let (d, s) = (op >> 3 & 7, op & 7);
                let value =
                    if matches!(s, 4 | 5) { Self::index_byte(index, s) } else { self.get(bus, s) };
                if matches!(d, 4 | 5) {
                    Self::set_index_byte(&mut index, d, value);
                } else {
                    self.put(bus, d, value);
                }
                8
            }
            0x80..=0xBF if matches!(op & 7, 4 | 5) => {
                self.alu((op >> 3) & 7, Self::index_byte(index, op & 7));
                8
            }
            0x34 | 0x35 | 0x36 => {
                let addr = index.wrapping_add_signed(self.fetch(bus) as i8 as i16);
                if op == 0x36 {
                    let value = self.fetch(bus);
                    self.idle_operand(bus, 2);
                    bus.write(addr, value);
                    19
                } else {
                    self.idle_operand(bus, 5);
                    let value = self.inc_dec(bus.read(addr), op == 0x35);
                    bus.idle(addr, 1);
                    bus.write(addr, value);
                    23
                }
            }
            _ if op & 0xC7 == 0x46 => {
                let addr = index.wrapping_add_signed(self.fetch(bus) as i8 as i16);
                self.idle_operand(bus, 5);
                let value = bus.read(addr);
                self.put(bus, (op >> 3) & 7, value);
                19
            }
            0x70..=0x77 => {
                let addr = index.wrapping_add_signed(self.fetch(bus) as i8 as i16);
                self.idle_operand(bus, 5);
                let value = self.get(bus, op & 7);
                bus.write(addr, value);
                19
            }
            _ if op & 0xC7 == 0x86 => {
                let addr = index.wrapping_add_signed(self.fetch(bus) as i8 as i16);
                self.idle_operand(bus, 5);
                self.alu((op >> 3) & 7, bus.read(addr));
                19
            }
            _ => return None,
        };
        if prefix == 0xDD {
            self.ix = index;
        } else {
            self.iy = index;
        }
        Some(cost)
    }

    fn index_byte(index: u16, r: u8) -> u8 {
        if r == 4 { (index >> 8) as u8 } else { index as u8 }
    }
    fn set_index_byte(index: &mut u16, r: u8, value: u8) {
        if r == 4 {
            *index = (*index & 0xFF) | (u16::from(value) << 8);
        } else {
            *index = (*index & 0xFF00) | u16::from(value);
        }
    }
}
