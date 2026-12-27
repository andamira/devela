//
//! Policy, conversion and table accuracy tests, and a shader against `f32`.

#![allow(clippy::float_cmp, reason = "exact fixed-point results")]

use crate::fixed;

fixed! { struct Q8: (i16, 8) impl; ops(base, trig); }
fixed! { [overflow: saturating;] struct Q8Sat: (i16, 8) impl; ops(base); }
fixed! { [overflow: wrapping;] struct Q8Wrap: (i16, 8) impl; ops(base); }
fixed! { struct Family: <> impl (i8: 4, i32: 16, i64: 32); ops(base, trig); }
fixed! { struct Late: <>; }
fixed! { impl Late: <> (i16: 12); ops(base); }
fixed! { impl Late: <> (i16: 12); ops(trig); }

type Q16 = Family<i32>;
type Q32 = Family<i64>;
type Q4 = Family<i8>;

const C_HALF: Q8 = Q8::from_f32(0.5);
const _: () = assert![C_HALF.to_bits() == 128];
const _: () = assert![Q8::from_f32(-1.25).floor().to_bits() == -512];
const _: () = assert![Q8::from_f32(1.5).mul(Q8::from_f32(-2.0)).to_bits() == -768];
const _: () = assert![Q8::ONE.sin().to_bits() == Q8::from_f32(0.841_47).to_bits()];

#[test]
fn conversions_and_rounding() {
    assert_eq![Q8::from_int(3).to_bits(), 768];
    assert_eq![Q8::from_f32(-2.75).to_int(), -3];
    assert_eq![Q8::from_f32(-2.75).trunc(), Q8::from_int(-2)];
    assert_eq![Q8::from_f32(-2.75).ceil(), Q8::from_int(-2)];
    assert_eq![Q8::from_f32(-2.75).fract(), Q8::from_f32(0.25)];
    assert_eq![Q8::from_f32(2.5).round(), Q8::from_int(3)];
    assert_eq![Q8::from_f32(-2.5).round(), Q8::from_int(-2)];
    assert_eq![Q8::from_f32(1e9), Q8::MAX];
    assert_eq![Q8::from_f32(f32::NAN), Q8::ZERO];
    assert_eq![Q16::from_f64(-3.125).to_f64(), -3.125];
    assert_eq![Q32::from_f64(1e-9).to_bits(), 4]; // 1e-9 · 2^32 ≈ 4.29
    assert_eq![Q4::from_f32(1.5).to_bits(), 24];
}

#[test]
fn overflow_policies() {
    let (max, eps, two) = (Q8::MAX, Q8::EPSILON, Q8::from_int(2));
    assert_eq![max.add_wrapping(eps), Q8::MIN];
    assert_eq![max.add_saturating(eps), max];
    assert_eq![max.add_checked(eps), None];
    assert_eq![max.mul_saturating(two), max];
    assert_eq![max.mul_wrapping(two), Q8::from_bits(-2)];
    assert_eq![Q8::MIN.neg_saturating(), max];
    assert_eq![Q8::MIN.abs_checked(), None];
    assert_eq![Q8::ONE.div_checked(Q8::ZERO), None];
    assert_eq![Q8::ONE.div_saturating(Q8::ZERO), max];
    assert_eq![(-Q8::ONE).div_saturating(Q8::ZERO), Q8::MIN];
    assert_eq![Q8::from_int_saturating(200), max];
    // default policies
    assert_eq![Q8Sat::MAX + Q8Sat::ONE, Q8Sat::MAX];
    assert_eq![Q8Sat::MIN * Q8Sat::from_int(2), Q8Sat::MIN];
    assert_eq![Q8Wrap::MAX + Q8Wrap::EPSILON, Q8Wrap::MIN];
}

#[test]
#[should_panic(expected = "attempt to add with overflow")]
fn overflow_strict() {
    let _ = Q8::MAX.add_strict(Q8::EPSILON);
}

#[test]
#[cfg_attr(not(debug_assertions), ignore = "native only panics with debug assertions")]
#[should_panic(expected = "attempt to multiply with overflow")]
fn overflow_native() {
    let _ = Q8::MAX * Q8::from_int(2);
}

