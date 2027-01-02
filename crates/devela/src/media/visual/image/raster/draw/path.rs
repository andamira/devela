//
//! Defines [`RasterPathFill`] and [`RasterPathIter`].
//
// > How much of each raster cell does a filled path cover?

use crate::{Bezier, Coverage8, IteratorFused, PathCommand, PathSink, Point2, Position2};
use crate::{RasterElement, RasterGrid, is, whilst};

#[doc = crate::_tags!(image)]
/// Fills a path with anti-aliasing, computing the coverage of each raster cell.
#[doc = crate::_doc_meta!{
    location("media/visual/image/raster/draw", struct RasterPathFill),
    test_size_of2(RasterPathFill<'_> = {
        64: 48 align 8, 32: 36 align 4, 16a1: 32 align 1, 16a2: 32 align 2,
    }; niche Option),
}]
/// A path is a set of closed contours made of lines and Bézier curves, given
/// by [`move_to`][Self::move_to], [`line_to`][Self::line_to],
/// [`quad_to`][Self::quad_to], [`cubic_to`][Self::cubic_to] and
/// [`close`][Self::close], or as [`PathCommand`]s through
/// [`command`][Self::command]. Reading [`elements`][Self::elements] gives the
/// covered cells of the [`RasterGrid`], each with its [`Coverage8`].
/// It's also a [`PathSink`].
///
/// - Coordinates are in cells: the cell `[x, y]` spans `x..x+1` by `y..y+1`.
/// - Any part of the path may lie outside the grid.
/// - A contour left open gets closed by a straight line.
/// - A command with a coordinate that isn't finite gets ignored.
///
/// It doesn't allocate: it accumulates into a buffer you provide,
/// of [`cells_len`][Self::cells_len] values.
///
/// # Fill rule
/// Non-zero winding: a contour drawn the opposite way around, inside another,
/// makes a hole; drawn the same way, it doesn't.
///
/// Coverage is the area of each cell inside the path. The exception is a cell
/// where edges of overlapping contours meet, whose partial areas get added.
///
/// # Algorithm
/// Each edge adds to the cells it crosses the signed area to its right, so that
/// a running sum along a row gives the coverage. Curves are first split into
/// lines that stay within the [tolerance][Self::with_tolerance].
///
/// # Examples
/// ```
/// use devela::{Extent2, Point2, RasterGrid, RasterPathFill};
///
/// let grid = RasterGrid::new(Extent2::new([4, 2]));
/// let mut cells = [0.0; 10]; // (width + 1) * height
/// let mut fill = RasterPathFill::new(grid, &mut cells).unwrap();
///
/// fill.move_to(Point2::new([0.5, 0.0]));
/// fill.line_to(Point2::new([3.0, 0.0]));
/// fill.line_to(Point2::new([3.0, 2.0]));
/// fill.line_to(Point2::new([0.5, 2.0]));
///
/// let mut image = [0; 8];
/// for element in fill.elements() {
///     let [x, y] = element.coord().dim;
///     image[(y * 4 + x) as usize] = element.coverage().get();
/// }
/// assert_eq!(image, [128, 255, 255, 0, 128, 255, 255, 0]);
/// ```
#[derive(Debug)]
pub struct RasterPathFill<'a> {
    grid: RasterGrid,
    /// `width + 1` values per row: the last one catches what leaves on the right.
    cells: &'a mut [f32],
    tolerance: f32,
    start: Point2<f32>,
    pen: Point2<f32>,
}

impl<'a> RasterPathFill<'a> {
    /// The largest width or height of a grid.
    pub const MAX_EXTENT: u32 = 1 << 23;

    /// The default distance that a flattened curve may stray, in cells.
    pub const TOLERANCE: f32 = 0.05;

    /// Returns the number of values needed to fill paths on `grid`,
    /// or `None` if the grid is too large.
    #[must_use]
    pub const fn cells_len(grid: RasterGrid) -> Option<usize> {
        let (width, height) = (grid.width(), grid.height());
        is! { width > Self::MAX_EXTENT || height > Self::MAX_EXTENT, return None }
        let len = (width as u64 + 1) * height as u64;
        is![len > usize::MAX as u64, None, Some(len as usize)]
    }

    /// Creates an empty path over `grid`, accumulating into `cells`.
    ///
    /// Returns `None` if the grid is too large,
    /// or `cells` is shorter than [`cells_len`][Self::cells_len].
    ///
    /// The values in `cells` don't matter: they get cleared.
    #[must_use]
    pub const fn new(grid: RasterGrid, cells: &'a mut [f32]) -> Option<Self> {
        match Self::cells_len(grid) {
            Some(len) if cells.len() >= len => {
                let origin = Point2::new([0.0, 0.0]);
                let tolerance = Self::TOLERANCE;
                let mut fill = Self { grid, cells, tolerance, start: origin, pen: origin };
                fill.clear();
                Some(fill)
            }
            _ => None,
        }
    }

