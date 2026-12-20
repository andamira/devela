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
    pub(super) fn pair(&self, n: u8) -> u16 {
        match n {
            0 => u16::from_be_bytes([self.b, self.c]),
            1 => u16::from_be_bytes([self.d, self.e]),
            2 => u16::from_be_bytes([self.h, self.l]),
            _ => self.sp,
        }
    }
    pub(super) fn set_pair(&mut self, n: u8, value: u16) {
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

    fn word(&mut self, bus: &mut impl Z80Bus) -> u16 {
        u16::from_le_bytes([self.fetch(bus), self.fetch(bus)])
    }
    pub(super) fn push(&mut self, bus: &mut impl Z80Bus, value: u16) {
        for byte in value.to_be_bytes() {
            self.sp = self.sp.wrapping_sub(1);
            bus.write(self.sp, byte);
        }
    }
    fn pop(&mut self, bus: &mut impl Z80Bus) -> u16 {
        let value = Self::read_word(bus, self.sp);
        self.sp = self.sp.wrapping_add(2);
        value
    }
    pub(super) fn read_word(bus: &mut impl Z80Bus, address: u16) -> u16 {
        u16::from_le_bytes([bus.read(address), bus.read(address.wrapping_add(1))])
    }
    fn transfer(&mut self, bus: &mut impl Z80Bus, pair: u8, load: bool) {
        let address = self.word(bus);
        if load {
            self.set_pair(pair, Self::read_word(bus, address));
        } else {
            let [lo, hi] = self.pair(pair).to_le_bytes();
            bus.write(address, lo);
            bus.write(address.wrapping_add(1), hi);
        }
    }

    /// Executes one instruction and returns nominal T-states without wait states.
    ///
    /// While halted, consumes four T-states without advancing PC.
    /// On an unsupported opcode, registers (including PC) remain unchanged.
    /// Instruction fetches are still visible to the bus.
    #[rustfmt::skip]
    pub fn step(&mut self, bus: &mut impl Z80Bus) -> Result<u8, Z80Unsupported> {
        if self.halted {
            let _ = bus.read(self.pc);
            return Ok(4);
        }
        let pc = self.pc;
        let op = self.fetch(bus);
        let (dst, src) = (op >> 3 & 7, op & 7);
        let rr = op >> 4;
        let cost = match op {
            0x00 => 4,
            0x01 | 0x11 | 0x21 | 0x31 => { // LD rr,nn
                let value = self.word(bus);
                self.set_pair(rr, value);
                10
            }
            0x02 | 0x12 => { bus.write(self.pair(rr), self.a); 7 }
            0x03 | 0x13 | 0x23 | 0x33 => {
                self.set_pair(rr, self.pair(rr).wrapping_add(1));
                6
            }
            0x09 | 0x19 | 0x29 | 0x39 => { self.add_hl(self.pair(rr)); 11 }
            0x0A | 0x1A => { self.a = bus.read(self.pair(rr)); 7 }
            0x0B | 0x1B | 0x2B | 0x3B => {
                self.set_pair(rr, self.pair(rr).wrapping_sub(1));
                6
            }
            _ if op & 0xC6 == 0x04 => { // INC/DEC r
                let value = self.inc_dec(self.get(bus, dst), op & 1 != 0);
                self.put(bus, dst, value);
                if dst == 6 { 11 } else { 4 }
            }
            0x10 => { // DJNZ
                let offset = self.fetch(bus) as i8;
                self.b = self.b.wrapping_sub(1);
                if self.b != 0 {
                    self.pc = self.pc.wrapping_add_signed(offset as i16);
                    13
                } else { 8 }
            }
            0x22 | 0x2A => { self.transfer(bus, 2, op == 0x2A); 16 }
            0x32 | 0x3A => {
                let address = self.word(bus);
                if op == 0x32 { bus.write(address, self.a); } else { self.a = bus.read(address); }
                13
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
            0x80..=0xBF | 0xC6 | 0xCE | 0xD6 | 0xDE | 0xE6 | 0xEE | 0xF6 | 0xFE => {
                let immediate = op >= 0xC0;
                let value = if immediate { self.fetch(bus) } else { self.get(bus, src) };
                self.alu(dst, value);
                if immediate || src == 6 { 7 } else { 4 }
            }
            0xF3 | 0xFB => { // DI, EI
                self.iff1 = op == 0xFB;
                self.iff2 = self.iff1;
                4
            }
            0x76 => { self.halted = true; 4 }
            0xC1 | 0xD1 | 0xE1 | 0xF1 => { // POP
                let word = self.pop(bus);
                if rr == 15 { [self.a, self.f] = word.to_be_bytes(); }
                else { self.set_pair(rr & 3, word); }
                10
            }
            0xC5 | 0xD5 | 0xE5 | 0xF5 => { // PUSH
                let word = if rr == 15 { u16::from_be_bytes([self.a, self.f]) }
                    else { self.pair(rr & 3) };
                self.push(bus, word);
                11
            }
            0xC9 => { self.pc = self.pop(bus); 10 }
            0xCD => { // CALL nn
                let target = self.word(bus);
                self.push(bus, self.pc);
                self.pc = target;
                17
            }
            0xF9 => { self.sp = self.pair(2); 6 }
            _ => {
                let second = matches!(op, 0xCB | 0xDD | 0xED | 0xFD).then(|| self.fetch(bus));
                match (op, second) {
                    (0xCB, Some(code @ 0x38..=0x3F)) => { // SRL
                        let r = code & 7;
                        let value = self.srl(self.get(bus, r));
                        self.put(bus, r, value);
                        if r == 6 { 15 } else { 8 }
                    }
                    (0xDD | 0xFD, Some(0x76)) => { self.halted = true; 8 }
                    (0xED, Some(0x46 | 0x56 | 0x5E)) => {
                        self.im = match second { Some(0x46) => 0, Some(0x56) => 1, _ => 2 };
                        8
                    }
                    (0xED, Some(0x47)) => { self.i = self.a; 9 }
                    (0xED, Some(0x45 | 0x4D)) => { // RETN, RETI
                        self.pc = self.pop(bus);
                        self.iff1 = self.iff2;
                        14
                    }
                    (0xED, Some(0x79)) => { bus.output(self.pair(0), self.a); 12 }
                    (0xED, Some(code)) if code & 0xC7 == 0x43 => { // LD (nn),rr / rr,(nn)
                        self.transfer(bus, (code >> 4) & 3, code & 8 != 0);
                        20
                    }
                    _ => {
                        self.pc = pc;
                        return Err(Z80Unsupported { pc, opcode: op, second });
                    }
                }
            }
        };
        self.ei_delay = op == 0xFB;
        Ok(cost)
    }
}
