use super::lane;

lane! {
    #[doc = "doc"] #[derive(Copy, Debug, Clone)]
    pub struct TestLane4 pub lanes(4);
    signed(i32);
    float(f32);
}

#[test]
fn prim() {
    let mut i1 = TestLane4::<i32>::splat(10);
    let i2 = TestLane4::<i32>::splat(20);
    i1.add_assign(i2);
    assert_eq![i1.0, [30, 30, 30, 30]];

    let mut f1 = TestLane4::<f32>::splat(10.);
    let f2 = TestLane4::<f32>::splat(5.);
    f1.add_assign(f2);
    assert_eq![f1.0, [15., 15., 15., 15.]];
}

#[test]
#[cfg(nightly_simd)]
fn simd_portable() {
    let mut i1 = TestLane4::<i32>::splat(10);
    let i2 = TestLane4::<i32>::splat(20);
    i1.add_assign_core_simd(i2);
    assert_eq![i1.0, [30, 30, 30, 30]];

    let mut f1 = TestLane4::<f32>::splat(10.);
    let f2 = TestLane4::<f32>::splat(5.);
    f1.div_assign_core_simd(f2);
    assert_eq![f1.0, [2., 2., 2., 2.]];
}

mod dep_wipe {
    use super::{TestLane4, lane};

    /* implement the full subset supported by `dep_wide` */
    lane! {
        pub struct TestLane2 pub lanes(2);
        unsigned(u64);
        signed(i64);
        float(f64);
    }
    // add implementations to the definition above
    lane! {
        impl TestLane4 lanes(4);
        unsigned(u8, u16, u32, u64);
        signed(i8, i16, i64);
        float(f64);
    }
    lane! {
        pub struct TestLane8 pub lanes(8);
        unsigned(u16, u32, u64);
        signed(i16, i32, i64);
        float(f32, f64);
    }
    lane! {
        pub struct TestLane16 pub lanes(16);
        unsigned(u8, u16, u32);
        signed(i8, i16, i32);
        float(f32);
    }
    lane! {
        pub struct TestLane32 pub lanes(32);
        unsigned(u8, u16);
        signed(i8, i16);
    }

    #[test]
    #[cfg(feature = "dep_wide")]
    // TODO: test systematically
    fn dep_wide() {
        /* 4 */

        let mut i1 = TestLane4::<i32>::splat(10);
        let i2 = TestLane4::<i32>::splat(20);
        i1.add_assign_dep_wide(i2);
        assert_eq![i1.0, [30, 30, 30, 30]];

        /* 32 */

        // let mut i1 = TestLane32::<u16>::splat(10);
        // let i2 = TestLane32::<u16>::splat(20);
        // i1.add_assign_dep_wide(i2);
    }
}

#[test]
#[allow(clippy::float_cmp, reason = "exact results")]
fn float_operators() {
    let a = TestLane4([1.0_f32, 2.0, 3.0, 4.0]);
    let b = TestLane4::<f32>::splat(2.0);
    assert_eq![(a + b).0, [3.0, 4.0, 5.0, 6.0]];
    assert_eq![(a - b).0, [-1.0, 0.0, 1.0, 2.0]];
    assert_eq![(a * 2.0).0, [2.0, 4.0, 6.0, 8.0]];
    assert_eq![(12.0 / a).0, [12.0, 6.0, 4.0, 3.0]];
    assert_eq![(1.0 - a).0, [0.0, -1.0, -2.0, -3.0]];
    assert_eq![(-a).0, [-1.0, -2.0, -3.0, -4.0]];
    let mut c = a;
    c += 1.0;
    c *= b;
    assert_eq![c.0, [4.0, 6.0, 8.0, 10.0]];
}

