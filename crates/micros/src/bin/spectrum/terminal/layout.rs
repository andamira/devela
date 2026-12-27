//
//! Decides how much of the picture is shown, and how big.
//

use super::fit::{Scale, exact, fit};
use devela::is;
use devela_micros::Spectrum48Picture;
use std::{iter, ops::Range};

/// The size of the screen inside the border, in pixels.
const SCREEN: [usize; 2] = [256, 192];
/// The border that a television usually shows, in pixels.
const FULL: [usize; 2] = [32, 24];
/// All the border that the picture has, in pixels.
const MOST: usize = Spectrum48Picture::BORDER as usize;

/// How much border there is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Border {
    /// What is left after making the screen as big as possible, and at least the thin one.
    Auto,
    /// The same as in a television, although the screen has to be smaller.
    Full,
    /// Two cells at each side and one above and below, which look the same.
    Thin,
    None,
}
impl Border {
    pub(super) const ALL: [Self; 4] = [Self::Auto, Self::Full, Self::Thin, Self::None];

    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Full => "full",
            Self::Thin => "thin",
            Self::None => "none",
        }
    }
    pub(super) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|border| border.name() == name)
    }
    pub(super) const fn next(self) -> Self {
        match self {
            Self::Auto => Self::Full,
            Self::Full => Self::Thin,
            Self::Thin => Self::None,
            Self::None => Self::Auto,
        }
    }

    /// The cells at each side, and above and below, that can't be used for the screen.
    fn reserved(self) -> [usize; 2] {
        is![self == Self::None, [0; 2], [2, 1]]
    }
    /// The size of the border for a screen of the given size, if there's room for it.
    ///
    /// `cell` is the size of a cell, in the same units.
    fn wanted(self, screen: [usize; 2], cell: [usize; 2]) -> [usize; 2] {
        let scaled = |pixels: [usize; 2]| [0, 1].map(|i| pixels[i] * screen[i] / SCREEN[i]);
        match self {
            Self::Auto => scaled([MOST; 2]),
            Self::Full => scaled(FULL),
            Self::Thin => [0, 1].map(|i| cell[i] * self.reserved()[i]),
            Self::None => [0; 2],
        }
    }
}

/// What is shown, dot by dot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Layout {
    /// The pixels of the picture that each column of dots covers, and each row.
    pub(super) columns: Vec<Range<usize>>,
    pub(super) rows: Vec<Range<usize>>,
    /// The cells that it takes.
    pub(super) cells: [usize; 2],
    /// The size of the screen without the border, in dots.
    pub(super) screen: [usize; 2],
}
impl Layout {
    /// Fits the picture in a `room` of cells that have some `dots`, of any `aspect`.
    pub(super) fn dots(
        border: Border,
        room: [usize; 2],
        dots: [usize; 2],
        aspect: [usize; 2],
        scale: Scale,
    ) -> Self {
        let reserved = border.reserved();
        let screen = if border == Border::Full {
            let whole = [0, 1].map(|i| SCREEN[i] + FULL[i] * 2);
            let size = fit(whole, [0, 1].map(|i| room[i] * dots[i]), aspect, scale);
            [0, 1].map(|i| (size[i] * SCREEN[i] / whole[i]).max(1))
        } else {
            let free = [0, 1].map(|i| room[i].saturating_sub(reserved[i] * 2).max(1));
            fit(SCREEN, [0, 1].map(|i| free[i] * dots[i]), aspect, scale)
        };
        let wanted = border.wanted(screen, dots);
        let mut cells = [0, 1].map(|i| screen[i].div_ceil(dots[i]));
        let [columns, rows] = [0, 1].map(|i| {
            // Whole cells, so that the attributes of the screen stay aligned with them.
            let most = room[i].saturating_sub(cells[i]) / 2;
            let side = (wanted[i] + dots[i] / 2) / dots[i];
            let side = side.max(reserved[i]).min(most);
            // The border also completes the last cell of the screen.
            let after = is![side > 0, (cells[i] + side) * dots[i] - screen[i], 0];
            cells[i] += side * 2;
            spans(side * dots[i], screen[i], after, SCREEN[i])
        });
        Self { columns, rows, cells, screen }
    }

