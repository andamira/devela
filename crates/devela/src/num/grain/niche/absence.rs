//
//! Absence of niche constraints and commitments.
//!
//! This module defines building blocks for working *around* niche-optimized
//! numeric representations, either by explicitly opting out of layout
//! optimization or by abstracting over whether such optimization is used.
//!
//! - [`MaybeNiche`] represents the **absence of representation commitment**:
//!   it abstracts over primitive integers, niche-optimized types, and their
//!   non-optimized counterparts, allowing generic code to remain independent
//!   of the chosen representation.
//!
//! - [`NonNiche`] represents the **absence of niche constraints**: it mirrors
//!   the API of niche-constrained numeric types while storing values unchanged.
//!
//! These types are complementary: one selects a concrete, non-optimized
//! representation, while the other erases the distinction between optimized
//! and non-optimized forms.
//
// TOC
// - struct MaybeNiche
// - struct NonNiche
// - mod _test

use crate::BittenU8;
#[cfg(feature = "niche")]
use crate::NonZero;
#[cfg(feature = "bitten")]
use crate::{BittenU16, BittenU32};
use crate::{Cast, ConstInit, InvalidValue, NicheValueError, Overflow, unwrap};
#[cfg(feature = "niche")]
use crate::{NonValueI8, NonValueI16, NonValueI32, NonValueI64, NonValueI128, NonValueIsize};
use crate::{NonValueU8, NonValueU16, NonValueU32, NonValueU64};
#[cfg(feature = "niche")]
use crate::{NonValueU128, NonValueUsize};

#[doc = crate::_tags!(maybe niche)]
/// A zero-cost wrapper that abstracts over niche and non-niche types.
#[doc = crate::_doc_meta!{
    location("num/grain/niche", struct MaybeNiche),
}]
/// `MaybeNiche<T>` is a transparent wrapper that preserves the representation
/// semantics of `T` without imposing a niche choice, and introduces no
/// invariants of its own.
///
/// It enables niche-agnostic generic code over integer-like representations.
///
/// See also [`NonNiche`], which provides an explicit non-optimized representation
/// with the same public API as niche-constrained types.
///
/// # Implementations
///
/// Implemented by default for:
/// - [Primitive integers](#impl-MaybeNiche<u8>): `u8`, `u16`, `u32`, `u64`, `usize`,
///   `i8`, `i16`, `i32`, `i64`.
/// - [`NonValue*<V>`](#impl-MaybeNiche<NonValueU8<V>>) for `u8`, `u16`, `u32`, `u64`.
/// - [`BittenU8`] for its supported bite counts.
///
/// With the `niche` feature:
/// - The rest of the primitive integers: `u128`, `i128`, `isize`.
/// - The rest of the `NonValue*<V>` types.
/// - [`NonNiche<T>`](#impl-MaybeNiche<NonNiche<u8>>) for all supported primitives.
/// - [`NonZero<T>`](#impl-MaybeNiche<NonZero<u8>>) for all supported primitives.
///
/// With the `bitten` feature:
/// - `BittenU16` and `BittenU32` for their supported bite counts.
///
/// # Methods and constants
///
/// The API is identical across all implementations
/// (links below point to the `u8` specialization).
///
/// - Niche properties: [`IS_NICHE`](#associatedconstant.IS_NICHE),
///   [`is_niche`](#method.is_niche).
/// - Contiguity: [`IS_CONTIGUOUS`](#associatedconstant.IS_CONTIGUOUS),
///   [`is_contiguous`](#method.is_contiguous).
/// - Signedness: [`HAS_NEGATIVE`](#associatedconstant.HAS_NEGATIVE),
///   [`has_negative`](#method.has_negative).
/// - Bounds: [`MIN`](#associatedconstant.MIN), [`MAX`](#associatedconstant.MAX).
/// - Zero: [`ZERO`](#associatedconstant.ZERO), [`has_zero`](#method.has_zero).
/// - Construction:
///   - From `T`:
///     [`new`](#method.new) / `MaybeNiche(T)`.
///   - From primitive:
///     [`try_from_prim`](#method.try_from_prim),
///     [`from_prim_lossy`](#method.from_prim_lossy).
///   - From `usize`:
///     [`try_from_usize`](#method.try_from_usize),
///     [`from_usize_saturating`](#method.from_usize_saturating),
///     [`from_usize_wrapping`](#method.from_usize_wrapping).
/// - Extraction:
///   - To `T`:
///     [`get`](#method.get)/[`repr`](#method.repr).
///   - To primitive:
///     [`get_prim`](#method.get_prim)/[`prim`](#method.prim).
///   - To `usize`:
///     [`try_to_usize`](#method.try_to_usize),
///     [`to_usize_saturating`](#method.to_usize_saturating),
///     [`to_usize_wrapping`](#method.to_usize_wrapping).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MaybeNiche<T: Copy>(pub T);