#[test]
fn float_math() {
    lane!(auto TestLane8 lanes(8); float(f32, f64););
    fn check<const N: usize>(name: &str, got: [f64; N], want: impl Fn(usize) -> f64, tol: f64) {
        for (i, g) in got.iter().enumerate() {
            let w = want(i);
            let err = (g - w).abs() / w.abs().max(1.0);
            assert!(err <= tol, "{name}[{i}]: {g} vs {w}");
        }
    }
    let x32 = |i: usize| -7.3_f32 + i as f32 * 1.9;
    let x64 = |i: usize| -7.3_f64 + i as f64 * 1.9;
    let mut a = TestLane8(core::array::from_fn(x32));
    let mut d = TestLane8(core::array::from_fn(x64));
    let (eps32, eps64) = (4.0 * f32::EPSILON as f64, 4.0 * f64::EPSILON);
    macro_rules! test { ($($fn:ident)+) => { $( crate::paste! {
        let (mut p, mut q) = (a, d);
        p.[<$fn _assign_plain>]();
        q.[<$fn _assign_plain>]();
        check(stringify!($fn), p.0.map(f64::from), |i| (x32(i) as f64).$fn(), eps32);
        check(stringify!($fn), q.0, |i| x64(i).$fn(), eps64);
        let (mut r, mut s) = (a, d);
        r.[<$fn _assign>]();
        s.[<$fn _assign>]();
        check(stringify!($fn), r.0.map(f64::from), |i| (x32(i) as f64).$fn(), eps32);
        check(stringify!($fn), s.0, |i| x64(i).$fn(), eps64);
    })+ }}
    test![abs floor sin cos exp tanh];
    // const
    const SIN: TestLane8<f32> = {
        let mut a = TestLane8([0.5_f32; 8]);
        a.sin_assign_plain();
        a
    };
    assert!((SIN.0[0] - 0.5_f32.sin()).abs() <= f32::EPSILON);
    a.exp_assign_plain();
    d.exp_assign_plain();
}

#[test]
#[cfg(feature = "glsl")]
fn glsl_lanes() {
    use crate::{GlslFloat, GlslVec2};
    lane!(auto GlslLane4 lanes(4); float(f32, f64););
    lane![impl GlslLane4 lanes(4); glsl(f32, f64);];

    fn shade<S: GlslFloat>(p: GlslVec2<S>, t: S) -> S {
        let f = S::from_f32;
        let d = p.length() * f(6.0) - t;
        let rings = d.sin().abs().smoothstep(f(0.2), f(0.8));
        let bands = (d.modulo(f(1.5)) + d.fract() + d.ceil()).tanh() * d.cos().step(S::ZERO);
        rings.mix(bands, (-d * d).exp()).clamp(S::ZERO, f(0.75)) + p.x.atan2(p.y) * f(1e-3)
    }
    let xs = [-1.3_f32, -0.2, 0.45, 2.1];
    let ys = [0.7_f32, -0.9, 0.0, 1.6];
    let lanes = shade(GlslVec2::new(GlslLane4(xs), GlslLane4(ys)), GlslLane4::<f32>::splat(0.4));
    let wide = shade(
        GlslVec2::new(GlslLane4(xs.map(f64::from)), GlslLane4(ys.map(f64::from))),
        GlslLane4::<f64>::splat(0.4),
    );
    for i in 0..4 {
        let scalar = shade(GlslVec2::new(xs[i], ys[i]), 0.4);
        assert!((lanes.0[i] - scalar).abs() <= 1e-5, "{i}: {} vs {scalar}", lanes.0[i]);
        assert!((wide.0[i] - scalar as f64).abs() <= 1e-5, "{i}: {} vs {scalar}", wide.0[i]);
    }
}

#[test]
fn rem_and_sum() {
    let mut a = TestLane4([10_i32, 11, 12, 13]);
    a.rem_assign(TestLane4::<i32>::splat(3));
    assert_eq![a.0, [1, 2, 0, 1]];
    a %= TestLane4::<i32>::splat(2);
    assert_eq![a.0, [1, 0, 0, 1]];
    assert_eq![a.sum(), 2];
}
