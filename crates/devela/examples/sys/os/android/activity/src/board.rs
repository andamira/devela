//
//! A fixed Sudoku solution in logical UI coordinates.
//

use devela::{Lunit, UiDraw, UiRect};

pub type Draw = UiDraw<[u8; 3], &'static str>;
pub const CELL: i32 = 24;
const DIGITS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];

pub const PAGE: [u8; 3] = [9, 15, 29];

fn digit(i: usize, j: usize) -> u8 {
    ((i + 3 * j + j / 3) % 9) as u8 + 1
}

fn rect(x: i32, y: i32, w: i32, h: i32) -> UiRect {
    UiRect::from_xy_wh(Lunit::px(x), Lunit::px(y), Lunit::px(w), Lunit::px(h))
}

pub fn draw(draws: &mut Vec<Draw>, selected: u8, pulse: bool) {
    draws.clear();
    let (col, row) = (usize::from(selected % 9), usize::from(selected / 9));
    for j in 0..9 {
        for i in 0..9 {
            let x = i as i32 * CELL;
            let y = j as i32 * CELL;
            let n = digit(i, j);
            let same = n == digit(col, row);
            let (paper, ink) = match (i == col, j == row) {
                (true, true) if pulse => ([255, 245, 215], PAGE),
                (true, true) => ([255, 215, 132], PAGE),
                (true, _) | (_, true) => ([95, 211, 255], PAGE),
                _ if same => ([103, 70, 40], [255, 215, 132]),
                _ if (i / 3 + j / 3) % 2 == 0 => ([79, 74, 124], [235, 231, 255]),
                _ => ([37, 49, 68], [216, 226, 242]),
            };
            let tile = rect(x + 1, y + 1, CELL - 1, CELL - 1);
            draws.push(UiDraw::rect_fill(tile, paper));
            if (i, j) == (col, row) {
                draws.push(UiDraw::rect_stroke(tile, Lunit::px(1), [255, 245, 215]));
            }
            draws.push(UiDraw::text(rect(x + 8, y + 4, 8, 16), DIGITS[n as usize - 1], ink));
        }
    }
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
