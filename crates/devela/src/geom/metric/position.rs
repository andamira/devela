//
//! Defines [`Position`][1|2|3].
//!
//! > A geometrical position.
//

#[cfg(doc)]
use crate::{Distance, Orientation};

#[doc = crate::_tags!(geom)]
/// A location in `D`-dimensional space.
#[doc = crate::_doc_meta!{
    location("geom/metric", struct Position),
    test_size_of2(Position<f32, 2> = {
        64: 8 align 4, 32: 8 align 4, 16a1: 8 align 1, 16a2: 8 align 2,
    }; niche !Option),
}]
/// Represents an absolute position in a coordinate system.
///
/// - Unlike [`Distance`], `Position` is **not relative**, it describes
///   a fixed location rather than a displacement.
/// - Unlike [`Orientation`], `Position` is a **location**, not a direction.
///
/// See also: [`Position1`], [`Position2`], [`Position3`], [`pos!`][crate::pos].
#[must_use]
#[repr(transparent)]
pub struct Position<T, const D: usize> {
    /// The coordinate values in `D`-dimensional space.
    pub dim: [T; D],
}

#[doc = crate::_tags!(geom)]
/// A 1-dimensional [`Position`].
#[doc = crate::_doc_meta!{
    location("geom/metric", type Position1),
    test_size_of2(Position1<f32> = {
        64: 4 align 4, 32: 4 align 4, 16a1: 4 align 1, 16a2: 4 align 2,
    }; niche !Option),
}]
pub type Position1<T> = Position<T, 1>;

#[doc = crate::_tags!(geom)]
/// A 2-dimensional [`Position`].
#[doc = crate::_doc_meta!{
    location("geom/metric", type Position2),
    test_size_of2(Position2<f32> = {
        64: 8 align 4, 32: 8 align 4, 16a1: 8 align 1, 16a2: 8 align 2,
    }; niche !Option),
}]
pub type Position2<T> = Position<T, 2>;

#[doc = crate::_tags!(geom)]
/// A 3-dimensional [`Position`].
#[doc = crate::_doc_meta!{
    location("geom/metric", type Position3),
    test_size_of2(Position3<f32> = {
        64: 12 align 4, 32: 12 align 4, 16a1: 12 align 1, 16a2: 12 align 2,
    }; niche !Option),
}]
pub type Position3<T> = Position<T, 3>;

crate::_geom_dim_impl_common![common_methods: Position];
crate::_geom_dim_impl_common![common_traits: Position];
