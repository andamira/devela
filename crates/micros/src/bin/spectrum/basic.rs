//
//! Host convenience: enter an ordinary BASIC command through the keyboard.
//

use devela_micros::{Spectrum48Machine, SpectrumKey as K, SpectrumKeys, Z80Unsupported};

/// Wait for cold boot, then enter LOAD "" through the ROM's keyboard scanner.
pub(super) fn load_command(guest: &mut Spectrum48Machine<'_>) -> Result<(), Z80Unsupported> {
    for _ in 0..200 {
        guest.frame()?;
    }
    let quote = SpectrumKeys::NONE.with(K::SymbolShift).with(K::P);
    type_keys(
        guest,
        &[SpectrumKeys::NONE.with(K::J), quote, quote, SpectrumKeys::NONE.with(K::Enter)],
    )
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
