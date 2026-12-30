//
//! Defines the [`lane!`] macro.
//

#[doc = crate::_tags!(construction code num)]
/// Defines a fixed-width lane type.
#[doc = crate::_doc_meta!{
    location("num/grain", macro lane),
}]
/// It has optional implementations for the given integer and floating-point primitive types.
///
/// It offers parallel APIs, depending on the method suffix.
/// - `_plain`: A plain, compile-time friendly, unrolled fallback.
/// - `_core_simd`:  A nightly-only portable SIMD implementation, that will stabilize some day.
/// - `_dep_wide`:  A stable SIMD implementation, leveraging the `wide` crate.
// And the method without a suffix chooses from the available XXX
// in the following order of preference, from highest to lowest: core_simd → dep_wide → plain.
///
/// Each section lists the primitives to implement:
/// - `signed(..)`, `unsigned(..)`: integer methods.
/// - `float(..)`: floating-point methods, elementwise math (`abs`, `floor`, `sin`, `cos`,
///   `exp`, `tanh`), and the `/` and unary `-` operators.
///
/// Every section implements `+`, `-`, `*` (and their assigning forms),
/// with lanes and with scalars on either side.
/// - `glsl(..)`: implements [`GlslFloat`][crate::GlslFloat], so the lanes can be the scalar
///   of the GLSL vectors, and one shader runs over a whole lane of pixels at once.
///   It needs `float(..)` for the same primitives, and the `glsl` feature in `devela`.
///
/// The methods are generated in the calling crate, so with `--cfg nightly_simd`
/// that crate must enable `#![cfg_attr(nightly_simd, feature(portable_simd))]`.
///
/// # Examples
/// ```
/// # #![cfg_attr(nightly_simd, feature(portable_simd))]
/// use devela::lane;
///
/// // 1. Auto lane definition
/// lane!(auto Lane4 lanes(4); signed(i32); float(f32););
/// // 2. Custom lane definition
/// lane! {
///     /// Doc comments.
///     #[repr(transparent)]
///     #[derive(Copy, Clone, Debug)]
///     pub struct Lane8 pub(crate) lanes(8);
///     unsigned(u8, u16);
/// }
///
/// // 3. Implementation-only (attach new primitive impls to a previews definition)
/// lane![impl Lane8 lanes(8); signed(i64);];
///
/// // operators and elementwise math
/// let mut a = Lane4([0.0_f32, 1.0, 2.0, 3.0]) * 0.5 + 1.0;
/// a.floor_assign();
/// assert_eq![a.0, [1.0, 1.0, 2.0, 2.0]];
/// ```
///
/// See also [`Lane4_i32Example`][crate::Lane4_i32Example]
/// for the exact methods implementations.
#[macro_export]
#[cfg_attr(cargo_primary_package, doc(hidden))]
macro_rules! lane· {
    (
    /* public macro arms */

        // 1. auto definition & impls
        auto $name:ident lanes($L:literal) ; $($rest:tt)*
    ) => {
        $crate::lane! {
            #[doc = concat!("A fixed-width pack of ", stringify!($L),
            " numeric lanes for parallel elementwise operations.")]
            #[repr(transparent)]
            #[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
            pub struct $name pub lanes($L);

            $($rest)*
        }
    };
    (
        // 2. custom struct definition & impls
        $(#[$attr:meta])*
        $vis:vis struct $name:ident $vis_inner:vis lanes($L:literal);
        $($rest:tt)*
    ) => {
        $(#[$attr])*
        $vis struct $name<T>($vis_inner [T; $L]);

        impl<T: $crate::ConstInit> $crate::ConstInit for $name<T> {
            const INIT: Self = Self([T::INIT; $L]);
        }

        $crate::__lane!(%impls $name : $L ; $($rest)*);
    };
    (
        // 3. only impls
        impl $name:ident lanes($L:literal) ; $($rest:tt)*
    ) => {
        $crate::__lane!(%impls $name : $L ; $($rest)*);
    };
}
#[doc(inline)]
pub use lane· as lane;

// Private arms of `lane!`.
#[doc(hidden)]
#[macro_export]
macro_rules! __lane· {
    //% impl group dispatch
    (%impls $name:ident : $L:literal ;) => {};
    (%impls $name:ident : $L:literal ; signed($($tys:ty),*); $($rest:tt)*) => {
        $crate::__lane!(%$name : $L signed($($tys),*));
        $crate::__lane!(%impls $name : $L ; $($rest)*);
    };
    (%impls $name:ident : $L:literal ; unsigned($($tys:ty),*); $($rest:tt)*) => {
        $crate::__lane!(%$name : $L unsigned($($tys),*));
        $crate::__lane!(%impls $name : $L ; $($rest)*);
    };
    (%impls $name:ident : $L:literal ; float($($tys:ty),*); $($rest:tt)*) => {
        $crate::__lane!(%$name : $L float($($tys),*));
        $crate::__lane!(%impls $name : $L ; $($rest)*);
    };
    (%impls $name:ident : $L:literal ; glsl($($tys:ty),*); $($rest:tt)*) => {
        $( $crate::__lane!(%impl_glsl $name : $L for $tys); )*
        $crate::__lane!(%impls $name : $L ; $($rest)*);
    };
    //% type category dispatch
    (%$name:ident : $L:literal signed($($t:ty),+)) => {
        $(
            $crate::__lane!(%impl_common $name : $L for $t);
            $crate::__lane!(%impl_int $name : $L for $t);
        )+
    };
    (%$name:ident : $L:literal unsigned($($t:ty),+)) => {
        $(
            $crate::__lane!(%impl_common $name : $L for $t);
            $crate::__lane!(%impl_int $name : $L for $t);
        )+
    };
    (%$name:ident : $L:literal float($($t:ty),+)) => {
        $(
            $crate::__lane!(%impl_common $name : $L for $t);
            $crate::__lane!(%impl_float $name : $L for $t);
            $crate::__lane!(%impl_float_ops $name : $L for $t);
        )+
    };
    //% impl blocks for single types
    (%impl_common $name:ident : $L:literal for $t:ty) => { $crate::paste! {
        #[allow(dead_code)]
        #[allow(unexpected_cfgs)]
        /// # Common methods for all integers and floating-point primitives.
        impl $name<$t> {
            /* broadcasting / constructing */

            #[doc = "Builds a lane pack from the first " $L " bytes of a byte slice."]
            /// # Panics
            #[doc = "Panics if `bytes.len() < " $L "`."]
            pub const fn from_byte_values(bytes: &[u8]) -> Self {
                Self( $crate::punroll! { $L[] |i| bytes[i] as $t })
            }

            #[doc = "Builds a lane pack from the first " $L " elements of a slice."]
            /// # Panics
            #[doc = "Panics if `slice.len() < " $L "`."]
            pub const fn from_slice(slice: &[$t]) -> Self {
                Self( $crate::punroll! { $L[] |i| slice[i] })
            }

            /// Fills all lanes with the same value.
            pub const fn splat(v: $t) -> Self {
                Self([v; $L])
            }
            // TODO: pub const fn splat_plain(v: $t) -> Self {}

            /* arithmetic: elementwise */

            /// Adds each lane of `rhs` to the corresponding lane in `self`.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn add_assign(&mut self, rhs: Self) {
                $crate::__lane_dispatch!(self, add_assign(rhs));
            }
            /// Adds each lane of `rhs` to the corresponding lane in `self`.
            /// # Panics
            /// Panics on integer overflow (debug and const only).
            pub const fn add_assign_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| self.0[i] += rhs.0[i] }
            }
            #[doc = $crate::_ADD_ASSIGN_SIMD!()]
            #[cfg(nightly_simd)]
            #[$crate::macro_apply($crate::__doc_show_devela(nightly_simd))]
            pub fn add_assign_core_simd(&mut self, rhs: Self) {
                $crate::_core_simd_use!($t, $L);
                let a = Simd::from_array(self.0); let b = Simd::from_array(rhs.0);
                self.0 = (a + b).to_array();
            }
            $crate::_dep_wide_compile! { for ALL_OR_ELSE $t, $L;
                #[doc = $crate::_ADD_ASSIGN_SIMD!()]
                pub fn add_assign_dep_wide(&mut self, rhs: Self) {
                    $crate::_dep_wide_use!($t, $L);
                    let a = Wide::from(self.0); let b = Wide::from(rhs.0);
                    self.0 = (a + b).into();
                } else {
                    $crate::punroll! { $L |i| self.0[i] += rhs.0[i] }
                }
            }

            /// Subtracts each lane of `rhs` from the corresponding lane in `self`.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn sub_assign(&mut self, rhs: Self) {
                $crate::__lane_dispatch!(self, sub_assign(rhs));
            }
            /// Subtracts each lane of `rhs` from the corresponding lane in `self`.
            /// # Panics
            /// Panics on integer overflow (debug and const only).
            pub const fn sub_assign_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| self.0[i] -= rhs.0[i] }
            }
            #[doc = $crate::_SUB_ASSIGN_SIMD!()]
            #[cfg(nightly_simd)]
            #[$crate::macro_apply($crate::__doc_show_devela(nightly_simd))]
            pub fn sub_assign_core_simd(&mut self, rhs: Self) {
                $crate::_core_simd_use!($t, $L);
                let a = Simd::from_array(self.0); let b = Simd::from_array(rhs.0);
                self.0 = (a - b).to_array();
            }
            $crate::_dep_wide_compile! { for ALL_OR_ELSE $t, $L;
                #[doc = $crate::_SUB_ASSIGN_SIMD!()]
                pub fn sub_assign_dep_wide(&mut self, rhs: Self) {
                    $crate::_dep_wide_use!($t, $L);
                    let a = Wide::from(self.0); let b = Wide::from(rhs.0);
                    self.0 = (a - b).into();
                } else {
                    $crate::punroll! { $L |i| self.0[i] -= rhs.0[i] }
                }
            }

            /// Multiplies each lane of `self` by the corresponding lane of `rhs`.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn mul_assign(&mut self, rhs: Self) {
                $crate::__lane_dispatch!(self, mul_assign(rhs));
            }
            /// Multiplies each lane of `self` by the corresponding lane of `rhs`.
            /// # Panics
            /// Panics on integer overflow (debug and const only).
            pub const fn mul_assign_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| self.0[i] *= rhs.0[i] }
            }
            #[doc = $crate::_MUL_ASSIGN_SIMD!()]
            #[cfg(nightly_simd)]
            #[$crate::macro_apply($crate::__doc_show_devela(nightly_simd))]
            pub fn mul_assign_core_simd(&mut self, rhs: Self) {
                $crate::_core_simd_use!($t, $L);
                let a = Simd::from_array(self.0); let b = Simd::from_array(rhs.0);
                self.0 = (a * b).to_array();
            }
            $crate::_dep_wide_compile! { for ALL_OR_ELSE $t, $L;
                #[doc = $crate::_MUL_ASSIGN_SIMD!()]
                pub fn mul_assign_dep_wide(&mut self, rhs: Self) {
                    $crate::_dep_wide_use!($t, $L);
                    let a = Wide::from(self.0); let b = Wide::from(rhs.0);
                    self.0 = (a * b).into();
                } else {
                    $crate::punroll! { $L |i| self.0[i] *= rhs.0[i] }
                }
            }

            /// Applies elementwise modular reduction.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn rem_assign(&mut self, rhs: Self) {
                $crate::__lane_dispatch!(plain: self, rem_assign(rhs)); // IMPROVE
            }
            /// Applies elementwise modular reduction.
            /// # Panics
            /// Panics if any divisor is zero.
            pub const fn rem_assign_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| self.0[i] %= rhs.0[i] }
            }

            // NOTE: div_assign is separated between int and floats
            /// Divides each lane by the corresponding lane in `rhs` (truncating division).
            /// # Panics
            /// Panics if any divisor is zero or on signed integer overflow.
            pub const fn div_assign_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| self.0[i] /= rhs.0[i] }
            }
            // NOTE: div_assign_dep_wide only supports floats
            #[doc = $crate::_DIV_ASSIGN_SIMD!()]
            #[cfg(nightly_simd)]
            #[$crate::macro_apply($crate::__doc_show_devela(nightly_simd))]
            pub fn div_assign_core_simd(&mut self, rhs: Self) {
                $crate::_core_simd_use!($t, $L);
                let a = Simd::from_array(self.0); let b = Simd::from_array(rhs.0);
                self.0 = (a / b).to_array();
            }

            /// Negates each lane in place.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn neg_assign(&mut self) {
                $crate::__lane_dispatch!(plain: self, neg_assign()); // IMPROVE
            }
            // NOTE: neg_assign_plain has separated impls for integers and floats.

            /* arithmetic: scalar */

            // TODO: add scalar SIMD impls
            /// Adds the scalar `rhs` to each lane in `self`.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn add_scalar_assign(&mut self, rhs: $t) {
                $crate::__lane_dispatch!(plain: self, add_scalar_assign(rhs)); // IMPROVE
            }
            /// Adds the scalar `rhs` to each lane in `self`.
            /// # Panics
            /// Panics on integer overflow (debug and const only).
            pub const fn add_scalar_assign_plain(&mut self, rhs: $t) {
                $crate::punroll! { $L |i| self.0[i] += rhs }
            }

            /// Subtracts the scalar `rhs` from each lane in `self`.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn sub_scalar_assign(&mut self, rhs: $t) {
                $crate::__lane_dispatch!(plain: self, sub_scalar_assign(rhs)); // IMPROVE
            }
            /// Subtracts the scalar `rhs` from each lane in `self`.
            /// # Panics
            /// Panics on integer overflow (debug and const only).
            pub const fn sub_scalar_assign_plain(&mut self, rhs: $t) {
                $crate::punroll! { $L |i| self.0[i] -= rhs }
            }

            /// Multiplies each lane by the scalar `rhs`.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn mul_scalar_assign(&mut self, rhs: $t) {
                $crate::__lane_dispatch!(plain: self, mul_scalar_assign(rhs)); // IMPROVE
            }
            /// Multiplies each lane by the scalar `rhs`.
            /// # Panics
            /// Panics on integer overflow (debug and const only).
            pub const fn mul_scalar_assign_plain(&mut self, rhs: $t) {
                $crate::punroll! { $L |i| self.0[i] *= rhs }
            }

            /// Applies scalar modular reduction to each lane.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn rem_scalar_assign(&mut self, rhs: $t) {
                $crate::__lane_dispatch!(plain: self, rem_scalar_assign(rhs)); // IMPROVE
            }
            /// Applies scalar modular reduction to each lane.
            /// # Panics
            /// Panics if `rhs == 0`.
            pub const fn rem_scalar_assign_plain(&mut self, rhs: $t) {
                $crate::punroll! { $L |i| self.0[i] %= rhs }
            }

            /// Divides each lane by the scalar `rhs` (truncating division).
            #[doc = $crate::_LANE_AUTO!()]
            pub fn div_scalar_assign(&mut self, rhs: $t) {
                $crate::__lane_dispatch!(plain: self, div_scalar_assign(rhs)); // IMPROVE
            }
            /// Divides each lane by the scalar `rhs` (truncating division).
            /// # Panics
            /// Panics if `rhs == 0` or on signed integer overflow.
            pub const fn div_scalar_assign_plain(&mut self, rhs: $t) {
                $crate::punroll! { $L |i| self.0[i] /= rhs }
            }

            /* comparisons and clamping */

            /// Returns the minimum lane value.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn min(&mut self, rhs: Self) {
                $crate::__lane_dispatch!(no_dep_wide: self, min(rhs)); // BUG
            }
            /// Returns the minimum lane value.
            pub const fn min_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| if rhs.0[i] < self.0[i] { self.0[i] = rhs.0[i]; } }
            }
            // NOTE: min_core_simd has separate implementation for integer and floats
            $crate::_dep_wide_compile! { for ALL_OR_ELSE $t, $L;
                #[doc = $crate::_MIN_SIMD!()]
                pub fn min_dep_wide(&mut self, rhs: Self) {
                    $crate::_dep_wide_use!($t, $L);
                    let a = Wide::from(self.0); let b = Wide::from(rhs.0);
                    self.0 = a.min(b).into();
                } else {
                    $crate::punroll! { $L |i| if rhs.0[i] < self.0[i] { self.0[i] = rhs.0[i]; } }
                }
            }

            /// Returns the maximum lane value.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn max(&mut self, rhs: Self) {
                $crate::__lane_dispatch!(no_dep_wide: self, max(rhs));
            }
            /// Returns the maximum lane value.
            pub const fn max_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| if rhs.0[i] > self.0[i] { self.0[i] = rhs.0[i]; } }
            }
            // NOTE: max_core_simd has separate implementation for integer and floats
            $crate::_dep_wide_compile! { for ALL_OR_ELSE $t, $L;
                #[doc = $crate::_MAX_SIMD!()]
                pub fn max_dep_wide(&mut self, rhs: Self) {
                    $crate::_dep_wide_use!($t, $L);
                    let a = Wide::from(self.0); let b = Wide::from(rhs.0);
                    self.0 = a.max(b).into();
                } else {
                    $crate::punroll! { $L |i| if rhs.0[i] > self.0[i] { self.0[i] = rhs.0[i]; } }
                }
            }

            /// Clamps each lane to the inclusive `[lo, hi]` range.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn clamp_assign(&mut self, lo: $t, hi: $t) {
                $crate::__lane_dispatch!(plain: self, clamp_assign(lo, hi)); // IMPROVE
            }
            /// Clamps each lane to the inclusive `[lo, hi]` range.
            pub const fn clamp_assign_plain(&mut self, lo: $t, hi: $t) {
                $crate::punroll! { $L |i| {
                    let x = self.0[i];
                    self.0[i] = if x < lo { lo } else if x > hi { hi } else { x };
                }}
            }

            /* reductions */

            /// Returns the horizontal minimum of all lanes.
            pub const fn min_reduce_plain(&self) -> $t {
                let mut m = self.0[0];
                $crate::punroll! { $L |i| if i != 0 && self.0[i] < m { m = self.0[i]; } }
                m
            }
            // TODO: max_reduce_core_simd → reduce_min (separate for int|float)
            // CHECK: max_reduce_dep_wide

            /// Returns the horizontal maximum of all lanes.
            pub const fn max_reduce_plain(&self) -> $t {
                let mut m = self.0[0];
                $crate::punroll! { $L |i| if i != 0 && self.0[i] > m { m = self.0[i]; } }
                m
            }
            // TODO: min_reduce_core_simd → reduce_min (separate for int|float)
            // CHECK: min_reduce_dep_wide

            /// Returns the sum of all lanes.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn sum(&self) -> $t {
                $crate::__lane_dispatch!(plain: self, sum()) // IMPROVE
            }
            /// Returns the sum of all lanes.
            pub const fn sum_plain(&self) -> $t {
                let mut acc = self.0[0];
                $crate::punroll! { $L |i| if i != 0 { acc += self.0[i]; } }
                acc
            }
        }
        impl $crate::AddAssign<Self> for $name<$t> {
            fn add_assign(&mut self, rhs: Self) { self.add_assign(rhs) } }
        impl $crate::SubAssign<Self> for $name<$t> {
            fn sub_assign(&mut self, rhs: Self) { self.sub_assign(rhs) } }
        impl $crate::MulAssign<Self> for $name<$t> {
            fn mul_assign(&mut self, rhs: Self) { self.mul_assign(rhs) } }
        impl $crate::RemAssign<Self> for $name<$t> {
            fn rem_assign(&mut self, rhs: Self) { self.rem_assign(rhs) } }
        impl $crate::AddAssign<$t> for $name<$t> {
            fn add_assign(&mut self, rhs: $t) { self.add_scalar_assign(rhs) } }
        impl $crate::SubAssign<$t> for $name<$t> {
            fn sub_assign(&mut self, rhs: $t) { self.sub_scalar_assign(rhs) } }
        impl $crate::MulAssign<$t> for $name<$t> {
            fn mul_assign(&mut self, rhs: $t) { self.mul_scalar_assign(rhs) } }
        impl $crate::RemAssign<$t> for $name<$t> {
            fn rem_assign(&mut self, rhs: $t) { self.rem_scalar_assign(rhs) } }
        $crate::__lane!(%op $name : $t, Add add add_assign add_scalar_assign);
        $crate::__lane!(%op $name : $t, Sub sub sub_assign sub_scalar_assign);
        $crate::__lane!(%op $name : $t, Mul mul mul_assign mul_scalar_assign);
    }}; // %impl_common
    (%impl_int $name:ident : $L:literal for $t:ty) => { $crate::paste! {
        #[allow(dead_code)]
        #[allow(unexpected_cfgs)]
        /// # Methods for integer primitives.
        impl $name<$t> {
            /* arithmetic: elementwise */

            /// Divides each lane by the corresponding lane in `rhs` (truncating division).
            #[doc = $crate::_LANE_AUTO!()]
            pub fn div_assign(&mut self, rhs: Self) {
                // NOTE: div_assign_dep_wide impl does not support integers
                $crate::__lane_dispatch!(no_dep_wide: self, div_assign(rhs));
            }

            /// Negates each lane in place.
            /// # Panics
            /// Panics on integer overflow (debug and const only).
            ///
            /// For signed integers, overflow occurs when the value is the minimum representable
            /// integer. Unsigned integers wrap according to two's complement semantics.
            // NOTE: separate implementations for floating-point and integers.
            pub const fn neg_assign_plain(&mut self) {
                $crate::punroll! { $L |i| self.0[i] = (0 as $t).wrapping_sub(self.0[i]) }
            }

            /* saturating and wrapping (no simd impls) */

            /// Adds each lane of `rhs` to the corresponding lane in `self`,
            /// saturating on overflow.
            pub const fn saturating_add_assign_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| self.0[i] = self.0[i].saturating_add(rhs.0[i]) }
            }
            /// Adds each lane of `rhs` to the corresponding lane in `self`,
            /// wrapping on overflow.
            pub const fn wrapping_add_assign_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| self.0[i] = self.0[i].wrapping_add(rhs.0[i]) }
            }

            /// Subtracts each lane of `rhs` from the corresponding lane in `self`,
            /// saturating on overflow.
            pub const fn saturating_sub_assign_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| self.0[i] = self.0[i].saturating_sub(rhs.0[i]) }
            }
            /// Subtracts each lane of `rhs` from the corresponding lane in `self`,
            /// wrapping on overflow.
            pub const fn wrapping_sub_assign_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| self.0[i] = self.0[i].wrapping_sub(rhs.0[i]) }
            }

            /// Multiplies each lane of `rhs` by the corresponding lane in `self`,
            /// wrapping on overflow.
            pub const fn wrapping_mul_assign_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| self.0[i] = self.0[i].wrapping_mul(rhs.0[i]) }
            }

            /* alternative fast integer division */

            // TODO FIX IMPROVE
            // /// Divides each lane by the scalar `rhs`, using an optimized
            // /// [`Divisor`][crate::Divisor].
            // /// # Panics
            // /// Panics if `rhs == 0` or if signed division overflows.
            // pub const fn div_scalar_fast_assign_plain(&mut self, rhs: $t) {
            //     let d = $crate::Divisor::<$t>::new(rhs).expect("Divisor::new(0) is invalid");
            //     $crate::punroll! { $L |i| self.0[i] = d.div_of(self.0[i]) }
            // }

            /* bitwise operations */

            /// Bitwise AND each lane with the corresponding lane in `rhs`.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn bitand_assign(&mut self, rhs: Self) {
                $crate::__lane_dispatch!(self, bitand_assign(rhs));
            }
            /// Bitwise AND each lane with the corresponding lane in `rhs`.
            pub const fn bitand_assign_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| self.0[i] &= rhs.0[i] }
            }
            #[doc = $crate::_BITAND_ASSIGN_SIMD!()]
            #[cfg(nightly_simd)]
            #[$crate::macro_apply($crate::__doc_show_devela(nightly_simd))]
            pub fn bitand_assign_core_simd(&mut self, rhs: Self) {
                $crate::_core_simd_use!($t, $L);
                let a = Simd::from_array(self.0); let b = Simd::from_array(rhs.0);
                self.0 = (a & b).to_array();
            }
            $crate::_dep_wide_compile! { for INT_OR_ELSE $t, $L;
                #[doc = $crate::_BITAND_ASSIGN_SIMD!()]
                pub fn bitand_assign_dep_wide(&mut self, rhs: Self) {
                    $crate::_dep_wide_use!($t, $L);
                    let a = Wide::from(self.0); let b = Wide::from(rhs.0);
                    self.0 = (a & b).into();
                } else {
                    $crate::punroll! { $L |i| self.0[i] &= rhs.0[i] }
                }
            }

            /// Bitwise OR each lane with the corresponding lane in `rhs`.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn bitor_assign(&mut self, rhs: Self) {
                $crate::__lane_dispatch!(self, bitor_assign(rhs));
            }
            /// Bitwise OR each lane with the corresponding lane in `rhs`.
            pub const fn bitor_assign_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| self.0[i] |= rhs.0[i] }
            }
            #[doc = $crate::_BITOR_ASSIGN_SIMD!()]
            #[cfg(nightly_simd)]
            #[$crate::macro_apply($crate::__doc_show_devela(nightly_simd))]
            pub fn bitor_assign_core_simd(&mut self, rhs: Self) {
                $crate::_core_simd_use!($t, $L);
                let a = Simd::from_array(self.0); let b = Simd::from_array(rhs.0);
                self.0 = (a | b).to_array();
            }
            $crate::_dep_wide_compile! { for INT_OR_ELSE $t, $L;
                #[doc = $crate::_BITOR_ASSIGN_SIMD!()]
                pub fn bitor_assign_dep_wide(&mut self, rhs: Self) {
                    $crate::_dep_wide_use!($t, $L);
                    let a = Wide::from(self.0); let b = Wide::from(rhs.0);
                    self.0 = (a | b).into();
                } else {
                    $crate::punroll! { $L |i| self.0[i] |= rhs.0[i] }
                }
            }

            /// Bitwise XOR each lane with the corresponding lane in `rhs`.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn bitxor_assign(&mut self, rhs: Self) {
                $crate::__lane_dispatch!(self, bitxor_assign(rhs));
            }
            /// Bitwise XOR each lane with the corresponding lane in `rhs`.
            pub const fn bitxor_assign_plain(&mut self, rhs: Self) {
                $crate::punroll! { $L |i| self.0[i] ^= rhs.0[i] }
            }
            #[doc = $crate::_BITXOR_ASSIGN_SIMD!()]
            #[cfg(nightly_simd)]
            #[$crate::macro_apply($crate::__doc_show_devela(nightly_simd))]
            pub fn bitxor_assign_core_simd(&mut self, rhs: Self) {
                $crate::_core_simd_use!($t, $L);
                let a = Simd::from_array(self.0); let b = Simd::from_array(rhs.0);
                self.0 = (a ^ b).to_array();
            }
            $crate::_dep_wide_compile! { for INT_OR_ELSE $t, $L;
                #[doc = $crate::_BITXOR_ASSIGN_SIMD!()]
                pub fn bitxor_assign_dep_wide(&mut self, rhs: Self) {
                    $crate::_dep_wide_use!($t, $L);
                    let a = Wide::from(self.0); let b = Wide::from(rhs.0);
                    self.0 = (a ^ b).into();
                } else {
                    $crate::punroll! { $L |i| self.0[i] ^= rhs.0[i] }
                }
            }

            /* shifts */

            /// Shifts each lane left by `n`.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn shl_assign(&mut self, n: $t) {
                $crate::__lane_dispatch!(self, shl_assign(n));
            }
            /// Shifts each lane left by `n`.
            pub const fn shl_assign_plain(&mut self, n: $t) {
                $crate::punroll! { $L |i| self.0[i] <<= n }
            }
            #[doc = $crate::_SHL_ASSIGN_SIMD!()]
            #[cfg(nightly_simd)]
            #[$crate::macro_apply($crate::__doc_show_devela(nightly_simd))]
            pub fn shl_assign_core_simd(&mut self, n: $t) {
                $crate::_core_simd_use!($t, $L);
                let a = Simd::from_array(self.0);
                self.0 = (a << n).to_array();
            }
            $crate::_dep_wide_compile! { for SHIFT_OR_ELSE $t, $L;
                #[doc = $crate::_SHL_ASSIGN_SIMD!()]
                pub fn shl_assign_dep_wide(&mut self, n: $t) {
                    $crate::_dep_wide_use!($t, $L);
                    let a = Wide::from(self.0);
                    self.0 = (a << n).into();
                } else {
                    $crate::punroll! { $L |i| self.0[i] <<= n }
                }
            }

            /// Shifts each lane right by `n`.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn shr_assign(&mut self, n: $t) {
                $crate::__lane_dispatch!(self, shr_assign(n));
            }
            /// Shifts each lane right by `n`.
            ///
            /// Performs an arithmetic right shift for signed integers,
            /// and a logical right shift for unsigned integers.
            pub const fn shr_assign_plain(&mut self, n: $t) {
                $crate::punroll! { $L |i| self.0[i] >>= n }
            }
            #[doc = $crate::_SHR_ASSIGN_SIMD!()]
            #[cfg(nightly_simd)]
            #[$crate::macro_apply($crate::__doc_show_devela(nightly_simd))]
            pub fn shr_assign_core_simd(&mut self, n: $t) {
                $crate::_core_simd_use!($t, $L);
                let a = Simd::from_array(self.0);
                self.0 = (a >> n).to_array();
            }
            $crate::_dep_wide_compile! { for SHIFT_OR_ELSE $t, $L;
                #[doc = $crate::_SHR_ASSIGN_SIMD!()]
                pub fn shr_assign_dep_wide(&mut self, n: $t) {
                    $crate::_dep_wide_use!($t, $L);
                    let a = Wide::from(self.0);
                    self.0 = (a >> n).into();
                } else {
                    $crate::punroll! { $L |i| self.0[i] >>= n }
                }
            }

            /* comparison, reduction */

            // NOTE: separate implementations for floating-point and integers.
            #[doc = $crate::_MIN_SIMD!()]
            #[cfg(nightly_simd)]
            #[$crate::macro_apply($crate::__doc_show_devela(nightly_simd))]
            pub fn min_core_simd(&mut self, rhs: Self) {
                $crate::_core_simd_use!($t, $L);
                let a = Simd::from_array(self.0); let b = Simd::from_array(rhs.0);
                self.0 = a.min(b).to_array();
            }

            // NOTE: separate implementations for floating-point and integers.
            #[doc = $crate::_MAX_SIMD!()]
            #[cfg(nightly_simd)]
            #[$crate::macro_apply($crate::__doc_show_devela(nightly_simd))]
            pub fn max_core_simd(&mut self, rhs: Self) {
                $crate::_core_simd_use!($t, $L);
                let a = Simd::from_array(self.0); let b = Simd::from_array(rhs.0);
                self.0 = a.max(b).to_array();
            }
        }
    }}; // %impl_int
    (%impl_float $name:ident : $L:literal for $t:ty) => { $crate::paste! {
        /// Methods for floating-point primitives.
        #[allow(dead_code)]
        #[allow(unexpected_cfgs)]
        impl $name<$t> {
            /// Divides each lane by the corresponding lane in `rhs` (truncating division).
            ///
            /// This method is only available for floating-points.
            #[doc = $crate::_LANE_AUTO!()]
            pub fn div_assign(&mut self, rhs: Self) {
                $crate::__lane_dispatch!(self, div_assign(rhs));
            }
            // NOTE: div_assign_dep_wide only support floats
            $crate::_dep_wide_compile! { for ALL_OR_ELSE $t, $L;
                #[doc = $crate::_DIV_ASSIGN_SIMD!()]
                pub fn div_assign_dep_wide(&mut self, rhs: Self) {
                    $crate::_dep_wide_use!($t, $L);
                    let a = Wide::from(self.0); let b = Wide::from(rhs.0);
                    self.0 = (a / b).into();
                } else {
                    $crate::punroll! { $L |i| self.0[i] /= rhs.0[i] }
                }
            }

            /// Negates each lane in place.
            // NOTE: separate implementations for floating-point and integers.
            pub const fn neg_assign_plain(&mut self) {
                $crate::punroll! { $L |i| self.0[i] = -self.0[i] }
            }

            /* elementwise math */

            $crate::__lane!(%float_unary $L for $t, abs, "absolute value");
            $crate::__lane!(%float_unary $L for $t, floor, "floor, the largest integer not above it");
            $crate::__lane!(%float_unary $L for $t, sin, "sine, in radians");
            $crate::__lane!(%float_unary $L for $t, cos, "cosine, in radians");
            $crate::__lane!(%float_unary $L for $t, exp, "exponential, `e^x`");
            $crate::__lane!(%float_unary $L for $t, tanh, "hyperbolic tangent");

            /* comparison, reduction */

            // NOTE: separate implementations for floating-point and integers.
            #[doc = $crate::_MIN_SIMD!()]
            #[cfg(nightly_simd)]
            #[$crate::macro_apply($crate::__doc_show_devela(nightly_simd))]
            pub fn min_core_simd(&mut self, rhs: Self) {
                $crate::_core_simd_use!($t, $L);
                let a = Simd::from_array(self.0); let b = Simd::from_array(rhs.0);
                self.0 = a.simd_min(b).to_array();
            }
            // NOTE: separate implementations for floating-point and integers.
            #[doc = $crate::_MAX_SIMD!()]
            #[cfg(nightly_simd)]
            #[$crate::macro_apply($crate::__doc_show_devela(nightly_simd))]
            pub fn max_core_simd(&mut self, rhs: Self) {
                $crate::_core_simd_use!($t, $L);
                let a = Simd::from_array(self.0); let b = Simd::from_array(rhs.0);
                self.0 = a.simd_max(b).to_array();
            }
        }
    }}; // %impl_float
    (%float_unary $L:literal for $t:ty, $fn:ident, $what:literal) => { $crate::paste! {
        #[doc = "Replaces each lane with its " $what "."]
        ///
        /// Uses the `_dep_wide` version when available, or else the `_plain` version.
        #[inline]
        pub fn [<$fn _assign>](&mut self) {
            $crate::__lane_dispatch!(no_core_simd: self, [<$fn _assign>]());
        }
        #[doc = "Replaces each lane with its " $what "."]
        ///
        /// Branch-free, so the lanes vectorize.
        #[inline]
        pub const fn [<$fn _assign_plain>](&mut self) {
            // a loop, not punroll!, since the loop vectorizer handles these long bodies
            let mut i = 0;
            while i < $L { self.0[i] = $crate::__LaneMath::<$t>::$fn(self.0[i]); i += 1; }
        }
        $crate::_dep_wide_compile! { for FLOAT_OR_ELSE $t, $L;
            #[doc = "Replaces each lane with its " $what ", using `wide`."]
            #[inline]
            pub fn [<$fn _assign_dep_wide>](&mut self) {
                $crate::_dep_wide_use!($t, $L);
                self.0 = Wide::from(self.0).$fn().into();
            } else {
                self.[<$fn _assign_plain>]();
            }
        }
    }};
    (%impl_float_ops $name:ident : $L:literal for $t:ty) => {
        impl $crate::DivAssign<Self> for $name<$t> {
            fn div_assign(&mut self, rhs: Self) { self.div_assign(rhs) } }
        impl $crate::DivAssign<$t> for $name<$t> {
            fn div_assign(&mut self, rhs: $t) { self.div_scalar_assign(rhs) } }
        $crate::__lane!(%op $name : $t, Div div div_assign div_scalar_assign);
        impl $crate::Neg for $name<$t> {
            type Output = Self;
            fn neg(mut self) -> Self { self.neg_assign(); self }
        }
    };
    // binary operator with lanes and scalars, on either side
    (%op $name:ident : $t:ty, $Op:ident $op:ident $op_as:ident $op_scalar:ident) => {
        impl $crate::$Op for $name<$t> {
            type Output = Self;
            fn $op(mut self, rhs: Self) -> Self { self.$op_as(rhs); self }
        }
        impl $crate::$Op<$t> for $name<$t> {
            type Output = Self;
            fn $op(mut self, rhs: $t) -> Self { self.$op_scalar(rhs); self }
        }
        impl $crate::$Op<$name<$t>> for $t {
            type Output = $name<$t>;
            fn $op(self, rhs: $name<$t>) -> $name<$t> {
                let mut lanes = $name::<$t>::splat(self);
                lanes.$op_as(rhs);
                lanes
            }
        }
    };
    (%impl_glsl $name:ident : $L:literal for $t:ty) => { $crate::paste! {
        /// GLSL scalar semantics, lane by lane.
        ///
        /// `abs`, `floor`, `sin`, `cos`, `exp` and `tanh` run on the whole lane at once,
        /// and so do the functions derived from them (`ceil`, `fract`, `mod`…).
        /// The rest apply the scalar [`GlslFloat`][crate::GlslFloat] function to each lane.
        #[rustfmt::skip]
        impl $crate::GlslFloat for $name<$t> {
            const ZERO: Self = Self([0.0; $L]);
            const ONE: Self = Self([1.0; $L]);
            #[inline] fn from_f32(value: f32) -> Self {
                Self::splat(<$t as $crate::GlslFloat>::from_f32(value))
            }

            #[inline] fn abs(mut self) -> Self { self.abs_assign(); self }
            #[inline] fn sign(self) -> Self { $crate::__lane!(%glsl_each $L, $t, sign(self)) }
            #[inline] fn floor(mut self) -> Self { self.floor_assign(); self }
            #[inline] fn ceil(self) -> Self { -<Self as $crate::GlslFloat>::floor(-self) }
            #[inline] fn trunc(self) -> Self { $crate::__lane!(%glsl_each $L, $t, trunc(self)) }
            #[inline] fn fract(self) -> Self { self - <Self as $crate::GlslFloat>::floor(self) }
            #[inline] fn modulo(self, y: Self) -> Self {
                self - y * <Self as $crate::GlslFloat>::floor(self / y)
            }
            #[inline] fn min(mut self, y: Self) -> Self { $name::<$t>::min(&mut self, y); self }
            #[inline] fn max(mut self, y: Self) -> Self { $name::<$t>::max(&mut self, y); self }
            #[inline] fn step(self, edge: Self) -> Self {
                $crate::__lane!(%glsl_each $L, $t, step(self, edge))
            }

            #[inline] fn sqrt(self) -> Self { $crate::__lane!(%glsl_each $L, $t, sqrt(self)) }
            #[inline] fn pow(self, y: Self) -> Self { $crate::__lane!(%glsl_each $L, $t, pow(self, y)) }
            #[inline] fn exp(mut self) -> Self { self.exp_assign(); self }
            #[inline] fn exp2(self) -> Self { $crate::__lane!(%glsl_each $L, $t, exp2(self)) }
            #[inline] fn log(self) -> Self { $crate::__lane!(%glsl_each $L, $t, log(self)) }
            #[inline] fn log2(self) -> Self { $crate::__lane!(%glsl_each $L, $t, log2(self)) }
            #[inline] fn sin(mut self) -> Self { self.sin_assign(); self }
            #[inline] fn cos(mut self) -> Self { self.cos_assign(); self }
            #[inline] fn tan(self) -> Self { $crate::__lane!(%glsl_each $L, $t, tan(self)) }
            #[inline] fn asin(self) -> Self { $crate::__lane!(%glsl_each $L, $t, asin(self)) }
            #[inline] fn acos(self) -> Self { $crate::__lane!(%glsl_each $L, $t, acos(self)) }
            #[inline] fn atan(self) -> Self { $crate::__lane!(%glsl_each $L, $t, atan(self)) }
            #[inline] fn atan2(self, x: Self) -> Self {
                $crate::__lane!(%glsl_each $L, $t, atan2(self, x))
            }
            #[inline] fn sinh(self) -> Self { $crate::__lane!(%glsl_each $L, $t, sinh(self)) }
            #[inline] fn cosh(self) -> Self { $crate::__lane!(%glsl_each $L, $t, cosh(self)) }
            #[inline] fn tanh(mut self) -> Self { self.tanh_assign(); self }
            #[inline] fn radians(self) -> Self { $crate::__lane!(%glsl_each $L, $t, radians(self)) }
            #[inline] fn degrees(self) -> Self { $crate::__lane!(%glsl_each $L, $t, degrees(self)) }
        }
    }};
    // applies a scalar GlslFloat function to each lane
    // (paste! re-tokenizes `$L`, so that punroll! can match it)
    (%glsl_each $L:literal, $t:ty, $fn:ident($a:ident)) => { $crate::paste! {
        Self($crate::punroll! { $L[] |i| <$t as $crate::GlslFloat>::$fn($a.0[i]) })
    }};
    (%glsl_each $L:literal, $t:ty, $fn:ident($a:ident, $b:ident)) => { $crate::paste! {
        Self($crate::punroll! { $L[] |i| <$t as $crate::GlslFloat>::$fn($a.0[i], $b.0[i]) })
    }};
}
#[doc(hidden)]
pub use __lane· as __lane;
