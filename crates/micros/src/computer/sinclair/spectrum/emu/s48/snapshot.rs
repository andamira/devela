//
//! Saves the state of a machine, and restores it.
//
// - https://worldofspectrum.org/faq/reference/z80format.htm
// - https://worldofspectrum.org/faq/reference/formats.htm
//

use crate::{ComputerSpectrum48 as S, Spectrum48Machine, SpectrumColor, SpectrumUlaOut};
use crate::{SpectrumKeys, Z80Bus, Z80Cpu, is};
use core::fmt;

const RAM: usize = S::RAM_LEN as usize;
/// The pages of a `.z80`, and their numbers, in the order of the memory.
const PAGE: usize = RAM / 3;
const PAGES: [u8; 3] = [8, 4, 5];
/// The bytes before the pages in the version 3, and its additional header.
const HEADER: usize = 30 + 2 + MORE;
const MORE: usize = 54;
/// The header of a `.sna`.
const SNA_HEADER: usize = 27;
/// The T-states are counted in quarters of a frame.
const QUARTER: u32 = S::FRAME_TSTATES / 4;

#[doc = crate::_tags!(hw code)]
/// The formats that have the state of a machine.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", enum SpectrumSnapshot),
    test_size_of(SpectrumSnapshot = 1|8; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpectrumSnapshot {
    /// The one of the emulator Z80, in any of its three versions.
    Z80,
    /// The one of the Mirage Microdriver.
    ///
    /// It has the program counter in the stack of the machine, so there it's not
    /// exactly as it was, and it doesn't have the moment inside of the frame.
    Sna,
}
impl SpectrumSnapshot {
    /// The most bytes that [`Spectrum48Machine::save_z80`] writes.
    pub const MAX_Z80_LEN: usize = HEADER + 3 * (3 + PAGE);

    /// Returns the format from the extension of a file, without the dot.
    #[must_use]
    pub const fn from_extension(extension: &str) -> Option<Self> {
        let ext = extension.as_bytes();
        is! { ext.eq_ignore_ascii_case(b"z80"), return Some(Self::Z80) }
        is! { ext.eq_ignore_ascii_case(b"sna"), return Some(Self::Sna) }
        None
    }
}

#[doc = crate::_tags!(error)]
/// Why a snapshot can't be used.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", enum SpectrumSnapshotError),
    test_size_of(SpectrumSnapshotError = 1|8; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SpectrumSnapshotError {
    /// It ends before it should, or it has something impossible.
    Invalid,
    /// It's for another computer, like the Spectrum 128K.
    OtherModel,
}
impl fmt::Display for SpectrumSnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Invalid => "the snapshot is damaged, or it isn't one",
            Self::OtherModel => "the snapshot isn't for a Spectrum 48K",
        })
    }
}
impl devela::Error for SpectrumSnapshotError {}

use SpectrumSnapshotError as Error;

