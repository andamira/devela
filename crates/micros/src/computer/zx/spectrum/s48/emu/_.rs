//
//! Spectrum 48K memory and output ports.
//

use crate::{ComputerSpectrum48 as S, SpectrumColor, SpectrumUlaOut, Z80Bus};

/// A flat 48K machine bus. No contention, keyboard or interrupt timing yet.
pub struct Spectrum48Bus<'a> {
    /// Read-only lower 16 KiB.
    pub rom: &'a [u8; S::ROM_LEN as usize],
    /// Writable upper 48 KiB, starting with the display file.
    pub ram: &'a mut [u8; S::RAM_LEN as usize],
    /// Last value written to an even port.
    pub ula: SpectrumUlaOut,
}

impl Spectrum48Bus<'_> {
    /// Borrows the active display file without copying.
    pub fn screen(&self) -> &[u8; S::SCREEN_LEN as usize] {
        self.ram.first_chunk().unwrap()
    }
}
impl Z80Bus for Spectrum48Bus<'_> {
    fn read(&mut self, address: u16) -> u8 {
        if address < S::RAM_ADDR {
            self.rom[address as usize]
        } else {
            self.ram[(address - S::RAM_ADDR) as usize]
        }
    }
    fn write(&mut self, address: u16, value: u8) {
        if address >= S::RAM_ADDR {
            self.ram[(address - S::RAM_ADDR) as usize] = value;
        }
    }
    fn output(&mut self, port: u16, value: u8) {
        if port & 1 == 0 {
            self.ula = SpectrumUlaOut::new(SpectrumColor::from_u8(value))
                .with_mic(value & 8 != 0)
                .with_ear(value & 16 != 0);
        }
    }
}

#[cfg(test)]
mod _test {
    use super::*;

    #[test]
    fn memory_and_ports() {
        let mut bus = Spectrum48Bus {
            rom: &[0xFF; 16384],
            ram: &mut [0; 49152],
            ula: SpectrumUlaOut::default(),
        };
        bus.write(0x3FFF, 1);
        bus.write(0x4000, 2);
        bus.write(0xFFFF, 3);
        assert_eq!(bus.read(0x3FFF), 0xFF);
        assert_eq!(bus.screen()[0], 2);
        assert_eq!(bus.read(0xFFFF), 3);
        bus.output(0xFFFC, 0xFB);
        bus.output(0xFFFF, 0);
        assert_eq!(bus.ula.to_u8(), 0x1B);
    }
}
