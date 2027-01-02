//
//! Defines [`Bezier`], [`BezierQuad`] and [`BezierCubic`].
//

use crate::{AffineMap2, Point, is, whilst};

#[doc = crate::_tags!(geom)]
/// A Bézier curve, given by its `N` control points in `D` dimensions.
#[doc = crate::_doc_meta!{
    location("geom/fig/curve", struct Bezier),
    test_size_of2(Bezier<f32, 2, 3> = {
        _: 24 align 4, 16a1: 24 align 1, 16a2: 24 align 2,
    }; niche !Option),
}]
/// Its degree is `N - 1`: two points give a segment, three a
/// [quadratic][BezierQuad], four a [cubic][BezierCubic].
///
/// The curve starts at the first point and ends at the last one, for the
/// parameter `t` going from `0` to `1`. The points between pull it towards
/// them, and it stays within the convex hull of them all.
///
/// The methods over `f32` work for any degree.
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Bezier<T, const D: usize, const N: usize> {
    /// The control points, from the start of the curve to its end.
    pub points: [Point<T, D>; N],
}

#[doc = crate::_tags!(geom)]
/// A quadratic [`Bezier`] curve.
#[doc = crate::_doc_meta!{
    location("geom/fig/curve", type BezierQuad),
    test_size_of2(BezierQuad<f32, 2> = {
        _: 24 align 4, 16a1: 24 align 1, 16a2: 24 align 2,
    }; niche !Option),
}]
pub type BezierQuad<T, const D: usize> = Bezier<T, D, 3>;

#[doc = crate::_tags!(geom)]
/// A cubic [`Bezier`] curve.
#[doc = crate::_doc_meta!{
    location("geom/fig/curve", type BezierCubic),
    test_size_of2(BezierCubic<f32, 2> = {
        _: 32 align 4, 16a1: 32 align 1, 16a2: 32 align 2,
    }; niche !Option),
}]
pub type BezierCubic<T, const D: usize> = Bezier<T, D, 4>;

impl<T, const D: usize, const N: usize> Bezier<T, D, N> {
    /// Creates a curve from its control points.
    ///
    /// A curve needs at least one point: `N = 0` doesn't compile.
    pub const fn new(points: [Point<T, D>; N]) -> Self {
        const { assert!(N > 0, "a Bézier curve needs at least one point") };
        Self { points }
    }
}

impl<const D: usize, const N: usize> Bezier<f32, D, N> {
    /// Returns the point at parameter `t`.
    ///
    /// It uses De Casteljau's algorithm: repeated interpolation between
    /// neighbouring points. Values of `t` outside `0..=1` extrapolate.
    pub const fn point_at(&self, t: f32) -> Point<f32, D> {
        let mut p = self.points;
        whilst! { level in 1..N; {
            whilst! { i in 0..N - level; { p[i] = lerp(p[i], p[i + 1], t); }}
        }}
        p[0]
    }

    /// Splits the curve at parameter `t` into the parts before and after it.
    ///
    /// Both are curves of the same degree, and together they trace this one.
    pub const fn split_at(&self, t: f32) -> (Self, Self) {
        let mut p = self.points;
        let (mut before, mut after) = (self.points, self.points);
        whilst! { level in 1..N; {
            whilst! { i in 0..N - level; { p[i] = lerp(p[i], p[i + 1], t); }}
            before[level] = p[0];
            after[N - 1 - level] = p[N - 1 - level];
        }}
        (Self { points: before }, Self { points: after })
    }

    /// Returns how many chords, at equal steps of `t`, approximate the curve
    /// so that none of them strays farther than `tolerance` from it.
    ///
    /// The count is at least `1` and at most `65_536`, which also is what a
    /// zero `tolerance` gives for any curve that isn't straight.
    ///
    /// # Algorithm
    /// Wang's formula: the bound depends on the degree and on the largest
    /// second difference of the control points.
    #[must_use]
    pub const fn segments(&self, tolerance: f32) -> u32 {
        is! { N < 3, return 1 }
        // the largest squared second difference
        let mut max = 0.0;
        whilst! { i in 0..N - 2; {
            let (a, b, c) = (self.points[i], self.points[i + 1], self.points[i + 2]);
            let mut squared = 0.0;
            whilst! { d in 0..D; {
                let diff = a.coords[d] - 2.0 * b.coords[d] + c.coords[d];
                squared += diff * diff;
            }}
            is! { squared > max, max = squared }
        }}
        let degree = (N - 1) as f32;
        let k = degree * (degree - 1.0) / (8.0 * tolerance.max(0.0));
        // `segments⁴ >= k² · max`, solved with two integer square roots
        let n = isqrt_ceil(isqrt_ceil(ceil(k * k * max)));
        is![n == 0, 1, n as u32]
    }
}

impl<const N: usize> Bezier<f32, 2, N> {
    /// Returns the curve under an affine `map`.
    pub const fn mapped(&self, map: &AffineMap2<f32>) -> Self {
        let mut points = self.points;
        whilst! { i in 0..N; { points[i] = map.apply(points[i]); }}
        Self { points }
    }
}

/* helpers */

/// Interpolates between two points, exact at both ends.
const fn lerp<const D: usize>(a: Point<f32, D>, b: Point<f32, D>, t: f32) -> Point<f32, D> {
    let mut out = a;
    whilst! { d in 0..D; { out.coords[d] = (1.0 - t) * a.coords[d] + t * b.coords[d]; }}
    out
}
/// The smallest integer not below a non-negative `x`, saturating; `0` for NaN.
const fn ceil(x: f32) -> u64 {
    let floor = x as u64;
    is![(floor as f32) < x, floor.saturating_add(1), floor]
}
/// The smallest integer whose square is not below `x`.
const fn isqrt_ceil(x: u64) -> u64 {
    let root = x.isqrt();
    is![root * root < x, root + 1, root]
}