#[test]
fn arithmetic() {
    let (a, b) = (Q16::from_f64(3.75), Q16::from_f64(-1.5));
    assert_eq![(a + b).to_f64(), 2.25];
    assert_eq![(a - b).to_f64(), 5.25];
    assert_eq![(a * b).to_f64(), -5.625];
    assert_eq![(a / b).to_f64(), -2.5];
    assert_eq![(-a).to_f64(), -3.75];
    assert_eq![b.abs().to_f64(), 1.5];
    assert_eq![a.min(b), b];
    assert_eq![b.clamp(Q16::ZERO, Q16::ONE), Q16::ZERO];
    assert![b < a];
    let mut c = a;
    c *= Q16::from_int(2);
    c -= Q16::ONE;
    assert_eq![c.to_f64(), 6.5];
}

fixed! { impl Family: <> (i8: 4, i32: 16, i64: 32); ops(fmt); }
fixed! { struct Q8Fmt: (i16, 8) impl; ops(base, fmt); }
fixed! { struct Q12Fmt: (i16, 12) impl; ops(base, fmt); }
fixed! { struct Q0Fmt: (i8, 0) impl; ops(base, fmt); }
fixed! { struct Q62Fmt: (i64, 62) impl; ops(base, fmt); }

#[test]
fn fmt_const() {
    const TEXT: ([u8; 8], usize) = {
        let mut buf = [0; 8];
        let Ok(len) = Q8Fmt::from_f32(-2.75).write_to(&mut buf) else { panic!() };
        (buf, len)
    };
    assert_eq![&TEXT.0[..TEXT.1], b"-2.75"];

    let mut buf = [b'!'; Q8Fmt::MAX_LEN];
    let x = Q8Fmt::from_f32(9.996);
    assert_eq![x.to_str(&mut buf), Ok("9.99609375")];
    assert_eq![x.to_str_rounded(&mut buf, 3), Ok("9.996")];
    assert_eq![x.to_str_rounded(&mut buf, 2), Ok("10.00")];
    assert_eq![Q8Fmt::from_f32(1.05).to_str_rounded(&mut buf, 2), Ok("1.05")];
    assert_eq![Q8Fmt::from_int(100).to_str(&mut buf), Ok("100")];

    // too short: the required length, and nothing written
    let mut short = [b'!'; 4];
    assert_eq![x.write_to_rounded(&mut short, 2), Err(5)];
    assert_eq![x.write_to(&mut []), Err(10)];
    assert_eq![short, [b'!'; 4]];
}

#[test]
fn fmt_max_len() {
    macro_rules! check { ($($T:ty),+) => { $(
        let mut buf = [0; <$T>::MAX_LEN];
        let longest = <$T>::from_bits(<$T>::MIN.to_bits() + 1); // needs every digit
        assert_eq![longest.write_to(&mut buf), Ok(<$T>::MAX_LEN)];
        assert![<$T>::MIN.write_to_rounded(&mut buf, <$T>::FRAC_BITS as u16).is_ok()];
        assert![<$T>::MAX.write_to_rounded(&mut buf, 0).is_ok()];
    )+ }}
    check!(Q4, Q8Fmt, Q12Fmt, Q16, Q32, Q62Fmt);
    assert_eq![Q0Fmt::MIN.to_str(&mut [0; Q0Fmt::MAX_LEN]), Ok("-128")];
    assert_eq![
        Q62Fmt::from_bits(1).to_str(&mut [0; Q62Fmt::MAX_LEN]),
        Ok("0.00000000000000000021684043449710088680149056017398834228515625")
    ];
}

