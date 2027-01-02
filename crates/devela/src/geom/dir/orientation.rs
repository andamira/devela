//
//! Defines [`Orientation`][1|2|3].
//
// Boundary: Orientation carries direction only.
// It does not carry position, distance, or guaranteed normalization.
//

#[cfg(doc)]
use crate::{Distance, Position};

#[doc = crate::_tags!(geom dir)]
/// A unitless directional vector in `D`-dimensional space.
#[doc = crate::_doc_meta!{
    location("geom/dir", struct Orientation),
    test_size_of2(Orientation<f32, 2> = {
        64: 8 align 4, 32: 8 align 4, 16a1: 8 align 1, 16a2: 8 align 2,
    }; niche !Option),
}]
/// Represents **only the direction of movement**, without an absolute
/// reference point or inherent magnitude. It is **typically normalized**
/// to remove scale dependence.
///
/// - Unlike [`Position`], `Orientation` **does not describe a fixed location**.
/// - Unlike [`Distance`], `Orientation` **does not measure separation**.
///
/// This type does **not enforce normalization**, but it is expected
/// to be normalized in most use cases.
///
/// See also: [`Orientation1`], [`Orientation2`], [`Orientation3`], [`ori!`][crate::ori].
#[must_use]
#[repr(transparent)]
pub struct Orientation<T, const D: usize> {
    /// The directional components in `D`-dimensional space.
    pub dim: [T; D],
}

#[doc = crate::_tags!(geom dir)]
/// A 1-dimensional [`Orientation`].
#[doc = crate::_doc_meta!{
    location("geom/dir", type Orientation1),
    test_size_of2(Orientation1<f32> = {
        64: 4 align 4, 32: 4 align 4, 16a1: 4 align 1, 16a2: 4 align 2,
    }; niche !Option),
}]
pub type Orientation1<T> = Orientation<T, 1>;

#[doc = crate::_tags!(geom dir)]
/// A 2-dimensional [`Orientation`].
#[doc = crate::_doc_meta!{
    location("geom/dir", type Orientation2),
    test_size_of2(Orientation2<f32> = {
        64: 8 align 4, 32: 8 align 4, 16a1: 8 align 1, 16a2: 8 align 2,
    }; niche !Option),
}]
pub type Orientation2<T> = Orientation<T, 2>;

#[doc = crate::_tags!(geom dir)]
/// A 3-dimensional [`Orientation`].
#[doc = crate::_doc_meta!{
    location("geom/dir", type Orientation3),
    test_size_of2(Orientation3<f32> = {
        64: 12 align 4, 32: 12 align 4, 16a1: 12 align 1, 16a2: 12 align 2,
    }; niche !Option),
}]
pub type Orientation3<T> = Orientation<T, 3>;

crate::_geom_dim_impl_common![common_methods: Orientation];
crate::_geom_dim_impl_common![common_traits: Orientation];
