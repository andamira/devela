//
//! Decodes the display file in ordinary memory.
//

use crate::{ComputerSpectrum48 as S, SpectrumAttribute, is, whilst};

impl S {
    /// Decodes one active display line from a .scr image or a RAM view.
    ///
    /// Set `flash` during the inverted half of the FLASH cycle. Returns false
    /// and leaves `out` untouched if the scanline is outside the display.
    #[must_use]
    pub const fn screen_line_rgb8(
        screen: &[u8; Self::SCREEN_LEN as usize],
        y: u8,
        flash: bool,
        out: &mut [[u8; 3]; Self::SCREEN_WIDTH as usize],
    ) -> bool {
        let Some(bitmap) = Self::bitmap_offset(0, y) else { return false };
        let Some(attrs) = Self::attribute_offset(0, y >> 3) else { return false };
        whilst! { col in 0..Self::SCREEN_COLUMNS as usize; {
            let attr = SpectrumAttribute::from_u8(
                screen[Self::SCREEN_BITMAP_LEN as usize + attrs as usize + col]);
            let ink = attr.ink().to_rgb8(attr.is_bright());
            let paper = attr.paper().to_rgb8(attr.is_bright());
            let mut bits = screen[bitmap as usize + col];
            is! { flash && attr.is_flash(), bits = !bits }
            whilst! { bit in 0..8; {
                out[col * 8 + bit] = if bits & (0x80 >> bit) != 0 { ink } else { paper };
            }}
        }}
        true
    }
}

#[cfg(test)]
mod _test {
    use super::S;

    #[test]
    fn screen_lines() {
        let mut screen = [0; 6912];
        let mut row = [[0; 3]; 256];
        for (y, offset) in [(0, 0), (1, 256), (8, 32), (64, 2048), (128, 4096), (191, 6112)] {
            screen.fill(0);
            screen[offset + 31] = 0x81;
            screen[6144 + y as usize / 8 * 32 + 31] = 0xCA; // flashing bright red on blue
            for flash in [false, true] {
                assert!(S::screen_line_rgb8(&screen, y, flash, &mut row));
                assert_eq!(row[247], [0; 3]);
                assert_eq!(row[248], row[255]);
                assert_eq!(row[248], if flash { [0, 0, 255] } else { [255, 0, 0] });
                assert_eq!(row[249], if flash { [255, 0, 0] } else { [0, 0, 255] });
            }
        }
        let before = row;
        assert!(!S::screen_line_rgb8(&screen, 192, false, &mut row));
        assert_eq!(row, before);
    }
}