    /// Fits the picture in a `room` of cells of some size, for a terminal that scales it.
    ///
    /// There's a dot per pixel.
    pub(super) fn scaled(border: Border, room: [usize; 2], cell: [usize; 2], scale: Scale) -> Self {
        let total = [0, 1].map(|i| room[i] * cell[i]);
        let widest = |[w, h]: [usize; 2], free: [usize; 2]| free[0].min(free[1] * w / h).max(1);
        let width = if border == Border::Full {
            let whole = [0, 1].map(|i| SCREEN[i] + FULL[i] * 2);
            widest(whole, total) * SCREEN[0] / whole[0]
        } else {
            let reserved = [0, 1].map(|i| border.reserved()[i] * 2 * cell[i]);
            widest(SCREEN, [0, 1].map(|i| total[i].saturating_sub(reserved[i]).max(1)))
        };
        if scale == Scale::Integer && width >= SCREEN[0] {
            return Self::scaled_times(border, total, cell, width / SCREEN[0]);
        }
        let screen = [width.max(1), (width * SCREEN[1] / SCREEN[0]).max(1)];
        let wanted = border.wanted(screen, cell);
        let mut cells = [0; 2];
        let [columns, rows] = [0, 1].map(|i| {
            let side = wanted[i].min(total[i].saturating_sub(screen[i]) / 2);
            let size = screen[i] + side * 2;
            // The border takes what is lost to have whole cells, to keep the proportions.
            let round = is![border == Border::None, cell[i] / 2, 0];
            cells[i] = ((size + round) / cell[i]).clamp(1, room[i].max(1));
            let pixels = cells[i] * cell[i] * SCREEN[i] / screen[i];
            let side = pixels.saturating_sub(SCREEN[i]).div_ceil(2);
            let side = is![border == Border::None, 0, side.min(MOST)];
            spans(side, SCREEN[i], side, SCREEN[i])
        });
        Self { columns, rows, cells, screen }
    }

    /// Fits the picture in some `total` space, enlarged a whole number of `times`.
    ///
    /// The terminal can only give it whole cells, so it's completed with transparent pixels.
    fn scaled_times(border: Border, total: [usize; 2], cell: [usize; 2], times: usize) -> Self {
        let screen = SCREEN.map(|pixels| pixels * times);
        let wanted = border.wanted(screen, cell);
        let mut cells = [0; 2];
        let [columns, rows] = [0, 1].map(|i| {
            let wanted = wanted[i].min((total[i] - screen[i]) / 2) / times;
            // Only every so many cells have a whole number of enlarged pixels.
            let every = (1..=times).find(|n| (n * cell[i]).is_multiple_of(times)).unwrap_or(1);
            let most = total[i] / cell[i];
            let best = ((SCREEN[i] + wanted * 2) * times).div_ceil(cell[i]);
            let best = best.next_multiple_of(every).min(most / every * every);
            // If it isn't possible the scale is slightly different.
            cells[i] = is![best * cell[i] >= screen[i], best, most];
            let pixels = (cells[i] * cell[i] + times / 2) / times;
            let free = pixels - SCREEN[i];
            let side = is![border == Border::Auto, MOST, wanted].min(free / 2);
            let before = (free - side * 2) / 2;
            let mut spans = spans(side, SCREEN[i], side, SCREEN[i]);
            spans.splice(..0, iter::repeat_n(0..0, before));
            spans.resize(pixels, 0..0);
            spans
        });
        Self { columns, rows, cells, screen }
    }

    /// Returns the fewest cells that show every pixel, if they have some `dots` of any `aspect`.
    pub(super) fn exact_cells(
        border: Border,
        dots: [usize; 2],
        aspect: [usize; 2],
        scale: Scale,
    ) -> [usize; 2] {
        let screen = exact(SCREEN, aspect, scale);
        let wanted = is![border == Border::Full, border.wanted(screen, dots), [0; 2]];
        [0, 1].map(|i| {
            let side = wanted[i].div_ceil(dots[i]).max(border.reserved()[i]);
            screen[i].div_ceil(dots[i]) + side * 2
        })
    }

    /// How many hundredths of a dot there are for each pixel. Under 100 some are lost.
    ///
    /// It's the one of the dimension that has fewer.
    pub(super) fn percent(&self) -> usize {
        [0, 1].map(|i| self.screen[i] * 100 / SCREEN[i]).into_iter().min().unwrap()
    }
}

/// Returns the pixels of the picture for each dot: some of border, a `size`, and more border.
///
/// The `size` covers the screen, that has `pixels`, and the border has the same scale.
fn spans(before: usize, size: usize, after: usize, pixels: usize) -> Vec<Range<usize>> {
    let last = pixels + MOST * 2 - 1;
    let pixel = |dot: usize| {
        let at = (dot as isize - before as isize) * pixels as isize;
        (at.div_euclid(size as isize) + MOST as isize).max(0) as usize
    };
    (0..before + size + after)
        .map(|dot| {
            let start = pixel(dot).min(last);
            start..pixel(dot + 1).clamp(start + 1, last + 1)
        })
        .collect()
}

#[cfg(test)]
mod _test {
    use super::*;

    const OCTANT: ([usize; 2], [usize; 2]) = ([2, 4], [4, 4]);
    const HALF: ([usize; 2], [usize; 2]) = ([1, 2], [2, 2]);

    fn cells(border: Border, room: [usize; 2], scale: Scale) -> ([usize; 2], usize) {
        let layout = Layout::dots(border, room, OCTANT.0, OCTANT.1, scale);
        (layout.cells, layout.percent())
    }