/// # Snapshots
impl Spectrum48Machine<'_> {
    /// Restores the state of the machine from a snapshot.
    ///
    /// It keeps the ROM and the tape, which snapshots don't have, and releases the keys.
    ///
    /// # Errors
    /// Returns an error, leaving the machine as it was, if the snapshot is damaged
    /// or it's for another model.
    ///
    /// # Example
    /// ```
    /// # use devela_micros::{Spectrum48Machine, SpectrumSnapshot};
    /// let (rom, mut ram) = ([0; 0x4000], [0; 0xC000]);
    /// let mut machine = Spectrum48Machine::boot(&rom, &mut ram);
    /// machine.bus.ram[0] = 5;
    /// let mut snapshot = [0; SpectrumSnapshot::MAX_Z80_LEN];
    /// let len = machine.save_z80(&mut snapshot);
    ///
    /// machine.reset();
    /// machine.load_snapshot(SpectrumSnapshot::Z80, &snapshot[..len]).unwrap();
    /// assert_eq!(machine.bus.ram[0], 5);
    /// ```
    pub fn load_snapshot(&mut self, format: SpectrumSnapshot, data: &[u8]) -> Result<(), Error> {
        let (cpu, border, phase) = match format {
            SpectrumSnapshot::Z80 => self.load_z80(data)?,
            SpectrumSnapshot::Sna => self.load_sna(data)?,
        };
        (self.cpu, self.bus.ula) = (cpu, SpectrumUlaOut::new(border));
        self.bus.keys = SpectrumKeys::NONE;
        self.set_phase(phase);
        Ok(())
    }

    /// Writes a snapshot with the state of the machine, returning its length.
    ///
    /// It's a `.z80` of version 3, that has everything but a very few details
    /// that last for a single instruction, and that the other emulators can read.
    pub fn save_z80(&self, out: &mut [u8; SpectrumSnapshot::MAX_Z80_LEN]) -> usize {
        let cpu = &self.cpu;
        let [af, bc, de, hl] = cpu.alternate.map(u16::to_be_bytes);
        // Here the program counter has gone beyond HALT, and there it hasn't.
        let pc = cpu.pc.wrapping_sub(u16::from(cpu.halted));
        out[..HEADER].fill(0);
        for (at, byte) in [
            (0, cpu.a),
            (1, cpu.f),
            (2, cpu.c),
            (3, cpu.b),
            (4, cpu.l),
            (5, cpu.h),
            // 6 and 7, a program counter of 0, tell that there's another header
            (10, cpu.i),
            (11, cpu.r & 0x7F),
            (12, cpu.r >> 7 | (self.bus.ula.border() as u8) << 1),
            (13, cpu.e),
            (14, cpu.d),
            (15, bc[1]),
            (16, bc[0]),
            (17, de[1]),
            (18, de[0]),
            (19, hl[1]),
            (20, hl[0]),
            (21, af[0]),
            (22, af[1]),
            (27, u8::from(cpu.iff1)),
            (28, u8::from(cpu.iff2)),
            (29, cpu.im),
            // 34, the model, is 0 for a 48K
            (57, ((self.phase() / QUARTER + 3) % 4) as u8),
        ] {
            out[at] = byte;
        }
        for (at, word) in [
            (8, cpu.sp),
            (23, cpu.iy),
            (25, cpu.ix),
            (30, MORE as u16),
            (32, pc),
            (55, (QUARTER - 1 - self.phase() % QUARTER) as u16),
        ] {
            out[at..at + 2].copy_from_slice(&word.to_le_bytes());
        }
        let mut len = HEADER;
        for (number, page) in PAGES.into_iter().zip(self.bus.ram.as_chunks::<PAGE>().0) {
            let block = &mut out[len + 3..len + 3 + PAGE];
            let packed = pack(page, block);
            is! { packed.is_none(), block.copy_from_slice(page) }
            let count = packed.map_or(u16::MAX, |len| len as u16);
            out[len..len + 2].copy_from_slice(&count.to_le_bytes());
            out[len + 2] = number;
            len += 3 + packed.unwrap_or(PAGE);
        }
        len
    }

    /// Reads a `.z80`, returning the state that goes besides the memory.
    fn load_z80(&mut self, data: &[u8]) -> Result<(Z80Cpu, SpectrumColor, u32), Error> {
        let (head, rest) = data.split_first_chunk::<30>().ok_or(Error::Invalid)?;
        let word = |at: usize| u16::from_le_bytes([head[at], head[at + 1]]);
        // An old mistake that has to be accepted.
        let flags = is![head[12] == 0xFF, 1, head[12]];
        let mut cpu = Z80Cpu {
            a: head[0],
            f: head[1],
            c: head[2],
            b: head[3],
            l: head[4],
            h: head[5],
            pc: word(6),
            sp: word(8),
            i: head[10],
            r: head[11] & 0x7F | flags << 7,
            e: head[13],
            d: head[14],
            alternate: [u16::from_be_bytes([head[21], head[22]]), word(15), word(17), word(19)],
            iy: word(23),
            ix: word(25),
            iff1: head[27] != 0,
            iff2: head[28] != 0,
            im: head[29] & 3,
            ..Z80Cpu::default()
        };
        is! { cpu.im == 3, return Err(Error::Invalid) }
        let border = SpectrumColor::from_u8(flags >> 1 & 7);
        if cpu.pc != 0 {
            // Version 1: all the memory together.
            let packed = flags & 0x20 != 0;
            unpack(rest, packed, RAM, |_, _| {})?;
            unpack(rest, packed, RAM, |at, byte| self.bus.ram[at] = byte)?;
            return Ok((cpu, border, 0));
        }

        let (len, rest) = rest.split_first_chunk().ok_or(Error::Invalid)?;
        let len = usize::from(u16::from_le_bytes(*len));
        is! { !matches!(len, 23 | 54 | 55) || rest.len() < len, return Err(Error::Invalid) }
        let (more, blocks) = rest.split_at(len);
        cpu.pc = u16::from_le_bytes([more[0], more[1]]);
        // The 48K, alone, with an Interface 1 or with an MGT. The others have other memory.
        let is_48k = matches!((more[2], len), (0 | 1, _) | (3, 54 | 55)) && more[5] & 0x80 == 0;
        is! { !is_48k, return Err(Error::OtherModel) }
        let mut phase = 0;
        if len > 23 {
            // It counts down in each quarter, and they start by the last one.
            let left = u32::from(u16::from_le_bytes([more[23], more[24]]));
            let quarter = (u32::from(more[25]) + 1) % 4;
            phase = quarter * QUARTER + (QUARTER - 1).saturating_sub(left);
        }
        // First to know that everything is right, and then to do it.
        for write in [false, true] {
            let (mut blocks, mut found) = (blocks, 0);
            while let Some((&[low, high, number], rest)) = blocks.split_first_chunk() {
                let count = u16::from_le_bytes([low, high]);
                let packed = count != u16::MAX;
                let count = is![packed, usize::from(count), PAGE];
                is! { rest.len() < count, return Err(Error::Invalid) }
                let (block, rest) = rest.split_at(count);
                // There can be others, like the ROM of an interface.
                if let Some(i) = PAGES.iter().position(|&page| page == number) {
                    let start = i * PAGE;
                    unpack(block, packed, PAGE, |at, byte| {
                        is! { write, self.bus.ram[start + at] = byte }
                    })?;
                    found |= 1 << i;
                }
                blocks = rest;
            }
            is! { found != 0b111 || !blocks.is_empty(), return Err(Error::Invalid) }
        }
        Ok((cpu, border, phase))
    }

    /// Reads a `.sna`, returning the state that goes besides the memory.
    fn load_sna(&mut self, data: &[u8]) -> Result<(Z80Cpu, SpectrumColor, u32), Error> {
        // The ones of the 128K continue after the memory.
        is! { matches!(data.len(), 131_103 | 147_487), return Err(Error::OtherModel) }
        is! { data.len() != SNA_HEADER + RAM, return Err(Error::Invalid) }
        let (head, ram) = data.split_at(SNA_HEADER);
        let word = |at: usize| u16::from_le_bytes([head[at], head[at + 1]]);
        let iff = head[19] & 4 != 0;
        let mut cpu = Z80Cpu {
            i: head[0],
            alternate: [word(7), word(5), word(3), word(1)],
            l: head[9],
            h: head[10],
            e: head[11],
            d: head[12],
            c: head[13],
            b: head[14],
            iy: word(15),
            ix: word(17),
            iff1: iff,
            iff2: iff,
            r: head[20],
            f: head[21],
            a: head[22],
            sp: word(23),
            im: head[25],
            ..Z80Cpu::default()
        };
        is! { cpu.im > 2 || head[26] > 7, return Err(Error::Invalid) }
        self.bus.ram.copy_from_slice(ram);
        // It was saved by an interrupt, that left the program counter in the stack.
        let [low, high] = [cpu.sp, cpu.sp.wrapping_add(1)].map(|at| self.bus.read(at));
        cpu.pc = u16::from_le_bytes([low, high]);
        cpu.sp = cpu.sp.wrapping_add(2);
        Ok((cpu, SpectrumColor::from_u8(head[26]), 0))
    }
}

