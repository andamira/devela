//! A fixed Sudoku solution on any RGB canvas.

use crate::grid::Grid;
use devela::{Canvas, FontBitmap, Fonts, RegionS2};

pub const PAGE: [u8; 3] = [9, 15, 29];

fn digit(i: usize, j: usize) -> u8 {
    ((i + 3 * j + j / 3) % 9) as u8 + 1
}

pub fn draw<C: Canvas<Unit = u32, Color = [u8; 3]>>(
    canvas: &mut C,
    grid: Grid,
    selected: u8,
) -> Result<(), C::Error> {
    let Grid { left, top, cell } = grid;
    let (col, row) = (usize::from(selected % 9), usize::from(selected / 9));
    let gap = cell / 24;
    let size = (cell - gap) as u32;
    let scale = size / 22;
    for j in 0..9 {
        for i in 0..9 {
            let x = (left + i * cell + gap) as u32;
            let y = (top + j * cell + gap) as u32;
            let n = digit(i, j);
            let same = n == digit(col, row);
            let (paper, ink) = match (i == col, j == row) {
                (true, true) => ([255, 215, 132], PAGE),
                (true, _) | (_, true) => ([95, 211, 255], PAGE),
                _ if same => ([103, 70, 40], [255, 215, 132]),
                _ if (i / 3 + j / 3) % 2 == 0 => ([79, 74, 124], [235, 231, 255]),
                _ => ([37, 49, 68], [216, 226, 242]),
            };
            canvas.canvas_fill_region(RegionS2::from_xy_wh(x, y, size, size), paper)?;
            if scale == 0 {
                continue;
            }
            let x = x + (size - 8 * scale) / 2;
            let y = y + (size - 16 * scale) / 2;
            let mut result = Ok(());
            Fonts::TERMIVELA_8_16_BOLD.glyph_pixels(char::from(b'0' + n), &mut |dx, dy| {
                if result.is_ok() && dx >= 0 && dy >= 0 {
                    let px = x + dx as u32 * scale;
                    let py = y + dy as u32 * scale;
                    result =
                        canvas.canvas_fill_region(RegionS2::from_xy_wh(px, py, scale, scale), ink);
                }
            });
            result?;
        }
    }
    Ok(())
}

#[test]
fn every_unit_contains_all_digits() {
    for k in 0..9 {
        let (mut row, mut col, mut block) = (0u16, 0u16, 0u16);
        for n in 0..9 {
            row |= 1 << digit(n, k);
            col |= 1 << digit(k, n);
            block |= 1 << digit(3 * (k % 3) + n % 3, 3 * (k / 3) + n / 3);
        }
        assert_eq!([row, col, block], [0x3fe; 3]);
    }
}
