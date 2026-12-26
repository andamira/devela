//
//! Enters ordinary BASIC commands through the keyboard.
//

use crate::{ComputerSpectrum48 as S, SpectrumKey as K, SpectrumKeys, Z80Unsupported};
use crate::{Spectrum48Machine, is};

/// The code of the keyword LOAD.
const LOAD: u8 = 0xEF;

/// # Typing
impl Spectrum48Machine<'_> {
    /// Presses some keys, one after another, and runs the frames that the ROM needs to see them.
    ///
    /// # Errors
    /// Returns an error if the machine finds an unsupported instruction.
    pub fn type_keys(&mut self, keys: &[SpectrumKeys]) -> Result<(), Z80Unsupported> {
        for &keys in keys {
            for keys in [keys, SpectrumKeys::NONE] {
                self.bus.keys = keys;
                for _ in 0..5 {
                    self.frame()?;
                }
            }
        }
        Ok(())
    }

    /// Waits for the ROM to start, and enters the command `LOAD ""`.
    ///
    /// The original ROM enters whole keywords, and others, like the one of OpenSE BASIC,
    /// expect their letters. It enters the one that the ROM understands.
    ///
    /// # Errors
    /// Returns an error if the machine finds an unsupported instruction.
    pub fn type_load(&mut self) -> Result<(), Z80Unsupported> {
        for _ in 0..200 {
            self.frame()?;
        }
        let key = |key| SpectrumKeys::NONE.with(key);
        self.type_keys(&[key(K::J)])?;
        if self.first_typed() != LOAD {
            let delete = key(K::CapsShift).with(K::Num0);
            self.type_keys(&[delete, key(K::L), key(K::O), key(K::A), key(K::D), key(K::Space)])?;
        }
        let quote = key(K::SymbolShift).with(K::P);
        self.type_keys(&[quote, quote, key(K::Enter)])
    }

    /// Returns the first character of the line being typed.
    fn first_typed(&self) -> u8 {
        /// The system variable with the address of that line.
        const E_LINE: u16 = 0x5C59;
        let ram = |address: u16| {
            is![address < S::RAM_ADDR, 0, self.bus.ram[(address - S::RAM_ADDR) as usize]]
        };
        ram(u16::from_le_bytes([ram(E_LINE), ram(E_LINE + 1)]))
    }
}