/// Every value here is exact in `f64`, which formats with the same rounding.
#[test]
#[cfg(feature = "alloc")]
fn fmt_matches_f64() {
    use crate::format;

    macro_rules! check {
        ($T:ty, $bits:expr) => {
            for bits in $bits {
                let x = <$T>::from_bits(bits);
                let f = x.to_f64();
                assert_eq![format!("{x}"), format!("{f}")];
                for p in 0..=<$T>::FRAC_BITS as usize {
                    assert_eq![format!("{x:.p$}"), format!("{f:.p$}"), "{bits} .{p}"];
                }
            }
        };
    }
    // under miri both steps still reach the two ends of their type
    let (step_8, step) = if cfg!(miri) { (15, 13_107) } else { (1, 7) };
    check!(Q4, (i8::MIN..=i8::MAX).step_by(step_8));
    check!(Q0Fmt, (i8::MIN..=i8::MAX).step_by(step_8));
    check!(Q8Fmt, (i16::MIN..=i16::MAX).step_by(step));
    check!(Q12Fmt, (i16::MIN..=i16::MAX).step_by(step));

    macro_rules! flags { ($($fmt:literal),+) => { $(
        for x in [0.0, 2.75, -2.75, -0.25, 99.996].map(Q8Fmt::from_f32) {
            assert_eq![format!($fmt, x), format!($fmt, x.to_f64()), "{}", $fmt];
        }
    )+ }}
    flags!("{:+}", "{:12}", "{:<12}|", "{:^13}|", "{:*^13.0}|", "{:012}", "{:+012.0}");
    flags!("{:_>+20.1}", "{:020.0}", "{:<020.1}", "{:2}");
    // no digits past the fraction bits
    assert_eq![format!("{:.12}", Q8Fmt::from_f32(2.75)), "2.75000000"];
    assert_eq![format!("{:.2}", Q0Fmt::from_int(-7)), "-7"];
    assert_eq![format!("{:05}", Q0Fmt::from_int(-7)), "-0007"];
}

#[test]
fn mul_round() {
    let (eps, half) = (Q8::EPSILON, Q8::from_f32(0.5));
    assert_eq![eps * half, Q8::ZERO];
    assert_eq![eps.mul_round(half), eps]; // ties go up
    assert_eq![eps.neg() * half, eps.neg()];
    assert_eq![eps.neg().mul_round(half), Q8::ZERO];
    assert_eq![Q8::MIN.mul_round_saturating(Q8::MIN), Q8::MAX];
    assert_eq![Q8::MIN.mul_round_checked(Q8::MIN), None];
    assert_eq![Q0Fmt::from_int(3).mul_round(Q0Fmt::from_int(-5)), Q0Fmt::from_int(-15)];

    // the same as rounding the exact product, for every pair of a small type
    // (under miri a sample, with both ends, and different steps to vary the low bits)
    let (step_a, step_b) = if cfg!(miri) { (17, 15) } else { (1, 1) };
    let all = |step| (i8::MIN..=i8::MAX).step_by(step);
    for (a, b) in all(step_a).flat_map(|a| all(step_b).map(move |b| (a, b))) {
        let exact = (a as f64 * b as f64 / 16.0 + 0.5).floor() as i32;
        let got = Q4::from_bits(a).mul_round_checked(Q4::from_bits(b));
        assert_eq![got.map(Q4::to_bits), i8::try_from(exact).ok(), "{a} * {b}"];
    }
}

/// Largest absolute error of `f` against `g` over `[lo, hi]`.
fn max_err(lo: f64, hi: f64, f: impl Fn(f64) -> f64, g: impl Fn(f64) -> f64) -> f64 {
    // under miri, a subset of the same points, with both ends
    (0..=4000)
        .step_by(if cfg!(miri) { 80 } else { 1 })
        .map(|i| lo + (hi - lo) * i as f64 / 4000.0)
        .map(|x| (f(x) - g(x)).abs())
        .fold(0.0, f64::max)
}