impl<T: Copy> MaybeNiche<T> {
    /// Creates a new wrapper containing `value`.
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    /// Returns the stored representation.
    #[must_use]
    pub const fn get(self) -> T {
        self.0
    }

    /// Returns the stored representation.
    #[must_use]
    pub const fn repr(self) -> T {
        self.get()
    }
}

impl<T: Copy + ConstInit> ConstInit for MaybeNiche<T> {
    const INIT: Self = Self::new(T::INIT);
}

/// impl helper for [`MaybeNiche`].
macro_rules! impl_maybe {
    () => {
        // Existing primitive and standard niche families.
        impl_maybe!(u8, u16, u32, u64);
        #[cfg(not(feature = "niche"))]
        impl_maybe![prim: usize, i8, i16, i32, i64]; // signed for `bound_int!`
        #[cfg(feature = "niche")]
        impl_maybe!(u128, usize, i8, i16, i32, i64, i128, isize);

        // In sync with ./mem/bitten/_.rs.
        impl_maybe![bitten BittenU8, u8;
            0, 1, 2, 3, 4, 5, 6, 7, 8
        ];
        #[cfg(feature = "bitten")]
        impl_maybe![bitten BittenU16, u16;
            0, 1, 2, 3, 4, 5, 6, 7, 8,
            9, 10, 11, 12, 13, 14, 15, 16
        ];
        #[cfg(feature = "bitten")]
        impl_maybe![bitten BittenU32, u32;
            0, 1, 2, 3, 4, 5, 6, 7, 8,
            9, 10, 11, 12, 13, 14, 15, 16,
            17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28, 29, 30, 31, 32
        ];
    };
    // Foundational implementations.
    ($($T:ty),+) => {
        // % $is_niche, $prim, $T
        //   $(,<const V: $V>) $(,*$get)? $(,^$new)? $(,@$non0)?
        // ------------------------------------------------------

        impl_maybe![prim: $($T),+];

        $crate::paste!{ $(
            impl_maybe![% true, $T, [<NonValue $T:camel>] <V>, <const V: $T>, *get, ^new];
        )+ }

        // Additional NonZero and NonNiche adapters.
        #[cfg(feature = "niche")]
        impl_maybe![niche: $($T),+];
    };
    (prim: $($T:ty),+) => { $( impl_maybe![% false, $T, $T]; )+ };
    (bitten $T:ident, $P:ty; $($B:literal),+ $(,)?) => {
        $( impl_maybe![% ($B % 8 != 0), $P, $T<$B>, *get, ^new]; )+
    };
    (niche: $($T:ty),+ $(,)?) => {
        $(
            impl_maybe![% false, $T, NonNiche<$T>, *get, ^new];
            impl_maybe![% true, $T, NonZero<$T>, *get, ^new, @non0];
        )+
    };
    (%
     $is_niche:expr, // IS_NICHE
     $prim:ty,
     $T:ty $(, <const $V:ident : $v:ty>)?
     $(, *$get:ident)?  // for: get_prim, prim
     $(, ^$new:ident)?  // for: from_prim, *_unchecked
     $(, @$non0:ident)? // identifies nonzero types, for: from_prim_lossy
    ) => {
        impl $(<const $V: $v>)? MaybeNiche<$T> {
            /* constants */

            /// Whether this representation uses a memory niche for layout optimization.
            pub const IS_NICHE: bool = $is_niche;

            /// Whether the representable domain forms a contiguous interval.
            ///
            /// That is, whether every primitive value `v` such that
            /// `MIN <= v <= MAX` is representable.
            pub const IS_CONTIGUOUS: bool = {
                // primitives, NonNiche, NonZero
                #[crate::compile(none($(<const $V: $v>)?))]
                const fn _is_contiguous $(<const $V: $v>)? () -> bool { true }
                // NonValue
                #[crate::compile(some($(<const $V: $v>)?))]
                const fn _is_contiguous $(<const $V: $v>)? () -> bool {
                    V == <$prim>::MIN || V == <$prim>::MAX
                }
                _is_contiguous$(::<$V>)?()
            };

            /// Whether the representable domain includes negative values.
            #[allow(unused_comparisons, reason = "for unsigned types")]
            pub const HAS_NEGATIVE: bool = Self::MIN.prim() < 0;

            /// The minimum representable value.
            pub const MIN: Self = Self(<$T>::MIN);
            /// The maximum representable value.
            pub const MAX: Self = Self(<$T>::MAX);

            /// The zero value, if representable by this type.
            pub const ZERO: Option<Self> = unwrap![ok_some Self::try_from_prim(0)];

            /* constructors */

            /// Creates a new `MaybeNiche` from a primitive value.
            /// # Errors
            /// - [`InvalidValue`] if the value violates the validity invariant of `T`.
            pub const fn try_from_prim(primitive: $prim) -> Result<Self, InvalidValue> {
                // WAIT: [proc_macro_hygiene](https://github.com/rust-lang/rust/issues/54727)
                // Can't use `compile` on expr or stmt, e.g.: return Some(Self(primitive));
                // so we need to leverage defined functions instead.

                // NonNiche, NonValue, NonZero
                #[crate::compile(some($($new)?))]
                const fn _new $(<const $V: $v>)? (v: $prim) -> Option<$T> { $( <$T>::$new(v) )? }
                // primitives
                #[crate::compile(none($($new)?))]
                const fn _new $(<const $V: $v>)? (v: $prim) -> Option<$T> { Some(v) }

                Ok(Self(unwrap![some_ok_or? _new(primitive), crate::InvalidValue]))
            }
            /// Creates a new `MaybeNiche` without any checks.
            /// # Safety
            /// For niche-optimized types, callers must ensure that
            /// `value` satisfies the variant's validity constraints.
            #[must_use]
            #[cfg(all(not(feature = "safe_num"), feature = "unsafe_niche"))]
            #[cfg_attr(nightly_doc, doc(cfg(feature = "unsafe_niche")))]
            pub const unsafe fn from_prim_unchecked(primitive: $prim) -> Self {
                // NonNiche, NonValue, NonZero
                #[crate::compile(some($($new)?))]
                const fn _new $(<const $V: $v>)? (v: $prim) -> $T { $crate::paste! {
                    unsafe { $( <$T>:: [< $new _unchecked >](v) )? }
                }}
                // primitives
                #[crate::compile(none($($new)?))]
                const fn _new $(<const $V: $v>)? (v: $prim) -> $T { v }

                Self(_new(primitive))
            }

            /// Creates a new `MaybeNiche` from a primitive value, converting invalid inputs
            /// into a valid but *approximate* representation.
            ///
            /// This constructor performs a **lossy conversion**, applying a best-effort
            /// fallback when the primitive violates the underlying type's invariant:
            ///
            /// - For `NonZero*` types, `0` becomes the smallest valid value (`MIN`).
            /// - For `NonValue*` types, conversion defers to their own
            ///   [`new_lossy`](NonValueU8::new_lossy)-style semantics.
            /// - For `NonNiche` and primitive integers, the value is used as-is.
            #[must_use]
            pub const fn from_prim_lossy(value: $prim) -> Self {
                // NonZero converts
                #[crate::compile(all(some($($new)?), some($($non0)?)))]
                const fn _lossy $(<const $V: $v>)? (v: $prim) -> $T {
                    if v == 0 { <$T>::MIN }
                    else {
                        cfg_select! { all(feature = "unsafe_niche", not(feature = "safe_num")) => {
                            unwrap![some_guaranteed_or_ub <$T>::new(v)]
                        } _ => { unwrap![some <$T>::new(v)] }}
                    }
                }
                // NonNiche, NonValue (has its own rules)
                #[crate::compile(all(some($($new)?), none($($non0)?)))]
                const fn _lossy $(<const $V: $v>)? (v: $prim) -> $T { $crate::paste! {
                    $( <$T>:: [< $new _lossy >](v) )?
                }}
                // primitives
                #[crate::compile(none($($new)?))]
                const fn _lossy $(<const $V: $v>)? (v: $prim) -> $T { v }

                Self(_lossy(value))
            }

            /// Tries to create a new `MaybeNiche` from a `usize`.
            /// # Errors
            /// - [`NicheValueError::Overflow`] if the value cannot be represented by the
            ///   underlying primitive type.
            /// - [`NicheValueError::InvalidValue`] if the value violates the validity
            ///   invariant of `T`.
            pub const fn try_from_usize(value: usize) -> Result<Self, NicheValueError> {
                // NonNiche, NonValue, NonZero
                #[crate::compile(some($($new)?))]
                const fn _new $(<const $V: $v>)? (v: $prim) -> Option<$T> { $( <$T>::$new(v) )? }
                // primitives
                #[crate::compile(none($($new)?))]
                const fn _new $(<const $V: $v>)? (v: $prim) -> Option<$T> { Some(v) }

                let prim = $crate::paste! { Cast(value).[<checked_cast_to_ $prim>]() };
                let prim = unwrap![ok_err_map? prim, |e| NicheValueError::from_overflow(e)];
                Ok(Self(unwrap![some_ok_or? _new(prim), NicheValueError::InvalidValue]))
            }

            /// Creates a new `MaybeNiche` from a `usize`, saturating at numeric bounds.
            ///
            /// The conversion applies the following steps:
            /// 1. The `usize` value is saturated to the bounds of the primitive type.
            /// 2. If the resulting value violates the niche invariant of `T`,
            ///    a best-effort lossy conversion is applied.
            #[must_use]
            pub const fn from_usize_saturating(value: usize) -> Self {
                let prim = $crate::paste! { Cast(value).[<saturating_cast_to_ $prim>]() };
                Self::from_prim_lossy(prim)
            }

            /// Creates a new `MaybeNiche` from a `usize`, wrapping at numeric bounds.
            ///
            /// The conversion applies the following steps:
            /// 1. The `usize` value is wrapped to the primitive type.
            /// 2. If the resulting value violates the niche invariant of `T`,
            ///    a best-effort lossy conversion is applied.
            #[must_use]
            pub const fn from_usize_wrapping(value: usize) -> Self {
                let prim = $crate::paste! { Cast(value).[<wrapping_cast_to_ $prim>]() };
                Self::from_prim_lossy(prim)
            }

            /* queries */

            /// Returns `true` if this representation uses a memory niche.
            #[must_use]
            pub const fn is_niche(self) -> bool { Self::IS_NICHE }

            /// Returns `true` if the representable domain is contiguous.
            ///
            /// That is, if every primitive value `v` such that `MIN <= v <= MAX` is representable.
            #[must_use]
            pub const fn is_contiguous(self) -> bool { Self::IS_CONTIGUOUS }

            /// Returns `true` if the representable domain includes negative values.
            #[must_use]
            pub const fn has_negative(self) -> bool { Self::HAS_NEGATIVE }

            /// Returns `true` if this type can represent zero.
            #[must_use]
            pub const fn has_zero(self) -> bool { Self::ZERO.is_some() }

            /// Returns `true` if `self == other`.
            #[must_use]
            pub const fn eq(self, other: Self) -> bool { self.prim() == other.prim() }
            /// Returns `true` if `self != other`.
            #[must_use]
            pub const fn ne(self, other: Self) -> bool { self.prim() != other.prim() }
            /// Returns `true` if `self < other`.
            #[must_use]
            pub const fn lt(self, other: Self) -> bool { self.prim() < other.prim() }
            /// Returns `true` if `self <= other`.
            #[must_use]
            pub const fn le(self, other: Self) -> bool { self.prim() <= other.prim() }
            /// Returns `true` if `self > other`.
            #[must_use]
            pub const fn gt(self, other: Self) -> bool { self.prim() > other.prim() }
            /// Returns `true` if `self >= other`.
            #[must_use]
            pub const fn ge(self, other: Self) -> bool { self.prim() >= other.prim() }

            /* primitive access */

            /// Returns the primitive carrier value.
            #[must_use]
            pub const fn get_prim(self) -> $prim { self.0 $( . $get() )? }

            /// Alias of [`get_prim`][Self::get_prim], emphasizing primitive access.
            #[must_use]
            pub const fn prim(self) -> $prim { self.get_prim() }

            /* casts */

            /// Converts the value into a `usize`, returning an error on overflow.
            ///
            /// # Errors
            /// Will return [`Overflow`] if `self` can't fit in a `usize`.
            pub const fn try_to_usize(self) -> Result<usize, Overflow> {
                Cast(self.get_prim()).checked_cast_to_usize()
            }
            /// Converts the value into a `usize`, saturating at the numeric bounds.
            #[must_use]
            pub const fn to_usize_saturating(self) -> usize {
                Cast(self.get_prim()).saturating_cast_to_usize()
            }
            /// Converts the value into a `usize`, wrapping at the numeric bounds.
            #[must_use]
            pub const fn to_usize_wrapping(self) -> usize {
                Cast(self.get_prim()).wrapping_cast_to_usize()
            }
        }
    };
}
impl_maybe![];

