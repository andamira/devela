//
//! Defines [`AffineMap`] and [`AffineMap2`].
//

use crate::Point2;

#[doc = crate::_tags!(geom)]
/// An affine map: a linear map followed by a translation.
#[doc = crate::_doc_meta!{
    location("geom/affine", struct AffineMap),
    test_size_of2(AffineMap<[[f32; 2]; 2], [f32; 2]> = {
        _: 24 align 4, 16a1: 24 align 1, 16a2: 24 align 2,
    }; niche !Option),
}]
/// ```text
/// p' = linear · p + translation
/// ```
///
/// It moves points so that lines stay lines and parallels stay parallel:
/// translating, scaling, rotating, reflecting and shearing. It also maps a
/// Bézier curve by mapping its control points.
///
/// The representation of its two parts is left to the type parameters.
/// See [`AffineMap2`] for the two-dimensional map over arrays.
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AffineMap<L, V> {
    linear: L,
    translation: V,
}

impl<L, V> AffineMap<L, V> {
    /// Creates an affine map from its linear part and its translation.
    pub const fn new(linear: L, translation: V) -> Self {
        Self { linear, translation }
    }
    /// Returns the linear part.
    #[must_use]
    pub const fn linear(&self) -> &L {
        &self.linear
    }
    /// Returns the translation.
    #[must_use]
    pub const fn translation(&self) -> &V {
        &self.translation
    }
}

#[doc = crate::_tags!(geom)]
/// A 2-dimensional [`AffineMap`], its linear part in row-major order.
#[doc = crate::_doc_meta!{
    location("geom/affine", type AffineMap2),
    test_size_of2(AffineMap2<f32> = {
        _: 24 align 4, 16a1: 24 align 1, 16a2: 24 align 2,
    }; niche !Option),
}]
/// With `linear = [[a, b], [c, d]]` and `translation = [x, y]`:
/// ```text
/// x' = a·px + b·py + x
/// y' = c·px + d·py + y
/// ```
pub type AffineMap2<T> = AffineMap<[[T; 2]; 2], [T; 2]>;

impl AffineMap2<f32> {
    /// The map that leaves every point where it is.
    pub const IDENTITY: Self = Self::scaling(1.0, 1.0);

    /// A map that translates by `(x, y)`.
    pub const fn translating(x: f32, y: f32) -> Self {
        Self::new([[1.0, 0.0], [0.0, 1.0]], [x, y])
    }
    /// A map that scales by `x` and `y` about the origin.
    ///
    /// A negative factor reflects.
    pub const fn scaling(x: f32, y: f32) -> Self {
        Self::new([[x, 0.0], [0.0, y]], [0.0, 0.0])
    }

    /// Returns where the map takes `point`.
    pub const fn apply(&self, point: Point2<f32>) -> Point2<f32> {
        let [[a, b], [c, d]] = self.linear;
        let ([x, y], [tx, ty]) = (point.coords, self.translation);
        Point2::new([a * x + b * y + tx, c * x + d * y + ty])
    }
    /// Returns the map that applies `self` first and then `next`.
    pub const fn then(&self, next: &Self) -> Self {
        let [[a, b], [c, d]] = self.linear;
        let [[e, f], [g, h]] = next.linear;
        let offset = next.apply(Point2::new(self.translation));
        Self::new([[e * a + f * c, e * b + f * d], [g * a + h * c, g * b + h * d]], offset.coords)
    }
}