    /// Sets the distance that a flattened curve may stray, in cells.
    ///
    /// Smaller is smoother and slower.
    /// A value that isn't a positive number leaves it as it was.
    #[must_use]
    pub const fn with_tolerance(mut self, tolerance: f32) -> Self {
        is! { tolerance > 0.0, self.tolerance = tolerance }
        self
    }

    /// Returns the raster grid that clips the path.
    pub const fn grid(&self) -> RasterGrid {
        self.grid
    }

    /// Returns the distance that a flattened curve may stray, in cells.
    #[must_use]
    pub const fn tolerance(&self) -> f32 {
        self.tolerance
    }

    /// Removes the path, to start a new one from the origin.
    pub const fn clear(&mut self) {
        // Safe: `new` checked that this fits.
        let len = (self.grid.width() as usize + 1) * self.grid.height() as usize;
        whilst! { i in 0..len; { self.cells[i] = 0.0; }}
        self.start = Point2::new([0.0, 0.0]);
        self.pen = self.start;
    }

    /* path commands */

    /// Closes the current contour and starts a new one at `point`.
    pub const fn move_to(&mut self, point: Point2<f32>) {
        is! { !is_finite(point), return }
        self.close();
        self.start = point;
        self.pen = point;
    }

    /// Adds a straight line to `end`.
    pub const fn line_to(&mut self, end: Point2<f32>) {
        is! { !is_finite(end), return }
        self.edge(self.pen, end);
        self.pen = end;
    }

    /// Adds a quadratic Bézier curve to `end`, pulled towards `control`.
    pub const fn quad_to(&mut self, control: Point2<f32>, end: Point2<f32>) {
        is! { !is_finite(control) || !is_finite(end), return }
        self.curve(&Bezier::new([self.pen, control, end]));
    }

    /// Adds a cubic Bézier curve to `end`, with the two control points
    /// `control1` and `control2`.
    pub const fn cubic_to(
        &mut self,
        control1: Point2<f32>,
        control2: Point2<f32>,
        end: Point2<f32>,
    ) {
        is! { !is_finite(control1) || !is_finite(control2) || !is_finite(end), return }
        self.curve(&Bezier::new([self.pen, control1, control2, end]));
    }

    /// Closes the current contour with a straight line back to its start.
    pub const fn close(&mut self) {
        self.edge(self.pen, self.start);
        self.pen = self.start;
    }

    /// Takes one `command`, calling the method that matches it.
    pub const fn command(&mut self, command: PathCommand<f32>) {
        match command {
            PathCommand::MoveTo(point) => self.move_to(point),
            PathCommand::LineTo(end) => self.line_to(end),
            PathCommand::QuadTo(control, end) => self.quad_to(control, end),
            PathCommand::CubicTo(control1, control2, end) => {
                self.cubic_to(control1, control2, end);
            }
            PathCommand::Close => self.close(),
        }
    }

    /* output */

