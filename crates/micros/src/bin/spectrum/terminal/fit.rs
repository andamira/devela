//
//! Fits a picture in the space available.
//

use devela::is;

/// Returns the size in dots of a picture, as big as possible in the `room` available.
///
/// `aspect` is how many dots are as tall as so many dots wide: `[1, 1]` for square ones.
/// It's enlarged a whole number of times, to keep every pixel equal.
pub(super) fn fit([w, h]: [usize; 2], room: [usize; 2], aspect: [usize; 2]) -> [usize; 2] {
    let [down, across] = aspect;
    // The height that corresponds to a width, always at least 1.
    let height = |width: usize| (width * h * down / (w * across)).max(1);
    let times = (room[0] / w).min(room[1] * across / (h * down));
    is! { times > 0, return [w * times, height(w * times)] }
    let width = room[0].min(room[1] * w * across / (h * down)).max(1);
    [width, height(width).min(room[1])]
}

/// Returns the size in dots of the smallest picture that doesn't lose any pixel.
///
/// It's the smallest one that [`fit`] can return with the same `aspect`.
pub(super) fn exact([w, h]: [usize; 2], [down, across]: [usize; 2]) -> [usize; 2] {
    let height = |times: usize| times * h * down / across;
    let times = (1..).find(|&times| height(times) >= h).unwrap_or(1);
    [w * times, height(times)]
}

/// Changes the size of a picture of up to 16 colors, returned row by row.
///
/// When it's reduced, a thin detail over a plain background is kept, even if it only
/// covers a third of the dot. Otherwise the text would lose parts of its letters.
pub(super) fn resize(
    source: impl Fn(usize, usize) -> u8,
    [w, h]: [usize; 2],
    [width, height]: [usize; 2],
    out: &mut Vec<u8>,
) {
    out.clear();
    let span = |i: usize, from: usize, to: usize| {
        let start = i * from / to;
        start..((i + 1) * from / to).clamp(start + 1, from.max(start + 1))
    };
    for y in 0..height {
        let rows = span(y, h, height);
        // An enlarged row is the same as the one before.
        if y > 0 && height > h && rows == span(y - 1, h, height) {
            out.extend_from_within(out.len() - width..);
            continue;
        }
        for x in 0..width {
            let columns = span(x, w, width);
            if columns.len() * rows.len() == 1 {
                out.push(source(columns.start, rows.start));
                continue;
            }
            let mut counts = [0_usize; 16];
            for y in rows.clone() {
                columns.clone().for_each(|x| counts[usize::from(source(x, y) & 15)] += 1);
            }
            out.push(main_color(&source, [columns.start, rows.start], [w, h], counts));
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
        let display = [256, 192];
        // square dots, like half blocks and octants
        assert_eq!(fit(display, [256, 192], [1, 1]), [256, 192]);
        assert_eq!(fit(display, [700, 500], [1, 1]), [512, 384]);
        assert_eq!(fit(display, [160, 92], [1, 1]), [122, 91]);
        assert_eq!(fit(display, [100, 900], [1, 1]), [100, 75]);
        // quadrants, twice as tall as wide
        assert_eq!(fit(display, [256, 96], [1, 2]), [256, 96]);
        assert_eq!(fit(display, [512, 192], [1, 2]), [512, 192]);
        assert_eq!(fit(display, [160, 46], [1, 2]), [122, 45]);
        // no room
        assert_eq!(fit(display, [1, 1], [1, 1]), [1, 1]);
        for x in 1..300 {
            for y in 1..200 {
                for aspect in [[1, 1], [1, 2], [3, 4]] {
                    let [w, h] = fit(display, [x, y], aspect);
                    assert!(w >= 1 && h >= 1 && w <= x && h <= y, "{x} {y} {aspect:?}");
                }
            }
        }
    }

    #[test]
    fn exact_sizes() {
        let display = [256, 192];
        for (aspect, size) in [
            ([1, 1], [256, 192]), // half blocks, octants
            ([1, 2], [512, 192]), // quadrants
            ([3, 4], [512, 288]), // sextants
        ] {
            assert_eq!(exact(display, aspect), size);
            assert_eq!(fit(display, size, aspect), size);
        }
    }
    #[test]
    fn enlarge_and_reduce() {
        let mut out = vec![];
        resize(|x, y| (x + y * 2) as u8, [2, 2], [4, 4], &mut out);
        assert_eq!(out, [0, 0, 1, 1, 0, 0, 1, 1, 2, 2, 3, 3, 2, 2, 3, 3]);
        // vertical lines 1 pixel wide are still there, whatever is the color of the ink
        for colors in [[7, 0], [0, 7]] {
            let line = |x: usize, _: usize| colors[usize::from(x % 8 == 3)];
            resize(line, [16, 16], [10, 10], &mut out);
            for row in out.chunks(10) {
                assert_eq!(row.iter().filter(|&&c| c == colors[1]).count(), 2, "{row:?}");
            }
        }
    }
}
