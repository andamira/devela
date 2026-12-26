//
//! Instruction execution and nominal timings.
//

use super::{Z80Bus, Z80Cpu, Z80Unsupported};

impl Z80Cpu {
    pub(super) fn refresh(&mut self, n: u8) {
        self.r = (self.r & 0x80) | (self.r.wrapping_add(n) & 0x7F);
    }
    /// Fetches the next operand byte.
    pub(super) fn fetch(&mut self, bus: &mut impl Z80Bus) -> u8 {
        let byte = bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        byte
    }
    /// Fetches the next opcode or prefix.
    fn fetch_opcode(&mut self, bus: &mut impl Z80Bus) -> u8 {
        let byte = bus.fetch(self.pc);
        self.pc = self.pc.wrapping_add(1);
        self.refresh(1);
        byte
    }
    /// The last operand read stays in the bus for some T-states.
    pub(super) fn idle_operand(&self, bus: &mut impl Z80Bus, tstates: u8) {
        bus.idle(self.pc.wrapping_sub(1), tstates);
    }
    /// The address of the last memory refresh stays in the bus for some T-states.
    pub(super) fn idle_refresh(&self, bus: &mut impl Z80Bus, tstates: u8) {
        // R is incremented after its value is used.
        let r = (self.r & 0x80) | (self.r.wrapping_sub(1) & 0x7F);
        bus.idle(u16::from_be_bytes([self.i, r]), tstates);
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
    pub(super) fn get(&self, bus: &mut impl Z80Bus, n: u8) -> u8 {
        match n {
            0 => self.b, 1 => self.c, 2 => self.d, 3 => self.e,
            4 => self.h, 5 => self.l, 6 => bus.read(self.pair(2)), _ => self.a,
        }
    }
    #[rustfmt::skip]
    pub(super) fn put(&mut self, bus: &mut impl Z80Bus, n: u8, value: u8) {
        match n {
            0 => self.b = value, 1 => self.c = value, 2 => self.d = value, 3 => self.e = value,
            4 => self.h = value, 5 => self.l = value, 6 => bus.write(self.pair(2), value),
            _ => self.a = value,
        }
    }

    pub(super) fn word(&mut self, bus: &mut impl Z80Bus) -> u16 {
        u16::from_le_bytes([self.fetch(bus), self.fetch(bus)])
    }
    pub(super) fn push(&mut self, bus: &mut impl Z80Bus, value: u16) {
        for byte in value.to_be_bytes() {
            self.sp = self.sp.wrapping_sub(1);
            bus.write(self.sp, byte);
        }
    }
    pub(super) fn pop(&mut self, bus: &mut impl Z80Bus) -> u16 {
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

    pub(super) fn exchange_word(bus: &mut impl Z80Bus, address: u16, value: u16) -> u16 {
        let old = Self::read_word(bus, address);
        let [lo, hi] = value.to_le_bytes();
        bus.idle(address.wrapping_add(1), 1);
        bus.write(address.wrapping_add(1), hi);
        bus.write(address, lo);
        bus.idle(address, 2);
        old
    }

    fn condition(&self, n: u8) -> bool {
        let mask = [0x40, 1, 4, 0x80][(n / 2) as usize];
        (self.f & mask != 0) == (n & 1 != 0)
    }

    /// Executes one instruction and returns nominal T-states without wait states.
    ///
    /// While halted, consumes four T-states without advancing PC.
    /// On an unsupported opcode, registers (including PC) remain unchanged.
    /// Instruction fetches are still visible to the bus.
    #[rustfmt::skip]
    pub fn step(&mut self, bus: &mut impl Z80Bus) -> Result<u8, Z80Unsupported> {
        if self.halted {
            self.refresh(1);
            let _ = bus.fetch(self.pc);
            return Ok(4);
        }
        let pc = self.pc;
        let old_r = self.r;
        let op = self.fetch_opcode(bus);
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
                self.idle_refresh(bus, 2);
                6
            }
            0x09 | 0x19 | 0x29 | 0x39 => {
                self.add_hl(self.pair(rr));
                self.idle_refresh(bus, 7);
                11
            }
            0x0A | 0x1A => { self.a = bus.read(self.pair(rr)); 7 }
            0x0B | 0x1B | 0x2B | 0x3B => {
                self.set_pair(rr, self.pair(rr).wrapping_sub(1));
                self.idle_refresh(bus, 2);
                6
            }
            _ if op & 0xC6 == 0x04 => { // INC/DEC r
                let value = self.inc_dec(self.get(bus, dst), op & 1 != 0);
                if dst == 6 { bus.idle(self.pair(2), 1); }
                self.put(bus, dst, value);
                if dst == 6 { 11 } else { 4 }
            }
            0x10 => { // DJNZ
                self.idle_refresh(bus, 1);
                let offset = self.fetch(bus) as i8;
                self.b = self.b.wrapping_sub(1);
                if self.b != 0 {
                    self.idle_operand(bus, 5);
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
                    self.idle_operand(bus, 5);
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
            0x08 => { // EX AF,AF'
                let af = u16::from_be_bytes([self.a, self.f]);
                [self.a, self.f] = self.alternate[0].to_be_bytes();
                self.alternate[0] = af;
                4
            }
            0xD9 => { // EXX
                for n in 0..3 {
                    let pair = self.pair(n);
                    self.set_pair(n, self.alternate[n as usize + 1]);
                    self.alternate[n as usize + 1] = pair;
                }
                4
            }
            0x07 | 0x0F | 0x17 | 0x1F => {
                let preserved = self.f & 0xC4;
                self.a = self.bit_op((op >> 3) << 3, self.a, self.a).unwrap();
                self.f = preserved | (self.f & 1) | (self.a & 0x28);
                4
            }
            0x3F => { // CCF
                let carry = self.f & 1;
                self.f = (self.f & 0xC4) | (self.a & 0x28) | (carry << 4) | (carry ^ 1);
                4
            }
            0xE3 => { // EX (SP),HL
                let pair = self.pair(2);
                let word = Self::exchange_word(bus, self.sp, pair);
                self.set_pair(2, word);
                19
            }
            0xE9 => { self.pc = self.pair(2); 4 }
            _ if op & 0xC7 == 0xC4 => { // CALL cc,nn
                let target = self.word(bus);
                if self.condition(dst) {
                    self.idle_operand(bus, 1);
                    self.push(bus, self.pc);
                    self.pc = target;
                    17
                } else { 10 }
            }
            _ if op & 0xC7 == 0xC7 => { // RST
                self.idle_refresh(bus, 1);
                self.push(bus, self.pc);
                self.pc = u16::from(op & 0x38);
                11
            }
            0x27 => { self.daa(); 4 }
            0x2F => { // CPL
                self.a = !self.a;
                self.f = (self.f & 0xC5) | 0x12 | (self.a & 0x28);
                4
            }
            0x37 => { self.f = (self.f & 0xC4) | 1 | (self.a & 0x28); 4 } // SCF
            0xEB => { // EX DE,HL
                let de = self.pair(1);
                self.set_pair(1, self.pair(2));
                self.set_pair(2, de);
                4
            }
            0xC3 => { self.pc = self.word(bus); 10 }
            _ if op & 0xC7 == 0xC2 => { // JP cc,nn
                let address = self.word(bus);
                if self.condition(dst) { self.pc = address; }
                10
            }
            _ if op & 0xC7 == 0xC0 => { // RET cc
                self.idle_refresh(bus, 1);
                if self.condition(dst) { self.pc = self.pop(bus); 11 } else { 5 }
            }
            0xDB => {
                let port = u16::from_be_bytes([self.a, self.fetch(bus)]);
                self.a = bus.input(port);
                11
            }
            0xD3 => {
                let port = u16::from_be_bytes([self.a, self.fetch(bus)]);
                bus.output(port, self.a);
                11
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
                self.idle_refresh(bus, 1);
                self.push(bus, word);
                11
            }
            0xC9 => { self.pc = self.pop(bus); 10 }
            0xCD => { // CALL nn
                let target = self.word(bus);
                self.idle_operand(bus, 1);
                self.push(bus, self.pc);
                self.pc = target;
                17
            }
            0xF9 => { self.sp = self.pair(2); self.idle_refresh(bus, 2); 6 }
            _ => {
                let second = matches!(op, 0xCB | 0xDD | 0xED | 0xFD).then(|| self.fetch_opcode(bus));
                match (op, second) {
                    (0xCB, Some(code)) => {
                        let r = code & 7;
                        let value = self.get(bus, r);
                        if r == 6 { bus.idle(self.pair(2), 1); }
                        // BIT (HL) approximates undocumented flags until WZ is modelled.
                        if let Some(result) = self.bit_op(code, value, value) {
                            self.put(bus, r, result);
                            if r == 6 { 15 } else { 8 }
                        } else if r == 6 { 12 } else { 8 }
                    }
                    (0xDD | 0xFD, Some(code)) => {
                        match self.indexed(bus, op, code) {
                            Some(cost) => cost,
                            None => {
                                self.pc = pc;
                                self.r = old_r;
                                return Err(Z80Unsupported { pc, opcode: op, second });
                            }
                        }
                    }
                    (0xED, Some(0xA0 | 0xA8 | 0xB0 | 0xB8)) => {
                        let code = second.unwrap();
                        let value = bus.read(self.pair(2));
                        let target = self.pair(1);
                        bus.write(target, value);
                        bus.idle(target, 2);
                        let delta = if code & 8 == 0 { 1 } else { -1 };
                        self.set_pair(2, self.pair(2).wrapping_add_signed(delta));
                        self.set_pair(1, self.pair(1).wrapping_add_signed(delta));
                        let remaining = self.pair(0).wrapping_sub(1);
                        self.set_pair(0, remaining);
                        let sum = self.a.wrapping_add(value);
                        self.f = (self.f & 0xC1) | ((remaining != 0) as u8) << 2
                            | (sum & 8) | ((sum & 2) << 4);
                        if code & 0x10 != 0 && remaining != 0 {
                            bus.idle(target, 5);
                            self.pc = pc;
                            21
                        } else { 16 }
                    }
                    (0xED, Some(code)) if code & 0xE6 == 0xA0 => { // CPI, CPD, CPIR, CPDR
                        let address = self.pair(2);
                        let value = bus.read(address);
                        bus.idle(address, 5);
                        let delta = if code & 8 == 0 { 1 } else { -1 };
                        self.set_pair(2, address.wrapping_add_signed(delta));
                        let remaining = self.pair(0).wrapping_sub(1);
                        self.set_pair(0, remaining);
                        let result = self.a.wrapping_sub(value);
                        let half = (self.a ^ value ^ result) & 0x10;
                        let undocumented = result.wrapping_sub(half >> 4);
                        self.f = (self.f & 1) | 2 | (result & 0x80) | ((result == 0) as u8) << 6
                            | half | ((remaining != 0) as u8) << 2
                            | (undocumented & 8) | ((undocumented & 2) << 4);
                        if code & 0x10 != 0 && remaining != 0 && result != 0 {
                            bus.idle(address, 5);
                            self.pc = pc;
                            21
                        } else { 16 }
                    }
                    (0xED, Some(code)) if code & 0xE6 == 0xA2 => { // INI, OUTI and variants
                        self.idle_refresh(bus, 1);
                        let address = self.pair(2);
                        let delta = if code & 8 == 0 { 1_i8 } else { -1 };
                        self.set_pair(2, address.wrapping_add_signed(i16::from(delta)));
                        let (value, low) = if code & 1 == 0 {
                            let value = bus.input(self.pair(0));
                            bus.write(address, value);
                            self.b = self.b.wrapping_sub(1);
                            (value, self.c.wrapping_add_signed(delta))
                        } else {
                            let value = bus.read(address);
                            self.b = self.b.wrapping_sub(1);
                            bus.output(self.pair(0), value);
                            (value, self.l)
                        };
                        let (sum, carry) = value.overflowing_add(low);
                        let parity = ((sum & 7) ^ self.b).count_ones() & 1 == 0;
                        self.f = (self.b & 0xA8) | ((self.b == 0) as u8) << 6
                            | (carry as u8) << 4 | (parity as u8) << 2
                            | (value >> 6 & 2) | carry as u8;
                        if code & 0x10 != 0 && self.b != 0 {
                            bus.idle(if code & 1 == 0 { address } else { self.pair(0) }, 5);
                            self.pc = pc;
                            21
                        } else { 16 }
                    }
                    (0xED, Some(code)) if code & 0xC7 == 0x44 => { // NEG
                        let value = self.a;
                        self.a = 0;
                        self.alu(2, value);
                        8
                    }
                    (0xED, Some(code)) if code & 0xC7 == 0x42 => {
                        self.adc_sbc_hl(self.pair((code >> 4) & 3), code & 8 == 0);
                        self.idle_refresh(bus, 7);
                        15
                    }
                    (0xED, Some(0x67 | 0x6F)) => { // RRD/RLD
                        let addr = self.pair(2);
                        let value = bus.read(addr);
                        bus.idle(addr, 4);
                        let low = self.a & 15;
                        if second == Some(0x6F) {
                            self.a = (self.a & 0xF0) | (value >> 4);
                            bus.write(addr, (value << 4) | low);
                        } else {
                            self.a = (self.a & 0xF0) | (value & 15);
                            bus.write(addr, (low << 4) | (value >> 4));
                        }
                        self.input_flags(self.a);
                        18
                    }
                    (0xED, Some(code)) if code & 0xC7 == 0x40 => { // IN r,(C)
                        let value = bus.input(self.pair(0));
                        let r = (code >> 3) & 7;
                        if r != 6 { self.put(bus, r, value); }
                        self.input_flags(value);
                        12
                    }
                    (0xED, Some(0x46 | 0x56 | 0x5E)) => {
                        self.im = match second { Some(0x46) => 0, Some(0x56) => 1, _ => 2 };
                        8
                    }
                    (0xED, Some(0x4F)) => { self.idle_refresh(bus, 1); self.r = self.a; 9 }
                    (0xED, Some(0x57 | 0x5F)) => {
                        self.idle_refresh(bus, 1);
                        self.a = if second == Some(0x57) { self.i } else { self.r };
                        self.f = (self.a & 0xA8) | ((self.a == 0) as u8) << 6
                            | ((self.iff2 as u8) << 2) | (self.f & 1);
                        9
                    }
                    (0xED, Some(0x47)) => { self.idle_refresh(bus, 1); self.i = self.a; 9 }
                    (0xED, Some(0x45 | 0x4D)) => { // RETN, RETI
                        self.pc = self.pop(bus);
                        self.iff1 = self.iff2;
                        14
                    }
                    (0xED, Some(code)) if code & 0xC7 == 0x41 => { // OUT (C),r
                        let r = (code >> 3) & 7;
                        let value = if r == 6 { 0 } else { self.get(bus, r) }; // NMOS Z80
                        bus.output(self.pair(0), value);
                        12
                    }
                    (0xED, Some(code)) if code & 0xC7 == 0x43 => { // LD (nn),rr / rr,(nn)
                        self.transfer(bus, (code >> 4) & 3, code & 8 != 0);
                        20
                    }
                    _ => {
                        self.pc = pc;
                        self.r = old_r;
                        return Err(Z80Unsupported { pc, opcode: op, second });
                    }
                }
            }
        };
        self.ei_delay = op == 0xFB;
        Ok(cost)
    }
}