#[doc = crate::_tags!(no niche)]
/// A zero-cost wrapper that mimics a niche type without using a niche.
#[doc = crate::_doc_meta!{
    location("num/grain/niche", struct NonNiche),
}]
/// `NonNiche` represents the absence of niche constraints while preserving
/// API symmetry with niche-optimized numeric types.
///
/// Practical note:
///
/// `NonNiche<T>` is a concrete representation choice. It gives you a parallel,
/// non-optimized version of a type (e.g. fast vs compact) while keeping the
/// same public API and implementation surface.
///
/// Used in types like `charu` to provide a non-optimized parallel to
/// their niche-enabled counterparts.
///
/// See also [`MaybeNiche`], which abstracts over primitive, niche-optimized,
/// and non-optimized integer representations.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NonNiche<T: Copy>(pub T);

#[rustfmt::skip]
impl<T: Copy> NonNiche<T> {
    /// Creates a new `NonNiche` with the given value.
    ///
    /// This always succeeds, unlike `NonZero*` types.
    #[must_use]
    pub const fn new(value: T) -> Option<Self> { Some(Self(value)) }

    /// Creates a new `NonNiche` without checking.
    /// # Safety
    /// This is always safe since `NonNiche` doesn't have any validity constraints.
    /// Method provided for API completion.
    #[must_use]
    #[cfg(all(not(feature = "safe_num"), feature = "unsafe_niche"))]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "unsafe_niche")))]
    pub const unsafe fn new_unchecked(value: T) -> Self { Self(value) }

