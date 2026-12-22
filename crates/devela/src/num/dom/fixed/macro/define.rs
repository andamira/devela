//
//! Defines [`fixed!`].
//

#[doc = crate::_tags!(construction num)]
/// Defines a fixed-point number type over an integer carrier.
#[doc = crate::_doc_meta!{
    location("num/dom/fixed", macro fixed),
}]
/// A value is its carrier scaled by `2^FRAC`: with an `i16` carrier and 8 fraction bits
/// (Q8.8), the carrier `384` is `1.5`. Nothing is compiled until it is generated,
/// and only the operation families requested with `ops(...)`.
///
/// # Syntax
/// ```text
/// [[overflow: POLICY;]]
/// struct Name : (CARRIER, FRAC) impl; ops(FAMILIES);
/// struct Name : <> impl (CARRIER: FRAC, ...); ops(FAMILIES);
/// struct Name : <>;
/// impl   Name : <> (CARRIER: FRAC, ...); ops(FAMILIES);
/// ```
/// - `CARRIER`: `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32` or `u64`.
///   Products and quotients go through the next wider primitive.
/// - `FRAC`: the number of fraction bits, at most the carrier's bits minus 1,
///   or minus 2 if it's signed, so that `ONE` is representable.
/// - A generic shell `Name<T>` has one fraction width per carrier.
///   Its families can be added in several `impl` invocations.
///
/// # Overflow
/// Each fallible operation has a method per policy, with a unique suffix:
/// `_wrapping`, `_saturating`, `_checked` (returns an `Option`) and `_strict` (panics).
/// The method without a suffix, and the operator, follow the policy chosen
/// in the optional header, which defaults to `native`:
/// - `native`: like Rust's integers: `_strict` with debug assertions, else `_wrapping`.
/// - `wrapping`, `saturating`, `strict`.
///
/// # Families
/// - `base`: constants, conversions, arithmetic in every policy, the operators,
///   comparisons, and rounding (`floor`, `ceil`, `round`, `trunc`, `fract`).
///   Products are rounded down, or to the nearest with `mul_round`.
///   Only signed types have `neg`, `abs` and `signum`.
/// - `fmt`: [`Display`][crate::Display], and the const methods `write_to` and `to_str`,
///   which write the exact decimal value, and `write_to_rounded` and `to_str_rounded`,
///   which round it to a number of fractional digits. `Debug` shows the carrier.
///   With `base`, the type can be a carrier of [`fmt_num!`][crate::fmt_num],
///   which adds digit groups, zero padding and sign policies.
/// - `trig`: `sin`, `cos`, `tan`, `exp`, `exp2`, `ln`, `log2`, `pow`, `sqrt`,
///   `sinh`, `cosh`, `tanh`. Tables of 257 entries are built at compile time,
///   read with linear interpolation. Results saturate instead of overflowing.
///   Needs a signed carrier.
/// - `glsl`: implements [`GlslFloat`][crate::GlslFloat], so that shaders written over it
///   run on fixed-point numbers. Needs `base` and `trig`, and the `glsl` feature in `devela`.
///   The inverse trigonometric functions convert through `f32`.
///
/// # Examples
/// ```
/// use devela::fixed;
///
/// fixed! { pub struct Q8_8: (i16, 8) impl; ops(base, trig); }
///
/// const HALF: Q8_8 = Q8_8::from_f32(0.5);
/// let x = Q8_8::from_int(3) * HALF;
/// assert_eq![x, Q8_8::from_f32(1.5)];
/// assert_eq![x.floor(), Q8_8::ONE];
/// assert![(Q8_8::from_f32(1.0).sin().to_f32() - 0.841).abs() < 0.01];
///
/// // overflow
/// assert_eq![Q8_8::MAX.add_saturating(Q8_8::ONE), Q8_8::MAX];
/// assert_eq![Q8_8::MAX.add_checked(Q8_8::ONE), None];
///
/// // unsigned, with one more bit for the integer
/// fixed! { pub struct U8_8: (u16, 8) impl; ops(base); }
/// assert_eq![U8_8::from_int(200) + U8_8::from_f32(0.5), U8_8::from_f32(200.5)];
/// assert_eq![U8_8::ZERO.sub_checked(U8_8::ONE), None];
///
/// // saturating by default, in a generic shell with two carriers
/// fixed! {
///     [overflow: saturating;]
///     pub struct Fix: <> impl (i16: 8, i32: 16); ops(base);
/// }
/// assert_eq![Fix::<i16>::MAX + Fix::<i16>::ONE, Fix::<i16>::MAX];
/// assert_eq![Fix::<i32>::from_f64(2.25).to_f64(), 2.25];
/// ```
/// See [`FixedExample`][crate::FixedExample] for the generated methods.
#[cfg_attr(cargo_primary_package, doc(hidden))]
#[macro_export]
macro_rules! fixed· {
    (
        [overflow: $policy:ident;] $($rest:tt)*
    ) => {
        $crate::__fixed!(%grammar [$policy] $($rest)*);
    };
    (
        $($rest:tt)*
    ) => {
        $crate::__fixed!(%grammar [] $($rest)*);
    };
}
#[doc(inline)]
pub use fixed· as fixed;