#[test]
fn transcendental_accuracy() {
    macro_rules! check {
        ($T:ty, $tol:expr) => {{
            let t = |x: f64| <$T>::from_f64(x);
            let tol: f64 = $tol;
            let e = max_err(-20.0, 20.0, |x| t(x).sin().to_f64(), |x| t(x).to_f64().sin());
            assert![e < tol, "{} sin {e}", stringify!($T)];
            let e = max_err(-20.0, 20.0, |x| t(x).cos().to_f64(), |x| t(x).to_f64().cos());
            assert![e < tol, "{} cos {e}", stringify!($T)];
            let e = max_err(-6.0, 3.0, |x| t(x).exp().to_f64(), |x| t(x).to_f64().exp());
            assert![e < tol * 20.0, "{} exp {e}", stringify!($T)];
            let e = max_err(-6.0, 4.0, |x| t(x).exp2().to_f64(), |x| t(x).to_f64().exp2());
            assert![e < tol * 16.0, "{} exp2 {e}", stringify!($T)];
            let e = max_err(0.05, 100.0, |x| t(x).log2().to_f64(), |x| t(x).to_f64().log2());
            assert![e < tol, "{} log2 {e}", stringify!($T)];
            let e = max_err(0.05, 100.0, |x| t(x).ln().to_f64(), |x| t(x).to_f64().ln());
            assert![e < tol, "{} ln {e}", stringify!($T)];
            let e = max_err(0.0, 100.0, |x| t(x).sqrt().to_f64(), |x| t(x).to_f64().sqrt());
            assert![e < tol, "{} sqrt {e}", stringify!($T)];
            let e = max_err(-10.0, 10.0, |x| t(x).tanh().to_f64(), |x| t(x).to_f64().tanh());
            assert![e < tol, "{} tanh {e}", stringify!($T)];
            let e = max_err(0.1, 4.0, |x| t(x).pow(t(1.5)).to_f64(), |x| t(x).to_f64().powf(1.5));
            assert![e < tol * 16.0, "{} pow {e}", stringify!($T)];
            let e =
                max_err(-180.0, 180.0, |x| t(x).radians().to_f64(), |x| t(x).to_f64().to_radians());
            assert![e < tol, "{} radians {e}", stringify!($T)];
        }};
    }
    check!(Q8, 3.0 / 256.0); // a few units in the last place
    check!(Q16, 2e-4); // limited by the 256 table intervals
    check!(Q32, 2e-4);
    assert_eq![Q8::from_int(-1).sqrt(), Q8::ZERO];
    assert_eq![Q8::ZERO.log2(), Q8::MIN];
    assert_eq![Q8::from_int(100).exp(), Q8::MAX];
    assert_eq![Q8::from_int(-100).exp(), Q8::ZERO];
    assert_eq![Late::<i16>::from_f32(1.0).tanh().to_f32(), 0.761_474_6]; // Q4.12
    assert![(Q4::from_f32(1.0).sin().to_f32() - 0.84).abs() < 0.07]; // Q4.4
}

#[cfg(feature = "glsl")]
fixed! { impl Family: <> (i32: 16); ops(glsl); }
#[cfg(feature = "glsl")]
fixed! { struct GQ8: (i16, 8) impl; ops(base, trig, glsl); }

#[test]
#[cfg(feature = "glsl")]
fn glsl_shader() {
    use crate::{GlslFloat, GlslVec2};

    fn shade<S: GlslFloat>(p: GlslVec2<S>, t: S) -> S {
        let f = S::from_f32;
        let d = p.length() * f(3.0) - t;
        let rings = d.sin().abs().smoothstep(f(0.2), f(0.8));
        let glow = (-(d * d) * f(0.5)).exp() + d.cos().tanh() * f(0.25);
        rings.mix(glow, p.x.step(f(0.1))).clamp(S::ZERO, S::ONE)
    }
    for (x, y) in [(-1.3, 0.7), (-0.2, -0.9), (0.45, 0.0), (1.1, 1.6), (0.05, 0.3)] {
        let want = shade(GlslVec2::new(x, y), 0.4_f32);
        let q16 = shade(GlslVec2::new(Q16::from_f32(x), Q16::from_f32(y)), Q16::from_f32(0.4));
        let q8 = shade(GlslVec2::new(GQ8::from_f32(x), GQ8::from_f32(y)), GQ8::from_f32(0.4));
        assert![
            (q16.to_f32() - want).abs() < 2e-3,
            "Q16.16 at {x},{y}: {} vs {want}",
            q16.to_f32()
        ];
        assert![(q8.to_f32() - want).abs() < 0.06, "Q8.8 at {x},{y}: {} vs {want}", q8.to_f32()];
    }
}

/* unsigned carriers */

fixed! { struct U8: (u16, 8) impl; ops(base, fmt); }
fixed! { struct Unsigned: <> impl (u8: 4, u32: 31, u64: 63); ops(base, fmt); }
fixed! { impl Late: <> (u16: 12); ops(base, fmt); } // next to a signed one

