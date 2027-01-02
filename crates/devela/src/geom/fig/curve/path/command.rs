//
//! Defines [`PathCommand`].
//

use crate::{AffineMap2, Point2};

#[doc = crate::_tags!(geom)]
/// One step in drawing a 2-dimensional path.
#[doc = crate::_doc_meta!{
    location("geom/fig/curve", enum PathCommand),
    test_size_of2(PathCommand<f32> = {
        _: 28 align 4, 16a1: 25 align 1, 16a2: 26 align 2,
    }; niche Option),
}]
/// A path is a set of contours. Each one starts with [`MoveTo`][Self::MoveTo],
/// goes on with lines and Bézier curves, each starting where the previous one
/// ended, and may end with [`Close`][Self::Close].
///
/// A [`PathSink`][crate::PathSink] receives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PathCommand<T> {
    /// Starts a new contour at a point.
    MoveTo(Point2<T>),
    /// A straight line to a point.
    LineTo(Point2<T>),
    /// A quadratic Bézier curve: the control point and the end.
    QuadTo(Point2<T>, Point2<T>),
    /// A cubic Bézier curve: the two control points and the end.
    CubicTo(Point2<T>, Point2<T>, Point2<T>),
    /// A straight line back to where the contour started, which ends it.
    Close,
}

impl PathCommand<f32> {
    /// Returns the command with its points under an affine `map`.
    #[must_use]
    pub const fn mapped(self, map: &AffineMap2<f32>) -> Self {
        match self {
            Self::MoveTo(p) => Self::MoveTo(map.apply(p)),
            Self::LineTo(p) => Self::LineTo(map.apply(p)),
            Self::QuadTo(c, p) => Self::QuadTo(map.apply(c), map.apply(p)),
            Self::CubicTo(c1, c2, p) => Self::CubicTo(map.apply(c1), map.apply(c2), map.apply(p)),
            Self::Close => Self::Close,
        }
    }
}