    #[test]
    fn borders() {
        for (border, room, expected, percent) in [
            // The border only takes room from the screen when it's asked for.
            (Border::Auto, [160, 60], [160, 60], 100),
            (Border::Auto, [140, 50], [140, 50], 100),
            (Border::Auto, [132, 50], [132, 50], 100),
            (Border::Auto, [250, 80], [176, 72], 100),
            (Border::Full, [160, 60], [160, 60], 100),
            (Border::Full, [250, 80], [160, 60], 100),
            (Border::Thin, [250, 80], [132, 50], 100),
            (Border::None, [250, 80], [128, 48], 100),
            (Border::None, [256, 96], [256, 96], 200),
        ] {
            assert_eq!(cells(border, room, Scale::Integer), (expected, percent), "{border:?}");
        }
        assert!(cells(Border::Full, [140, 50], Scale::Integer).1 < 85);
        assert!(cells(Border::Auto, [131, 50], Scale::Integer).1 < 100);
        // the screen fills the room
        assert_eq!(cells(Border::Thin, [250, 80], Scale::Fill), ([212, 80], 162));
        assert_eq!(cells(Border::None, [250, 80], Scale::Fill), ([213, 80], 166));
    }
    #[test]
    fn exact_cells() {
        for (border, octant, half) in [
            (Border::Auto, [132, 50], [260, 98]),
            (Border::Full, [160, 60], [320, 120]),
            (Border::Thin, [132, 50], [260, 98]),
            (Border::None, [128, 48], [256, 96]),
        ] {
            for ((dots, aspect), expected) in [(OCTANT, octant), (HALF, half)] {
                for scale in Scale::ALL {
                    assert_eq!(Layout::exact_cells(border, dots, aspect, scale), expected);
                    let at = |room| Layout::dots(border, room, dots, aspect, scale).percent();
                    assert_eq!(at(expected), 100, "{border:?}");
                    assert!(at([expected[0] - 1, expected[1]]) < 100, "{border:?}");
                    assert!(at([expected[0], expected[1] - 1]) < 100, "{border:?}");
                }
            }
        }
    }
    /// Checks a layout scaled by the terminal, with some error `most` in the size of a pixel.
    fn check_scaled(border: Border, room: [usize; 2], cell: [usize; 2], scale: Scale, most: f64) {
        let context = format!("{border:?} {scale:?} {room:?} {cell:?}");
        let layout = Layout::scaled(border, room, cell, scale);
        let percent = layout.percent();
        let shown = [&layout.columns, &layout.rows];
        for i in 0..2 {
            assert!((1..=room[i]).contains(&layout.cells[i]), "{context}");
            is! { percent < 100, continue }
            let size = (layout.cells[i] * cell[i]) as f64 / shown[i].len() as f64;
            let error = (size * 100.0 / percent as f64 - 1.0).abs();
            assert!(error < most, "{context} {size} {percent}");
            // no pixel of the screen is lost
            let first = shown[i].iter().position(|span| span.start == MOST).unwrap();
            let last = &shown[i][first + SCREEN[i] - 1];
            assert_eq!(last.start, MOST + SCREEN[i] - 1, "{context}");
        }
    }
    #[test]
    fn scaled_by_the_terminal() {
        for border in Border::ALL {
            for cell in [[8, 16], [9, 19], [10, 20], [13, 27]] {
                for (x, y) in (1..200).step_by(7).flat_map(|x| (1..70).map(move |y| (x, y))) {
                    check_scaled(border, [x, y], cell, Scale::Integer, 0.007);
                    check_scaled(border, [x, y], cell, Scale::Fill, 0.05);
                }
            }
        }
    }
    #[test]
    fn enlarged_a_whole_number_of_times() {
        // 9 columns of pixels are 3 enlarged ones, but 19 rows aren't a whole number
        let layout = Layout::scaled(Border::None, [100, 40], [9, 19], Scale::Integer);
        assert_eq!((layout.cells, layout.percent()), ([86, 33], 300));
        assert_eq!([layout.columns.len(), layout.rows.len()], [258, 209]);
        // what completes the cells is transparent
        let clear = |spans: &[Range<usize>]| spans.iter().filter(|span| span.is_empty()).count();
        assert_eq!([clear(&layout.columns), clear(&layout.rows)], [2, 17]);
        assert_eq!((&layout.columns[0], &layout.columns[1]), (&(0..0), &(48..49)));
    }
    #[test]
    fn spans_of_the_border() {
        // at its size, each dot is a pixel and the screen starts after the border
        let dots = spans(2, 256, 2, 256);
        assert_eq!(
            (dots.len(), &dots[0], &dots[2], &dots[259]),
            (260, &(46..47), &(48..49), &(305..306))
        );
        // the border is reduced like the screen, and never goes out of the picture
        let dots = spans(100, 128, 100, 256);
        assert_eq!(
            (&dots[0], &dots[99], &dots[100], &dots[327]),
            (&(0..1), &(46..48), &(48..50), &(351..352))
        );
        // enlarged
        assert_eq!(spans(1, 512, 0, 256)[..4], [47..48, 48..49, 48..49, 49..50]);
    }
    #[test]
    fn names() {
        let mut border = Border::Auto;
        for expected in Border::ALL {
            assert_eq!(border, expected);
            assert_eq!(Border::from_name(border.name()), Some(border));
            border = border.next();
        }
        assert_eq!(border, Border::Auto);
    }
}