/// The byte that starts a repetition, twice, followed by how many and by which byte.
const MARK: u8 = 0xED;

/// Reads `len` bytes, giving each one with its position.
fn unpack(
    data: &[u8],
    packed: bool,
    len: usize,
    mut put: impl FnMut(usize, u8),
) -> Result<(), Error> {
    let (mut rest, mut at) = (data, 0);
    while at < len {
        let (count, byte) = match rest {
            [MARK, MARK, count, byte, after @ ..] if packed => {
                rest = after;
                (usize::from(*count), *byte)
            }
            [byte, after @ ..] => {
                rest = after;
                (1, *byte)
            }
            [] => return Err(Error::Invalid),
        };
        is! { count == 0 || at + count > len, return Err(Error::Invalid) }
        (at..at + count).for_each(|at| put(at, byte));
        at += count;
    }
    Ok(())
}
/// Writes the bytes with their repetitions together, returning how many,
/// or `None` if it would take the same or more.
fn pack(data: &[u8], out: &mut [u8]) -> Option<usize> {
    let (mut rest, mut len, mut after_mark) = (data, 0, false);
    while let [byte, ..] = *rest {
        let count = rest.iter().take(255).take_while(|&&b| b == byte).count();
        // The byte after a single mark can't start a repetition: it would seem to be earlier.
        let repeats = !after_mark && (count > 4 || byte == MARK && count > 1);
        let (piece, count): (&[u8], _) =
            is![repeats, (&[MARK, MARK, count as u8, byte], count), (&[byte], 1)];
        out.get_mut(len..len + piece.len())?.copy_from_slice(piece);
        len += piece.len();
        after_mark = !repeats && byte == MARK;
        rest = &rest[count..];
    }
    (len < data.len()).then_some(len)
}

