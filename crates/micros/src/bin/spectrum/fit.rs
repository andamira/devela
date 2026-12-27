//
//! Fits a picture in the space available.
//

use super::host::prelude::*;
use core::ops::Range;
use devela::is;

/// The color of the dots that aren't part of the picture.
pub(super) const TRANSPARENT: u8 = 0xFF;

/// How a picture is enlarged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scale {
    /// A whole number of times, to keep every pixel equal.
    Integer,
    /// As much as possible.
    Fill,
}
impl Scale {
    pub(super) const ALL: [Self; 2] = [Self::Integer, Self::Fill];

    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Integer => "integer",
            Self::Fill => "fill",
        }
    }
    pub(super) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|scale| scale.name() == name)
    }
    pub(super) const fn next(self) -> Self {
        match self {
            Self::Integer => Self::Fill,
            Self::Fill => Self::Integer,
        }
    }
}

/// Returns the size in dots of a picture, as big as possible in the `room` available.
///
/// `aspect` is how many dots are as tall as so many dots wide: `[1, 1]` for square ones.
pub(super) fn fit(
    [w, h]: [usize; 2],
    room: [usize; 2],
    [down, across]: [usize; 2],
    scale: Scale,
) -> [usize; 2] {
    // The height that corresponds to a width, always at least 1.
    let height = |width: usize| (width * h * down / (w * across)).max(1);
    let times = (room[0] / w).min(room[1] * across / (h * down));
    if times > 0 && scale == Scale::Integer {
        return [w * times, height(w * times)];
    }
    let width = room[0].min(room[1] * w * across / (h * down)).max(1);
    [width, height(width).min(room[1])]
}

/// Returns the smallest room, in dots, where [`fit`] doesn't lose any pixel of a picture.
pub(super) fn exact([w, h]: [usize; 2], [down, across]: [usize; 2], scale: Scale) -> [usize; 2] {
    let width = match scale {
        Scale::Integer => w * across.div_ceil(down),
        Scale::Fill => (w * across).div_ceil(down).max(w),
    };
    [width, (width * h * down).div_ceil(w * across)]
}

/// Changes the size of a picture of up to 16 colors, returned row by row.
///
/// Each dot covers the pixels of its column and its row, and it's transparent without any.
/// When it's reduced, a thin detail over a plain background is kept, even if it only
/// covers a third of the dot. Otherwise the text would lose parts of its letters.
pub(super) fn resize(
    source: impl Fn(usize, usize) -> u8,
    size: [usize; 2],
    columns: &[Range<usize>],
    rows: &[Range<usize>],
    out: &mut Vec<u8>,
) {
    out.clear();
    for (y, row) in rows.iter().enumerate() {
        // An enlarged row is the same as the one before.
        if y > 0 && *row == rows[y - 1] {
            out.extend_from_within(out.len() - columns.len()..);
            continue;
        }
        for column in columns {
            if column.is_empty() || row.is_empty() {
                out.push(TRANSPARENT);
                continue;
            }
            if column.len() * row.len() == 1 {
                out.push(source(column.start, row.start));
                continue;
            }
            let mut counts = [0_usize; 16];
            for y in row.clone() {
                column.clone().for_each(|x| counts[usize::from(source(x, y) & 15)] += 1);
            }
            out.push(main_color(&source, [column.start, row.start], size, counts));
        }
    }
}

/// Chooses the color of a dot that covers several pixels.
fn main_color(
    source: &impl Fn(usize, usize) -> u8,
    [x, y]: [usize; 2],
    [w, h]: [usize; 2],
    counts: [usize; 16],
) -> u8 {
    let most = |except: usize| (0..16).filter(|&i| i != except).max_by_key(|&i| counts[i]).unwrap();
    let first = most(16);
    let second = most(first);
    is! { counts[second] * 3 < counts.iter().sum(), return first as u8 }
    // The detail is the color with fewer pixels in the attribute cell.
    let (mut firsts, mut seconds) = (0, 0);
    for y in (y & !7)..((y & !7) + 8).min(h) {
        for x in (x & !7)..((x & !7) + 8).min(w) {
            let color = usize::from(source(x, y));
            firsts += usize::from(color == first);
            seconds += usize::from(color == second);
        }
    }
    is![seconds < firsts, second as u8, first as u8]
}

#[cfg(test)]
mod _test {
    use super::*;

    #[test]
    fn sizes() {
        use Scale::{Fill, Integer};
        let display = [256, 192];
        for (room, aspect, integer, fill) in [
            // square dots, like half blocks and octants
            ([256, 192], [1, 1], [256, 192], [256, 192]),
            ([700, 500], [1, 1], [512, 384], [666, 499]),
            ([160, 92], [1, 1], [122, 91], [122, 91]),
            ([100, 900], [1, 1], [100, 75], [100, 75]),
            // quadrants, twice as tall as wide
            ([256, 96], [1, 2], [256, 96], [256, 96]),
            ([400, 192], [1, 2], [256, 96], [400, 150]),
            ([160, 46], [1, 2], [122, 45], [122, 45]),
            // no room
            ([1, 1], [1, 1], [1, 1], [1, 1]),
        ] {
            assert_eq!(fit(display, room, aspect, Integer), integer);
            assert_eq!(fit(display, room, aspect, Fill), fill);
        }
        for x in 1..300 {
            for y in 1..200 {
                for aspect in [[1, 1], [1, 2], [3, 4]] {
                    for scale in Scale::ALL {
                        let [w, h] = fit(display, [x, y], aspect, scale);
                        assert!(w >= 1 && h >= 1 && w <= x && h <= y, "{x} {y} {aspect:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn exact_sizes() {
        use Scale::{Fill, Integer};
        let display = [256, 192];
        for (aspect, scale, size) in [
            ([1, 1], Integer, [256, 192]), // half blocks, octants
            ([1, 2], Integer, [512, 192]), // quadrants
            ([3, 4], Integer, [512, 288]), // sextants
            ([1, 1], Fill, [256, 192]),
            ([1, 2], Fill, [512, 192]),
            ([3, 4], Fill, [342, 193]),
        ] {
            assert_eq!(exact(display, aspect, scale), size);
            let fits = |room| {
                let size = fit(display, room, aspect, scale);
                size[0] >= display[0] && size[1] >= display[1]
            };
            assert!(fits(size) && !fits([size[0] - 1, size[1]]) && !fits([size[0], size[1] - 1]));
        }
    }
    #[test]
    fn scale_names() {
        for scale in Scale::ALL {
            assert_eq!(Scale::from_name(scale.name()), Some(scale));
            assert_eq!(scale.next().next(), scale);
        }
    }
    #[test]
    fn enlarge_and_reduce() {
        let mut out = vec![];
        let twice = [0..1, 0..1, 1..2, 1..2];
        resize(|x, y| (x + y * 2) as u8, [2, 2], &twice, &twice, &mut out);
        assert_eq!(out, [0, 0, 1, 1, 0, 0, 1, 1, 2, 2, 3, 3, 2, 2, 3, 3]);
        // vertical lines 1 pixel wide are still there, whatever is the color of the ink
        let less: Vec<_> = (0..10).map(|i| i * 16 / 10..(i + 1) * 16 / 10).collect();
        for colors in [[7, 0], [0, 7]] {
            let line = |x: usize, _: usize| colors[usize::from(x % 8 == 3)];
            resize(line, [16, 16], &less, &less, &mut out);
            for row in out.chunks(10) {
                assert_eq!(row.iter().filter(|&&c| c == colors[1]).count(), 2, "{row:?}");
            }
        }
    }
}