#[test]
fn unsigned_arithmetic() {
    let (max, eps, two) = (U8::MAX, U8::EPSILON, U8::from_int(2));
    assert_eq![U8::from_f32(200.5).to_bits(), 200 * 256 + 128];
    assert_eq![U8::from_f32(-3.0), U8::ZERO];
    assert_eq![U8::from_f32(f32::NAN), U8::ZERO];
    assert_eq![U8::from_int_checked(255), Some(U8::from_bits(0xFF00))];
    assert_eq![U8::from_int_checked(256), None];
    assert_eq![max.mul_checked(U8::ONE), Some(max)];
    assert_eq![max.mul_saturating(max), max];
    assert_eq![max.mul_round_saturating(max), max];
    assert_eq![eps.mul_round(U8::from_f32(0.5)), eps];
    assert_eq![max.div_checked(U8::ONE), Some(max)];
    assert_eq![U8::ONE / two, U8::from_f32(0.5)];
    assert_eq![U8::ONE.div_saturating(U8::ZERO), max];
    assert_eq![U8::ZERO.div_saturating(U8::ZERO), U8::ZERO];
    // below zero
    assert_eq![U8::ONE.sub_checked(two), None];
    assert_eq![U8::ONE.sub_saturating(two), U8::ZERO];
    assert_eq![U8::ZERO.sub_wrapping(eps), max];
    assert![!max.is_negative()];
    // rounding
    assert_eq![U8::from_f32(200.75).trunc(), U8::from_int(200)];
    assert_eq![U8::from_f32(200.75).fract(), U8::from_f32(0.75)];
    assert_eq![U8::from_f32(200.5).round(), U8::from_int(201)];
    // the most fraction bits
    type U31 = Unsigned<u32>;
    type U63 = Unsigned<u64>;
    assert_eq![U63::ONE.to_bits(), 1 << 63];
    assert_eq![U63::MAX.mul_checked(U63::MAX), None];
    assert_eq![U31::ONE.div_checked(U31::ONE), Some(U31::ONE)];
}

#[test]
#[cfg_attr(not(debug_assertions), ignore = "native only panics with debug assertions")]
#[should_panic(expected = "attempt to subtract with overflow")]
fn unsigned_native() {
    let _ = U8::ZERO - U8::EPSILON;
}

#[test]
fn unsigned_products() {
    // the same as the exact results, for every pair of a small type
    type U4 = Unsigned<u8>;
    let (step_a, step_b) = if cfg!(miri) { (17, 15) } else { (1, 1) };
    let all = |step| (0..=255u8).step_by(step);
    for (a, b) in all(step_a).flat_map(|a| all(step_b).map(move |b| (a, b))) {
        let (x, y, wide) = (U4::from_bits(a), U4::from_bits(b), a as u32 * b as u32);
        let get = |v: Option<U4>| v.map(U4::to_bits);
        assert_eq![get(x.mul_checked(y)), u8::try_from(wide >> 4).ok()];
        assert_eq![get(x.mul_round_checked(y)), u8::try_from((wide + 8) >> 4).ok()];
        let quot = ((a as u32) << 4).checked_div(b as u32);
        assert_eq![get(x.div_checked(y)), quot.and_then(|q| u8::try_from(q).ok())];
    }
}

#[test]
fn unsigned_fmt() {
    macro_rules! check { ($($T:ty),+) => { $(
        let mut buf = [0; <$T>::MAX_LEN];
        assert_eq![<$T>::MAX.write_to(&mut buf), Ok(<$T>::MAX_LEN)];
        assert![<$T>::MAX.write_to_rounded(&mut buf, 0).is_ok()];
    )+ }}
    check!(U8, Late<u16>, Unsigned<u8>, Unsigned<u32>, Unsigned<u64>);
    assert_eq![U8::MAX.to_str(&mut [0; U8::MAX_LEN]), Ok("255.99609375")];
    assert_eq![U8::MAX.to_str_rounded(&mut [0; 8], 2), Ok("256.00")];
}
#[test]
#[cfg(feature = "alloc")]
fn unsigned_fmt_matches_f64() {
    use crate::format;
    for bits in (0..=u16::MAX).step_by(if cfg!(miri) { 13_107 } else { 7 }) {
        let x = U8::from_bits(bits);
        let f = x.to_f64();
        assert_eq![format!("{x} {x:+012}"), format!("{f} {f:+012}")];
        for p in 0..=8 {
            assert_eq![format!("{x:.p$}"), format!("{f:.p$}"), "{bits} .{p}"];
        }
    }
}