#[cfg(test)]
mod _test {
    use super::*;
    extern crate std;
    use std::{vec, vec::Vec};

    const ROM: &[u8; 0x4000] = &[0x55; 0x4000];
    const MAX: usize = SpectrumSnapshot::MAX_Z80_LEN;

    fn save(machine: &Spectrum48Machine<'_>) -> Vec<u8> {
        let mut out = vec![1; MAX];
        let len = machine.save_z80(out.as_mut_slice().try_into().unwrap());
        out[..len].to_vec()
    }
    /// A memory with everything that is difficult to pack.
    fn fill(ram: &mut [u8; RAM]) {
        let pieces: [&[u8]; 9] = [
            &[0; 300],
            &[MARK],
            &[0; 9],
            &[MARK; 2],
            &[MARK; 1],
            &[7; 4],
            &[MARK; 600],
            &[1, MARK, 2, MARK, MARK, 3, 3, 3, 3, 3],
            &[MARK, 5, 5, 5, 5, 5, 5, 5],
        ];
        let bytes = pieces.concat();
        for (i, byte) in ram.iter_mut().enumerate() {
            // The last page is noise, that can't be made smaller.
            let noise = (i as u32).wrapping_mul(2_654_435_761) >> 24;
            *byte = is![i < 2 * PAGE, bytes[i % bytes.len()], noise as u8];
        }
        ram[RAM - 1] = MARK;
    }
    const CPU: Z80Cpu = Z80Cpu {
        a: 1,
        f: 2,
        b: 3,
        c: 4,
        d: 5,
        e: 6,
        h: 7,
        l: 8,
        pc: 0x8123,
        sp: 0xFF40,
        ix: 0x1112,
        iy: 0x1314,
        i: 0x3F,
        r: 0x9A,
        alternate: [0x2122, 0x2324, 0x2526, 0x2728],
        im: 2,
        iff1: true,
        iff2: true,
        ei_delay: false,
        halted: false,
    };

    #[test]
    fn saved_and_restored() {
        let (mut ram, mut other) = ([0; RAM], [9; RAM]);
        let mut machine = Spectrum48Machine::boot(ROM, &mut ram);
        (machine.bus.ula, machine.cpu) = (SpectrumUlaOut::new(SpectrumColor::Cyan), CPU);
        fill(machine.bus.ram);
        let ram = *machine.bus.ram;
        let mut restored = Spectrum48Machine::boot(ROM, &mut other);
        for phase in [0, 1, 17_471, 17_472, 35_000, 52_416, 69_887] {
            machine.set_phase(phase);
            let data = save(&machine);
            assert!(data.len() < MAX && data.len() > PAGE);
            restored.load_snapshot(SpectrumSnapshot::Z80, &data).unwrap();
            assert_eq!((restored.cpu, restored.phase()), (CPU, phase));
            assert_eq!(restored.bus.ula.border(), SpectrumColor::Cyan);
            assert!(*restored.bus.ram == ram);
        }
        // the other kinds of the same computer
        let mut data = save(&machine);
        data[34] = 1;
        assert!(restored.load_snapshot(SpectrumSnapshot::Z80, &data).is_ok());
        // HALT is executed again
        (machine.cpu.halted, machine.bus.ram[0x4122]) = (true, 0x76);
        restored.load_snapshot(SpectrumSnapshot::Z80, &save(&machine)).unwrap();
        assert_eq!((restored.cpu.pc, restored.cpu.halted), (0x8122, false));
        restored.set_phase(100);
        restored.step().unwrap();
        assert_eq!((restored.cpu.pc, restored.cpu.halted), (0x8123, true));
    }

    #[test]
    fn older_versions() {
        let mut ram = [0; RAM];
        let mut machine = Spectrum48Machine::boot(ROM, &mut ram);
        machine.cpu = CPU;
        fill(machine.bus.ram);
        let ram = *machine.bus.ram;
        let v3 = save(&machine);

        // the first one, with the memory as it is, and packed, with or without its end
        let mut v1 = v3[..30].to_vec();
        v1[6..8].copy_from_slice(&CPU.pc.to_le_bytes());
        let mut packed = v1.clone();
        packed[12] |= 0x20;
        let mut block = vec![0; 2 * RAM];
        let len = pack(&ram, &mut block).unwrap_or_else(|| {
            let data = [&ram[..], &[0; RAM]].concat();
            pack(&data, &mut block).unwrap()
        });
        packed.extend(&block[..len]);
        v1.extend(ram);
        let ended = [&packed[..], &[0, MARK, MARK, 0]].concat();
        // the second one, with a shorter header
        let mut v2 = v3.clone();
        v2.drain(30 + 2 + 23..HEADER);
        v2[30] = 23;
        for data in [v1, packed, ended, v2] {
            machine.reset();
            machine.load_snapshot(SpectrumSnapshot::Z80, &data).unwrap();
            assert_eq!((machine.cpu, machine.phase()), (CPU, 0));
            assert!(*machine.bus.ram == ram);
        }
    }

