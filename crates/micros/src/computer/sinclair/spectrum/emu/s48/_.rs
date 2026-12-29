//
//! Spectrum 48K memory and output ports.
//

mod basic;
mod border;
mod host;
mod machine;
mod picture;
mod snapshot;
pub use border::{Spectrum48Border, Spectrum48BorderFrame};
pub use host::Spectrum48Host;
pub use machine::Spectrum48Machine;
pub use picture::Spectrum48Picture;
pub use snapshot::{SpectrumSnapshot, SpectrumSnapshotError};

use crate::{
    ComputerSpectrum48 as S, SpectrumColor, SpectrumKeys, SpectrumTape, SpectrumUlaOut, Z80Bus,
};

#[doc = crate::_tags!(hw io state)]
/// A flat 48K machine bus. The delays of the ULA are added by [`Spectrum48Machine`].
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", struct Spectrum48Bus),
    #[cfg(target_pointer_width = "32")]
    test_size_of(Spectrum48Bus<'_> = 76),
    #[cfg(target_pointer_width = "64")]
    test_size_of(Spectrum48Bus<'_> = 112),
}]
pub struct Spectrum48Bus<'a> {
    /// Read-only lower 16 KiB.
    pub rom: &'a [u8; S::ROM_LEN as usize],
    /// Writable upper 48 KiB, starting with the display file.
    pub ram: &'a mut [u8; S::RAM_LEN as usize],
    /// Physical keyboard matrix sampled by both the guest and ROM.
    pub keys: SpectrumKeys,
    /// The Kempston joystick, if there's one, as it's read: `000FUDLR`,
    /// with a bit for the fire button and each direction, set while it's pressed.
    pub kempston: Option<u8>,
    /// Mounted tape, if any.
    pub tape: Option<SpectrumTape<'a>>,
    /// Last value written to an even port.
    pub ula: SpectrumUlaOut,
}

impl Spectrum48Bus<'_> {
    /// Returns the level of the speaker, for a [`SpectrumSound`][crate::SpectrumSound].
    ///
    /// Besides the bit of the speaker, much softer, there are the ones of the tape,
    /// when it's written and when it's read.
    pub fn sound_level(&self) -> i16 {
        const SPEAKER: i16 = 20_000;
        const TAPE: i16 = 2_500;
        const MIC: i16 = 1_000;
        let tape = self.tape.as_ref().is_none_or(SpectrumTape::level);
        i16::from(self.ula.ear()) * SPEAKER
            + i16::from(tape) * TAPE
            + i16::from(self.ula.mic()) * MIC
    }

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
    fn input(&mut self, port: u16) -> u8 {
        if port & 1 == 0 {
            let ear = self.tape.as_mut().is_none_or(SpectrumTape::read_ear);
            0xA0 | (u8::from(ear) << 6) | self.keys.read_rows(port)
        } else if port & 0x20 == 0
            && let Some(kempston) = self.kempston
        {
            // The interface only looks at that line, although programs use the port 31.
            kempston
        } else {
            0xFF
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
            tape: None,
            ula: SpectrumUlaOut::default(),
            keys: SpectrumKeys::NONE,
            kempston: None,
        };
        use crate::SpectrumKey::{A, W};
        bus.keys = SpectrumKeys::NONE.with(A).with(W);
        assert_eq!(bus.input(0xF9FE), 0xFC);
        assert_eq!(bus.input(0xFDFE), 0xFE);
        assert_eq!(bus.input(0xF9FF), 0xFF);
        // the joystick is only in its port
        assert_eq!(bus.input(0x001F), 0xFF);
        bus.kempston = Some(0x12);
        assert_eq!(
            [0x001F, 0xFFDF, 0xF9FF, 0xF9FE].map(|port| bus.input(port)),
            [0x12, 0x12, 0xFF, 0xFC]
        );
        let mut tape = SpectrumTape::new(&[2, 0, 0, 0]).unwrap();
        tape.play();
        tape.advance(2168);
        bus.tape = Some(tape);
        assert_eq!(bus.input(0xF9FE), 0xBC);
        assert_eq!(bus.input(0xF9FF), 0xFF);
        bus.tape = None;
        bus.keys = bus.keys.without(A);
        assert_eq!(bus.input(0x00FE), 0xFD);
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
