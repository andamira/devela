//
//! Decides how much of the picture is shown, and how big.
//

use super::fit::{exact, fit};
use devela::is;
use devela_micros::Spectrum48Picture;
use std::ops::Range;

/// The size of the screen inside the border, in pixels.
const SCREEN: [usize; 2] = [256, 192];
/// The border that a television usually shows, in pixels.
const FULL: [usize; 2] = [32, 24];
/// All the border that the picture has, in pixels.
const MOST: usize = Spectrum48Picture::BORDER as usize;

/// How much border there is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Border {
    /// What is left after making the screen as big as possible, and at least a cell.
    Auto,
    /// The same as in a television, although the screen has to be smaller.
    Full,
    /// A cell at each side.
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

    /// The cells at each side that can't be used for the screen.
    fn reserved(self) -> usize {
        is![self == Self::None, 0, 1]
    }
    /// The size of the border for a screen of the given size, if there's room for it.
    ///
    /// `cell` is the size of a cell, in the same units.
    fn wanted(self, screen: [usize; 2], cell: [usize; 2]) -> [usize; 2] {
        let scaled = |pixels: [usize; 2]| [0, 1].map(|i| pixels[i] * screen[i] / SCREEN[i]);
        match self {
            Self::Auto => scaled([MOST; 2]),
            Self::Full => scaled(FULL),
            Self::Thin => cell,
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
    ) -> Self {
        let screen = if border == Border::Full {
            let whole = [0, 1].map(|i| SCREEN[i] + FULL[i] * 2);
            let size = fit(whole, [0, 1].map(|i| room[i] * dots[i]), aspect);
            [0, 1].map(|i| (size[i] * SCREEN[i] / whole[i]).max(1))
        } else {
            let free = room.map(|cells| cells.saturating_sub(border.reserved() * 2).max(1));
            fit(SCREEN, [0, 1].map(|i| free[i] * dots[i]), aspect)
        };
        let wanted = border.wanted(screen, dots);
        let mut cells = [0, 1].map(|i| screen[i].div_ceil(dots[i]));
        let [columns, rows] = [0, 1].map(|i| {
            // Whole cells, so that the attributes of the screen stay aligned with them.
            let most = room[i].saturating_sub(cells[i]) / 2;
            let side = (wanted[i] + dots[i] / 2) / dots[i];
            let side = side.max(border.reserved()).min(most);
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
    pub(super) fn scaled(border: Border, room: [usize; 2], cell: [usize; 2]) -> Self {
        let total = [0, 1].map(|i| room[i] * cell[i]);
        let widest = |[w, h]: [usize; 2], free: [usize; 2]| free[0].min(free[1] * w / h).max(1);
        let width = if border == Border::Full {
            let whole = [0, 1].map(|i| SCREEN[i] + FULL[i] * 2);
            widest(whole, total) * SCREEN[0] / whole[0]
        } else {
            let reserved = [0, 1].map(|i| border.reserved() * 2 * cell[i]);
            widest(SCREEN, [0, 1].map(|i| total[i].saturating_sub(reserved[i]).max(1)))
        };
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

    /// Returns the fewest cells that show every pixel, if they have some `dots` of any `aspect`.
    pub(super) fn exact_cells(border: Border, dots: [usize; 2], aspect: [usize; 2]) -> [usize; 2] {
        let screen = exact(SCREEN, aspect);
        let wanted = is![border == Border::Full, border.wanted(screen, dots), [0; 2]];
        [0, 1].map(|i| {
            let side = wanted[i].div_ceil(dots[i]).max(border.reserved());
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

    fn cells(border: Border, room: [usize; 2]) -> ([usize; 2], usize) {
        let layout = Layout::dots(border, room, OCTANT.0, OCTANT.1);
        assert_eq!(layout.columns.len(), layout.columns.len().min(layout.cells[0] * 2));
        (layout.cells, layout.percent())
    }

    #[test]
    fn borders() {
        // The whole border only takes room from the screen when it's asked for.
        assert_eq!(cells(Border::Auto, [160, 60]), ([160, 60], 100));
        assert_eq!(cells(Border::Auto, [140, 50]), ([140, 50], 100));
        assert_eq!(cells(Border::Auto, [130, 50]), ([130, 50], 100));
        assert_eq!(cells(Border::Auto, [250, 80]), ([176, 72], 100));
        assert_eq!(cells(Border::Full, [160, 60]), ([160, 60], 100));
        assert_eq!(cells(Border::Full, [250, 80]), ([160, 60], 100));
        assert!(cells(Border::Full, [140, 50]).1 < 85);
        assert_eq!(cells(Border::Thin, [250, 80]), ([130, 50], 100));
        assert_eq!(cells(Border::None, [250, 80]), ([128, 48], 100));
        assert_eq!(cells(Border::None, [256, 96]), ([256, 96], 200));
        assert!(cells(Border::Auto, [129, 50]).1 < 100);
    }
    #[test]
    fn exact_cells() {
        for (border, octant, half) in [
            (Border::Auto, [130, 50], [258, 98]),
            (Border::Full, [160, 60], [320, 120]),
            (Border::Thin, [130, 50], [258, 98]),
            (Border::None, [128, 48], [256, 96]),
        ] {
            for ((dots, aspect), expected) in [(OCTANT, octant), (HALF, half)] {
                assert_eq!(Layout::exact_cells(border, dots, aspect), expected);
                let at = |room| Layout::dots(border, room, dots, aspect).percent();
                assert_eq!(at(expected), 100, "{border:?}");
                assert!(at([expected[0] - 1, expected[1]]) < 100, "{border:?}");
                assert!(at([expected[0], expected[1] - 1]) < 100, "{border:?}");
            }
        }
    }
    #[test]
    fn scaled_by_the_terminal() {
        for border in Border::ALL {
            for cell in [[8, 16], [9, 19], [13, 27]] {
                for (x, y) in (1..200).step_by(7).flat_map(|x| (1..70).map(move |y| (x, y))) {
                    let layout = Layout::scaled(border, [x, y], cell);
                    let [w, h] = layout.cells;
                    assert!(w >= 1 && h >= 1 && w <= x && h <= y, "{border:?} {x} {y}");
                    is! { layout.percent() < 100 || border == Border::None, continue }
                    // the proportions are the ones of the picture
                    let ratio =
                        |i: usize, dots: usize| (layout.cells[i] * cell[i]) as f64 / dots as f64;
                    let ratio = ratio(0, layout.columns.len()) / ratio(1, layout.rows.len());
                    assert!((ratio - 1.0).abs() < 0.02, "{border:?} {x} {y} {ratio}");
                }
            }
        }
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
