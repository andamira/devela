//
//! Host convenience: enter an ordinary BASIC command through the keyboard.
//

use devela_micros::{
    ComputerSpectrum48 as S, Spectrum48Machine, SpectrumKey as K, SpectrumKeys, Z80Unsupported,
};

/// Wait for cold boot, then enter LOAD "" through the ROM's keyboard scanner.
pub(super) fn load_command(guest: &mut Spectrum48Machine<'_>) -> Result<(), Z80Unsupported> {
    for _ in 0..200 {
        guest.frame()?;
    }
    let key = |key| SpectrumKeys::NONE.with(key);
    // The original ROM enters whole keywords, and J is the one of LOAD.
    // Others, like OpenSE BASIC, expect its letters.
    type_keys(guest, &[key(K::J)])?;
    if first_typed(guest) != LOAD {
        let delete = key(K::CapsShift).with(K::Num0);
        type_keys(guest, &[delete, key(K::L), key(K::O), key(K::A), key(K::D), key(K::Space)])?;
    }
    let quote = key(K::SymbolShift).with(K::P);
    type_keys(guest, &[quote, quote, key(K::Enter)])
}

/// The code of the keyword LOAD.
const LOAD: u8 = 0xEF;

/// Returns the first character of the line being typed.
fn first_typed(guest: &Spectrum48Machine<'_>) -> u8 {
    /// The system variable with the address of that line.
    const E_LINE: u16 = 0x5C59;
    let ram = |address: u16| guest.bus.ram[usize::from(address.saturating_sub(S::RAM_ADDR))];
    ram(u16::from_le_bytes([ram(E_LINE), ram(E_LINE + 1)]))
}

pub(super) fn type_keys(
    guest: &mut Spectrum48Machine<'_>,
    keys: &[SpectrumKeys],
) -> Result<(), Z80Unsupported> {
    for &keys in keys {
        guest.bus.keys = keys;
        for _ in 0..5 {
            guest.frame()?;
        }
        guest.bus.keys = SpectrumKeys::NONE;
        for _ in 0..5 {
            guest.frame()?;
        }
    }
    Ok(())
}
