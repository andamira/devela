//
//! Defines [`RasterTriangleIter`].
//
// > Which raster cells represent a filled lattice triangle?

use crate::{Extent2, IteratorFused, Position2, RasterElement, RasterGrid, RegionS2};
use crate::{is, unwrap, whilst};

#[doc = crate::_tags!(image iterator)]
/// An iterator over the covered cells of an aliased filled raster triangle.
#[doc = crate::_doc_meta!{
    location("media/visual/image/raster/draw", struct RasterTriangleIter),
    #[cfg(not(target_arch = "arm"))]
    test_size_of2(RasterTriangleIter = {
        64: 192 align 16, 32: 192 align 16, 16a1: 136 align 1, 16a2: 140 align 2,
    }; niche Option),
    #[cfg(target_arch = "arm")]
    test_size_of2(RasterTriangleIter = 160 align 8; niche Option),
}]
/// `RasterTriangleIter` rasterizes the interior of a triangle
/// whose vertices are signed raster-lattice positions.
///
/// A cell is covered when its lattice position lies inside the triangle. The triangle:
/// - is traversed top to bottom, each row left to right as one contiguous run;
/// - emits only cells contained by its [`RasterGrid`];
/// - gives every emitted element [`Coverage8::FULL`][crate::Coverage8::FULL];
/// - covers the same cells for either winding, and none when degenerate.
///
/// Rasterization is independent of sample storage, color, paint, compositing,
/// and physical raster layout.
///
/// # Fill-rule invariant
///
/// A cell lying exactly on an edge belongs to the triangle only if that edge
/// is a *top* edge (horizontal, with the interior below it)
/// or a *left* edge (with the interior to its right).
///
/// So triangles sharing an edge cover each cell along it exactly once:
/// a mesh has no gaps and no double cover, and a rectangle split along a diagonal
/// covers exactly the half-open region it spans:
///
/// ```text
/// (0,0)──────(4,0)    triangles (0,0) (4,0) (4,3) and (0,0) (4,3) (0,3)
///   │╲          │     cover x in 0..4, y in 0..3, each cell once;
///   │   ╲       │     the diagonal goes to the first one,
///   │      ╲    │     the right column and the bottom row to neither.
/// (0,3)──────(4,3)
/// ```
///
/// This differs from [`RasterLineIter`][crate::RasterLineIter], which includes both
/// endpoints: an outline drawn over a fill reaches one cell further right and down.
///
/// # Range
///
/// Vertex coordinates must lie within `±2^62`; a triangle reaching beyond emits nothing.
///
/// # Algorithm
///
/// Uses three integer edge functions. Each row's covered run is solved exactly
/// from them with floor and ceiling divisions, so no cell outside the triangle
/// is visited, and no floating-point arithmetic is involved.
#[must_use]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RasterTriangleIter {
    grid: RasterGrid,
    edges: [Edge; 3],

    // Bounding columns, clipped to the grid (inclusive).
    x_min: u32,
    x_max: u32,
    // Next row to solve and last row (inclusive).
    row: u32,
    row_end: u32,
    // Current run: `x..x_end` on row `y`.
    y: u32,
    x: u32,
    x_end: u32,

    finished: bool,
}

impl RasterTriangleIter {
    /// The largest vertex coordinate magnitude accepted.
    const RANGE: i64 = (1 << 62) - 1;

    /* constructors */

    /// Creates an aliased filled raster-triangle iterator.
    ///
    /// `a`, `b` and `c` are signed raster-lattice positions, in either winding,
    /// and may lie outside `grid`. Emitted [`RasterElement`] coordinates are always
    /// contained `u32` raster-cell coordinates.
    pub const fn new(
        grid: RasterGrid,
        a: Position2<i64>,
        b: Position2<i64>,
        c: Position2<i64>,
    ) -> Self {
        let mut iter = Self {
            grid,
            edges: [Edge::ZERO; 3],
            x_min: 0,
            x_max: 0,
            row: 1,
            row_end: 0,
            y: 0,
            x: 0,
            x_end: 0,
            finished: true,
        };
        is! { grid.is_empty() || !in_range(a) || !in_range(b) || !in_range(c), return iter }
        let area = edge_value(a, b, c);
        is! { area == 0, return iter }
        // Canonical winding: the interior is where every edge function is positive.
        let (b, c) = is![area > 0, (b, c), (c, b)];
        iter.edges = [Edge::new(a, b), Edge::new(b, c), Edge::new(c, a)];

        let (min_x, max_x) = min_max3(a.dim[0], b.dim[0], c.dim[0]);
        let (min_y, max_y) = min_max3(a.dim[1], b.dim[1], c.dim[1]);
        let (w, h) = (grid.width() as i64, grid.height() as i64);
        is! { max_x < 0 || max_y < 0 || min_x >= w || min_y >= h, return iter }
        iter.x_min = is![min_x < 0, 0, min_x as u32];
        iter.x_max = is![max_x >= w, (w - 1) as u32, max_x as u32];
        iter.row = is![min_y < 0, 0, min_y as u32];
        iter.row_end = is![max_y >= h, (h - 1) as u32, max_y as u32];
        iter.finished = false;
        iter
    }

    /* queries */

    /// Returns the raster grid that clips this triangle.
    pub const fn grid(&self) -> RasterGrid {
        self.grid
    }
    /// Returns whether the iterator has reached its finished state.
    #[must_use]
    pub const fn is_finished(&self) -> bool {
        self.finished
    }