#[test]
fn division_by_bytes() {
    fixed! { struct Q3_13: (i16, 13) impl; ops(base); }
    fixed! { struct UQ1_15: (u16, 15) impl; ops(base); }
    fixed! { struct UQ16: (u32, 16) impl; ops(base); }
    // mixes the bits of a counter
    let mix = |i: u64| i.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(23);
    macro_rules! check {
        ($T:ty, $C:ty; $($edge:expr),+) => {{
            let edges = [$($edge as $C),+];
            let mixed = if cfg!(miri) { 40 } else { 500 };
            let pairs = (0..mixed).map(|i| (mix(i) as $C, (mix(i + 7777) >> (i % 40)) as $C))
                .chain(edges.iter().flat_map(|a| edges.iter().map(move |b| (*a, *b))));
            for (a, b) in pairs.filter(|p| p.1 != 0) {
                let (a, b) = (<$T>::from_bits(a), <$T>::from_bits(b));
                assert_eq![a.div_wide_by_bytes(b), a.div_wide(b), "{a:?} / {b:?}"];
            }
        }};
    }
    check![Q8, i16; i16::MIN, -1, 0, 1, 255, 256, i16::MAX];
    check![Q3_13, i16; i16::MIN, -1, 0, 1, 255, 256, i16::MAX];
    check![UQ1_15, u16; 0, 1, 0x7FFF, 0x8000, 0x8001, u16::MAX];
    check![Q16, i32; i32::MIN, -1, 0, 1, 65536, i32::MAX];
    check![UQ16, u32; 0, 1, 0x7FFF_FFFF, 0x8000_0000_u32, u32::MAX];
    check![Q32, i64; i64::MIN, -1, 0, 1, 1_i64 << 32, i64::MAX];
}

#[test]
fn narrow_sine() {
    fixed! { struct Q11_5: (i16, 5) impl; ops(base, trig); }
    for bits in (i16::MIN..=i16::MAX).step_by(if cfg!(miri) { 997 } else { 1 }) {
        let (a, b) = (Q8::from_bits(bits), Q11_5::from_bits(bits));
        assert![(a.sin().to_f64() - a.to_f64().sin()).abs() < 2.0 / 256.0];
        assert![(a.cos().to_f64() - a.to_f64().cos()).abs() < 2.0 / 256.0];
        assert![(b.sin().to_f64() - b.to_f64().sin()).abs() < 2.0 / 32.0, "{b:?}"];
    }
}

#[test]
fn narrow_roots_and_logarithms() {
    fixed! { struct Q3_13: (i16, 13) impl; ops(base, trig); }
    let step = if cfg!(miri) { 997 } else { 1 };
    for bits in (1..=i16::MAX).step_by(step) {
        let (a, b) = (Q8::from_bits(bits), Q3_13::from_bits(bits));
        let (wide_a, wide_b) = (i32::from(bits) << 8, i32::from(bits) << 13);
        assert_eq![Q8::sqrt_by_digits(wide_a), wide_a.isqrt()];
        assert_eq![Q3_13::sqrt_by_digits(wide_b), wide_b.isqrt()];
        assert_eq![a.log2_wide(), a.log2_wide_narrow()];
        assert_eq![b.log2_wide(), b.log2_wide_narrow()];
    }
    for bits in (0..1000).map(|i| i32::MAX - i * 2_147_483).chain(1..100) {
        let wide = i64::from(bits) << 16;
        assert_eq![Q16::sqrt_by_digits(wide), wide.isqrt()];
        let wide = i128::from(bits) << 63;
        assert_eq![Q32::sqrt_by_digits(wide), wide.isqrt()];
    }
}

#[test]
fn narrow_exponential_and_quotient() {
    fixed! { struct Q11_5: (i16, 5) impl; ops(base, trig); }
    let step = if cfg!(miri) { 997 } else { 1 };
    for x in (-70_000..70_000_i32).step_by(step) {
        assert_eq![Q8::exp2_narrow(x), Q8::exp2_wide(x), "{x}"];
        assert_eq![Q11_5::exp2_narrow(x), Q11_5::exp2_wide(x), "{x}"];
        let product = x * 23_637;
        assert_eq![crate::__FixedMath::shr_product(product, 14), product >> 14];
        assert_eq![crate::__FixedMath::shr_product(product, 9), product >> 9];
    }
    for a in (i16::MIN..=i16::MAX).step_by(step * 7) {
        for b in [i16::MIN, -32_767, -300, -256, -1, 1, 2, 255, 256, 257, 4_001, i16::MAX] {
            let (a, b) = (Q8::from_bits(a), Q8::from_bits(b));
            assert_eq![a.div_wrapping_q8_8(b), Q8::narrow_wrapping(a.div_wide(b)), "{a:?} / {b:?}"];
        }
    }
}