    /// Closes the current contour, and returns the cells that the path covers,
    /// top to bottom and left to right.
    ///
    /// The path stays, so more contours can be added and the cells read again.
    pub const fn elements(&mut self) -> RasterPathIter<'_> {
        self.close();
        RasterPathIter {
            grid: self.grid,
            cells: self.cells,
            x: 0,
            y: 0,
            sum: 0.0,
        }
    }

    /* private */

    const fn curve<const N: usize>(&mut self, curve: &Bezier<f32, 2, N>) {
        let segments = curve.segments(self.tolerance);
        let mut i = 1;
        while i < segments {
            self.line_to(curve.point_at(i as f32 / segments as f32));
            i += 1;
        }
        self.line_to(curve.points[N - 1]);
    }

    /// Accumulates the edge from `a` to `b`, row by row.
    #[allow(clippy::float_cmp, reason = "only a truly level edge encloses nothing")]
    const fn edge(&mut self, a: Point2<f32>, b: Point2<f32>) {
        let ([ax, ay], [bx, by]) = (a.coords, b.coords);
        // horizontal edges enclose no area to their right
        is! { ay == by, return }
        let (sign, x0, y0, x1, y1) = is![ay < by, (1.0, ax, ay, bx, by), (-1.0, bx, by, ax, ay)];
        let height = self.grid.height();
        let (top, bottom) = (y0.max(0.0), y1.min(height as f32));
        is! { top >= bottom, return }
        let slope = (x1 - x0) / (y1 - y0);
        let mut row = top as u32;
        while row < height && (row as f32) < bottom {
            let (upper, lower) = (top.max(row as f32), bottom.min((row + 1) as f32));
            let from = x0 + (upper - y0) * slope;
            let to = x0 + (lower - y0) * slope;
            self.span(row, from, to, (lower - upper) * sign);
            row += 1;
        }
    }

    /// Accumulates the part of an edge within one row, which goes between the
    /// columns `from` and `to` and has a signed height of `rise`.
    #[allow(clippy::float_cmp, reason = "only a truly upright piece has no width")]
    const fn span(&mut self, row: u32, from: f32, to: f32, rise: f32) {
        // only coordinates near the limits of `f32` can overflow into this
        is! { !from.is_finite() || !to.is_finite(), return }
        let width = self.grid.width();
        let right = width as f32;
        let (low, high) = is![from < to, (from, to), (to, from)];
        // what's past the right side covers nothing inside
        is! { low >= right, return }
        let base = row as usize * (width as usize + 1);
        // what's past the left side covers the whole row
        if high <= 0.0 {
            self.cells[base] += rise;
            return;
        }
        if low == high {
            let cell = low as usize;
            let offset = low - cell as f32;
            self.cells[base + cell] += rise * (1.0 - offset);
            self.cells[base + cell + 1] += rise * offset;
            return;
        }
        let length = high - low;
        if low < 0.0 {
            self.cells[base] += rise * (-low / length);
        }
        let (mut x, end) = (low.max(0.0), high.min(right));
        while x < end {
            let cell = x as usize;
            let next = ((cell + 1) as f32).min(end);
            let share = rise * ((next - x) / length);
            // the mean position of this piece inside its cell
            let offset = 0.5 * (x + next) - cell as f32;
            self.cells[base + cell] += share * (1.0 - offset);
            self.cells[base + cell + 1] += share * offset;
            x = next;
        }
    }
}

#[doc = crate::_tags!(image iterator)]
/// An iterator over the cells covered by a [`RasterPathFill`].
#[doc = crate::_doc_meta!{
    location("media/visual/image/raster/draw", struct RasterPathIter),
    test_size_of2(RasterPathIter<'_> = {
        64: 40 align 8, 32: 28 align 4, 16a1: 24 align 1, 16a2: 24 align 2,
    }; niche Option),
}]
/// It yields a [`RasterElement`] for each cell with some coverage,
/// top to bottom and left to right.
#[must_use]
#[derive(Clone, Debug)]
pub struct RasterPathIter<'a> {
    grid: RasterGrid,
    cells: &'a [f32],
    x: u32,
    y: u32,
    /// The running sum of the current row.
    sum: f32,
}

impl RasterPathIter<'_> {
    /// Advances the iterator and returns the next covered raster element.
    #[must_use]
    pub const fn next(&mut self) -> Option<RasterElement> {
        let (width, height) = (self.grid.width(), self.grid.height());
        while width > 0 && self.y < height {
            if self.x == width {
                (self.x, self.y, self.sum) = (0, self.y + 1, 0.0);
                continue;
            }
            let x = self.x;
            self.sum += self.cells[self.y as usize * (width as usize + 1) + x as usize];
            self.x += 1;
            let coverage = (self.sum.abs().min(1.0) * 255.0 + 0.5) as u8;
            if coverage > 0 {
                let coord = Position2::new([x, self.y]);
                return Some(RasterElement::new(coord, Coverage8::new(coverage)));
            }
        }
        None
    }
}

/* traits */

impl PathSink<f32> for RasterPathFill<'_> {
    fn move_to(&mut self, point: Point2<f32>) {
        Self::move_to(self, point);
    }
    fn line_to(&mut self, end: Point2<f32>) {
        Self::line_to(self, end);
    }
    fn quad_to(&mut self, control: Point2<f32>, end: Point2<f32>) {
        Self::quad_to(self, control, end);
    }
    fn cubic_to(&mut self, control1: Point2<f32>, control2: Point2<f32>, end: Point2<f32>) {
        Self::cubic_to(self, control1, control2, end);
    }
    fn close(&mut self) {
        Self::close(self);
    }
    fn command(&mut self, command: PathCommand<f32>) {
        Self::command(self, command);
    }
}

impl Iterator for RasterPathIter<'_> {
    type Item = RasterElement;

    fn next(&mut self) -> Option<Self::Item> {
        Self::next(self)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let (width, height) = (self.grid.width() as u64, self.grid.height() as u64);
        let left = (width * height).saturating_sub(self.y as u64 * width + self.x as u64);
        (0, usize::try_from(left).ok())
    }
}
impl IteratorFused for RasterPathIter<'_> {}

/* helpers */

const fn is_finite(point: Point2<f32>) -> bool {
    point.coords[0].is_finite() && point.coords[1].is_finite()
}