    /* iteration */

    /// Advances the iterator and returns the next contained raster element.
    #[must_use]
    pub const fn next(&mut self) -> Option<RasterElement> {
        loop {
            if self.x < self.x_end {
                let x = self.x;
                self.x += 1;
                return Some(RasterElement::full(Position2::new([x, self.y])));
            }
            is! { !self.advance_row(), return None }
        }
    }
    /// Returns the rest of the current row's run as a one-cell-tall region,
    /// and advances past it.
    ///
    /// A run starts where the last emitted element left off, so this can be mixed
    /// with [`next`][Self::next]. Filling runs instead of single cells lets canvases
    /// write whole spans at once.
    #[must_use]
    pub const fn next_run(&mut self) -> Option<RegionS2<u32>> {
        if self.x >= self.x_end {
            is! { !self.advance_row(), return None }
        }
        let run =
            RegionS2::new(Position2::new([self.x, self.y]), Extent2::new([self.x_end - self.x, 1]));
        self.x = self.x_end;
        Some(run)
    }

    /* private */

    /// Solves rows until one has a covered run, or marks the iterator finished.
    const fn advance_row(&mut self) -> bool {
        while !self.finished && self.row <= self.row_end {
            let y = self.row;
            // Safe: `row_end` is at most `u32::MAX - 1`.
            self.row += 1;
            if let Some((lo, hi)) = self.solve_row(y) {
                self.y = y;
                self.x = lo;
                // Safe: `hi` is at most `u32::MAX - 1`.
                self.x_end = hi + 1;
                return true;
            }
        }
        self.finished = true;
        false
    }
    /// Returns the inclusive covered columns of row `y`, if any.
    const fn solve_row(&self, y: u32) -> Option<(u32, u32)> {
        let x0 = self.x_min as i128;
        let (mut lo, mut hi) = (x0, self.x_max as i128);
        whilst! { i in 0..3; {
            let e = self.edges[i];
            let a = e.a as i128;
            let bias = e.bias();
            // Covered where `w + a * (x - x0) >= bias`.
            let w = a * x0 + e.b as i128 * y as i128 + e.c;
            let need = bias - w;
            if a > 0 {
                let first = x0 - (-need).div_euclid(a); // x0 + ceil(need / a)
                is! { first > lo, lo = first }
            } else if a < 0 {
                let last = x0 + (-need).div_euclid(-a); // x0 + floor(need / a)
                is! { last < hi, hi = last }
            } else if w < bias {
                return None;
            }
        }}
        is! { lo > hi, None, Some((lo as u32, hi as u32)) }
    }
    const fn candidate_upper_bound(&self) -> Option<usize> {
        let current = (self.x_end - self.x) as u64;
        is! { self.finished || self.row > self.row_end, return Some(current as usize) }
        let rows = (self.row_end - self.row) as u64 + 1;
        let cols = (self.x_max - self.x_min) as u64 + 1;
        let rest = unwrap![some? rows.checked_mul(cols)];
        let count = unwrap![some? rest.checked_add(current)];
        is! { count > usize::MAX as u64, None, Some(count as usize) }
    }
}

/* helpers */

/// One edge function `a * x + b * y + c`, positive on the interior side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Edge {
    a: i64,
    b: i64,
    c: i128,
    top_left: bool,
}
impl Edge {
    const ZERO: Self = Self { a: 0, b: 0, c: 0, top_left: false };

    /// The edge from `p` to `q`, for a triangle in canonical winding.
    const fn new(p: Position2<i64>, q: Position2<i64>) -> Self {
        let [px, py] = p.dim;
        let [qx, qy] = q.dim;
        // Safe: coordinates within ±2^62 keep differences within i64.
        let (a, b) = (py - qy, qx - px);
        let c = -(a as i128 * px as i128 + b as i128 * py as i128);
        // In y-down coordinates, with the interior on the positive side:
        // a top edge runs rightward, a left edge runs upward.
        let top_left = (py == qy && qx > px) || qy < py;
        Self { a, b, c, top_left }
    }
    /// The smallest edge value that still covers a cell.
    const fn bias(self) -> i128 {
        is![self.top_left, 0, 1]
    }
}

/// Returns twice the signed area of `(p, q, s)`: positive when the interior
/// lies on the positive side of the edge from `p` to `q`.
const fn edge_value(p: Position2<i64>, q: Position2<i64>, s: Position2<i64>) -> i128 {
    let (qx, qy) = (q.dim[0] as i128 - p.dim[0] as i128, q.dim[1] as i128 - p.dim[1] as i128);
    let (sx, sy) = (s.dim[0] as i128 - p.dim[0] as i128, s.dim[1] as i128 - p.dim[1] as i128);
    qx * sy - qy * sx
}
const fn in_range(p: Position2<i64>) -> bool {
    let r = RasterTriangleIter::RANGE;
    p.dim[0] >= -r && p.dim[0] <= r && p.dim[1] >= -r && p.dim[1] <= r
}
const fn min_max3(a: i64, b: i64, c: i64) -> (i64, i64) {
    let min = is![a < b, a, b];
    let max = is![a > b, a, b];
    (is![c < min, c, min], is![c > max, c, max])
}

/* traits */

impl Iterator for RasterTriangleIter {
    type Item = RasterElement;

    fn next(&mut self) -> Option<Self::Item> {
        Self::next(self)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, self.candidate_upper_bound())
    }
}
impl IteratorFused for RasterTriangleIter {}