    #[test]
    fn sna() {
        let mut ram = [0; RAM];
        fill(&mut ram);
        ram[0xFF40 - 0x4000..][..2].copy_from_slice(&0x8123_u16.to_le_bytes());
        #[rustfmt::skip]
        let head = [
            0x3F, 0x28, 0x27, 0x26, 0x25, 0x24, 0x23, 0x22, 0x21, 8, 7, 6, 5, 4, 3,
            0x14, 0x13, 0x12, 0x11, 4, 0x9A, 2, 1, 0x40, 0xFF, 2, 6,
        ];
        let data = [&head[..], &ram].concat();
        let mut other = [0; RAM];
        let mut machine = Spectrum48Machine::boot(ROM, &mut other);
        machine.load_snapshot(SpectrumSnapshot::Sna, &data).unwrap();
        assert_eq!(machine.cpu, Z80Cpu { sp: 0xFF42, ..CPU });
        assert_eq!(machine.bus.ula.border(), SpectrumColor::Yellow);
        assert!(*machine.bus.ram == ram);

        let sna = |data: &[u8]| {
            let mut ram = [0; RAM];
            Spectrum48Machine::boot(ROM, &mut ram).load_snapshot(SpectrumSnapshot::Sna, data)
        };
        assert_eq!(sna(&data[1..]), Err(Error::Invalid));
        assert_eq!(sna(&vec![0; 131_103]), Err(Error::OtherModel));
    }

    #[test]
    fn damaged() {
        let (mut ram, mut other) = ([0; RAM], [9; RAM]);
        fill(&mut ram);
        let mut machine = Spectrum48Machine::boot(ROM, &mut ram);
        machine.cpu = CPU;
        fill(machine.bus.ram);
        let data = save(&machine);
        let mut machine = Spectrum48Machine::boot(ROM, &mut other);
        machine.bus.ram.fill(9);
        let mut load = |data: &[u8]| {
            let result = machine.load_snapshot(SpectrumSnapshot::Z80, data);
            if result.is_err() {
                // it's left as it was
                assert_eq!((machine.cpu, machine.phase()), (Z80Cpu::default(), 0));
                assert!(machine.bus.ram.iter().all(|&byte| byte == 9));
            }
            result
        };
        for len in (0..100).chain([data.len() / 2, data.len() - PAGE, data.len() - 1]) {
            assert_eq!(load(&data[..len]), Err(Error::Invalid), "{len}");
        }
        let changed = |at: usize, byte: u8| {
            let mut data = data.clone();
            data[at] = byte;
            data
        };
        assert_eq!(load(&changed(29, 3)), Err(Error::Invalid));
        assert_eq!(load(&changed(30, 10)), Err(Error::Invalid));
        assert_eq!(load(&changed(HEADER + 2, 7)), Err(Error::Invalid));
        // the first repetition has no bytes
        assert_eq!(load(&changed(HEADER + 5, 0)), Err(Error::Invalid));
        for (at, byte) in [(34, 4), (34, 2), (34, 14), (37, 0x80)] {
            assert_eq!(load(&changed(at, byte)), Err(Error::OtherModel));
        }
        // any other damage is only noticed or not, without panicking
        for at in (0..HEADER + 40).chain((HEADER..data.len()).step_by(97)) {
            for byte in [0, 1, MARK, 0xFF] {
                let mut other = [9; RAM];
                let mut machine = Spectrum48Machine::boot(ROM, &mut other);
                let _ = machine.load_snapshot(SpectrumSnapshot::Z80, &changed(at, byte));
            }
        }
    }

    #[test]
    fn formats() {
        assert_eq!(SpectrumSnapshot::from_extension("Z80"), Some(SpectrumSnapshot::Z80));
        assert_eq!(SpectrumSnapshot::from_extension("sna"), Some(SpectrumSnapshot::Sna));
        assert_eq!(SpectrumSnapshot::from_extension("tap"), None);
    }
}