    /// Creates a NonNiche, automatically converting any prohibited values.
    ///
    /// There are no prohibited values. Method provided for API completion.
    #[must_use]
    pub const fn new_lossy(value: T) -> Self { Self(value) }

    /// Extracts the inner value.
    #[must_use]
    pub const fn get(self) -> T { self.0 }
}

#[rustfmt::skip]
impl<T: Copy> From<T> for NonNiche<T> {
    fn from(value: T) -> Self { Self(value) }
}

impl<T: Copy + ConstInit> ConstInit for NonNiche<T> {
    const INIT: Self = Self(T::INIT);
}

// helper make implementations over primitives.
macro_rules! impl_non {
    () => { impl_non!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize); };
    ($($prim:ty),+) => {
        $(
            impl NonNiche<$prim> {
                /// The minimum possible value.
                pub const MIN: Self = Self(<$prim>::MIN);
                /// The maximum possible value.
                pub const MAX: Self = Self(<$prim>::MAX);
            }
        )+
    };
}
impl_non![];

#[cfg(test)]
mod _test {
    use super::{BittenU8, MaybeNiche, NonNiche, NonValueU8};

    #[test]
    fn maybe_niche() {
        let u = MaybeNiche(3_u8);
        let nv0 = MaybeNiche(NonValueU8::<0>::new(3).unwrap());
        let nv1 = MaybeNiche(NonValueU8::<1>::new(3).unwrap());

        // u8
        assert_eq![u.is_contiguous(), true];
        assert_eq![u.is_niche(), false];
        assert_eq![u.has_zero(), true];
        // NonValue::<0>
        assert_eq![nv0.is_contiguous(), true];
        assert_eq![nv0.is_niche(), true];
        assert_eq![nv0.has_zero(), false];
        // NonValue::<1>
        assert_eq![nv1.is_contiguous(), false];
        assert_eq![nv1.is_niche(), true];
        assert_eq![nv1.has_zero(), true];
    }
    #[test]
    #[cfg(feature = "niche")]
    fn gate_niche() {
        use super::NonZero;

        let nn = MaybeNiche(NonNiche::<u8>::new(3).unwrap());
        let n0 = MaybeNiche(NonZero::<u8>::new(3).unwrap());

        // NonNiche
        assert_eq![nn.is_contiguous(), true];
        assert_eq![nn.is_niche(), false];
        assert_eq![nn.has_zero(), true];
        // NonZero
        assert_eq![n0.is_contiguous(), true];
        assert_eq![n0.is_niche(), true];
        assert_eq![n0.has_zero(), false];
    }
    #[test]
    fn maybe_niche_bitten_u8() {
        type B = BittenU8<3>;
        assert_eq!(MaybeNiche::<B>::MIN.prim(), 0);
        assert_eq!(MaybeNiche::<B>::MAX.prim(), 31);
        assert_eq!(MaybeNiche::<B>::ZERO.unwrap().prim(), 0);
        assert_eq!(MaybeNiche::<B>::try_from_prim(31).unwrap().prim(), 31);
        assert!(MaybeNiche::<B>::try_from_prim(32).is_err());
        assert_eq!(MaybeNiche::<B>::from_prim_lossy(255).prim(), 31);
        assert!(MaybeNiche::<B>::IS_NICHE);
        assert!(MaybeNiche::<B>::IS_CONTIGUOUS);
        assert!(!MaybeNiche::<B>::HAS_NEGATIVE);
    }
    #[test]
    fn non_niche() {
        let nn = NonNiche::<u8>::new(3).unwrap();
        let wrapped = MaybeNiche::new(nn);

        assert_eq!(wrapped.get().get(), 3);
    }
}
