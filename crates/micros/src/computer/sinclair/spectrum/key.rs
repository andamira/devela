//
//! Defines [`SpectrumKey`], [`SpectrumKeys`].
//

use crate::{is, whilst};

#[rustfmt::skip]
#[allow(missing_docs)]
#[doc = crate::_tags!(hw interaction)]
/// A key in the classic ZX Spectrum 40-key keyboard matrix.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum", enum SpectrumKey),
    test_size_of(SpectrumKey = 1|8; niche Option),
}]
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpectrumKey {
    CapsShift = 0x00,
    Z         = 0x01,
    X         = 0x02,
    C         = 0x03,
    V         = 0x04,

    A         = 0x08,
    S         = 0x09,
    D         = 0x0A,
    F         = 0x0B,
    G         = 0x0C,

    Q         = 0x10,
    W         = 0x11,
    E         = 0x12,
    R         = 0x13,
    T         = 0x14,

    Num1      = 0x18,
    Num2      = 0x19,
    Num3      = 0x1A,
    Num4      = 0x1B,
    Num5      = 0x1C,

    Num0      = 0x20,
    Num9      = 0x21,
    Num8      = 0x22,
    Num7      = 0x23,
    Num6      = 0x24,

    P         = 0x28,
    O         = 0x29,
    I         = 0x2A,
    U         = 0x2B,
    Y         = 0x2C,

    Enter     = 0x30,
    L         = 0x31,
    K         = 0x32,
    J         = 0x33,
    H         = 0x34,

    Space     = 0x38,
    SymbolShift = 0x39,
    M         = 0x3A,
    N         = 0x3B,
    B         = 0x3C,
}

impl SpectrumKey {
    /// Returns this key's keyboard half-row index (`0..=7`).
    #[must_use]
    pub const fn half_row(self) -> u8 {
        (self as u8) >> 3
    }
    /// Returns this key's bit index within its half-row (`0..=4`).
    #[must_use]
    pub const fn bit(self) -> u8 {
        (self as u8) & 0x07
    }
    /// Returns this key's bit mask within its half-row.
    #[must_use]
    pub const fn mask(self) -> u8 {
        1 << self.bit()
    }
    /// Returns the complete 16-bit Z80 I/O address selecting this key's half-row.
    // FEFE  Caps Z X C V
    // FDFE  A S D F G
    // FBFE  Q W E R T
    // F7FE  1 2 3 4 5
    // EFFE  0 9 8 7 6
    // DFFE  P O I U Y
    // BFFE  Enter L K J H
    // 7FFE  Space Sym M N B
    #[must_use]
    pub const fn port(self) -> u16 {
        let high = !(1_u8 << self.half_row());
        ((high as u16) << 8) | 0xFE
    }
}

#[doc = crate::_tags!(hw interaction state)]
/// A snapshot of the ZX Spectrum keyboard matrix.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum", struct SpectrumKeys),
    test_size_of(SpectrumKeys = 8|64; niche !Option),
}]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SpectrumKeys([u8; 8]);

impl SpectrumKeys {
    /// No keys pressed.
    pub const NONE: Self = Self([0; 8]);

    #[allow(dead_code, reason = "TEMP")]
    pub(crate) const fn new(rows: [u8; 8]) -> Self {
        Self(rows)
    }

    /// Returns the same keys with `key` pressed too.
    #[must_use]
    pub const fn with(mut self, key: SpectrumKey) -> Self {
        self.0[key.half_row() as usize] |= key.mask();
        self
    }

    /// Returns the same keys with `key` released.
    #[must_use]
    pub const fn without(mut self, key: SpectrumKey) -> Self {
        self.0[key.half_row() as usize] &= !key.mask();
        self
    }

    /// Active-low D0..D4 for all keyboard half-rows selected by A8..A15.
    #[must_use]
    pub const fn read_rows(&self, port: u16) -> u8 {
        let mut bits = 0x1F;
        let mut row = 0;
        while row < 8 {
            if port & (0x100 << row) == 0 {
                bits &= !self.0[row];
            }
            row += 1;
        }
        bits
    }

    /// Returns whether `key` is pressed.
    #[must_use]
    #[inline(always)]
    pub const fn is_pressed(&self, key: SpectrumKey) -> bool {
        self.0[key.half_row() as usize] & key.mask() != 0
    }
    /// Returns whether `key` became pressed since `previous`.
    #[must_use]
    #[inline(always)]
    pub const fn just_pressed(&self, previous: &Self, key: SpectrumKey) -> bool {
        let (row, mask) = (key.half_row() as usize, key.mask());
        self.0[row] & !previous.0[row] & mask != 0
    }
    /// Returns whether `key` became released since `previous`.
    #[must_use]
    #[inline(always)]
    pub const fn just_released(&self, previous: &Self, key: SpectrumKey) -> bool {
        let (row, mask) = (key.half_row() as usize, key.mask());
        previous.0[row] & !self.0[row] & mask != 0
    }

    /// Returns the first key with a character that became pressed since `previous`.
    ///
    /// Letters are uppercase, `Enter` is `\r`, and both shifts are left out.
    #[must_use]
    pub const fn just_pressed_ascii(&self, previous: &Self) -> Option<u8> {
        const ASCII: [&[u8; 5]; 8] =
            [b"\0ZXCV", b"ASDFG", b"QWERT", b"12345", b"09876", b"POIUY", b"\rLKJH", b" \0MNB"];
        whilst! { row in 0..8; {
            let mut new = self.0[row] & !previous.0[row];
            // Most rows have nothing new.
            is! { new != 0, {
                whilst! { bit in 0..5; {
                    let key = ASCII[row][bit];
                    is! { new & 1 != 0 && key != 0, return Some(key) }
                    new >>= 1;
                }}
            }}
        }}
        None
    }
}

#[cfg(test)]
mod _test {
    use super::{SpectrumKey as Key, *};

    #[test]
    fn just_pressed_ascii() {
        use Key::*;
        let press = |keys: &[Key]| {
            let mut rows = [0; 8];
            keys.iter().for_each(|key| rows[key.half_row() as usize] |= key.mask());
            SpectrumKeys::new(rows)
        };
        for (key, ascii) in [
            (Z, b'Z'),
            (G, b'G'),
            (Q, b'Q'),
            (Num1, b'1'),
            (Num5, b'5'),
            (Num0, b'0'),
            (Num6, b'6'),
            (P, b'P'),
            (Enter, b'\r'),
            (H, b'H'),
            (Space, b' '),
            (B, b'B'),
        ] {
            assert_eq!(press(&[key]).just_pressed_ascii(&SpectrumKeys::NONE), Some(ascii));
            assert_eq!(press(&[key]).just_pressed_ascii(&press(&[key])), None);
        }
        assert_eq!(press(&[CapsShift, SymbolShift]).just_pressed_ascii(&SpectrumKeys::NONE), None);
        assert_eq!(press(&[A, CapsShift, M]).just_pressed_ascii(&press(&[A])), Some(b'M'));
    }
}
