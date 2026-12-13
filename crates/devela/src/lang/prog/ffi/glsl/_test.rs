// devela::lang::prog::ffi::glsl::_test

#![allow(clippy::float_cmp, reason = "the expected values are exact")]

use crate::{Glsl, GlslFloat, GlslVec2, GlslVec4};
use crate::{g_bvec2, g_dvec2, g_dvec3, g_ivec2, g_swz, g_uvec3, g_vec2, g_vec3, g_vec4};

#[test]
fn scalar_semantics() {
    // fract is floor-based, not trunc-based
    assert_eq![Glsl::fract(-0.25), 0.75];
    assert_eq![Glsl::fract(1.25), 0.25];
    // mod takes the sign of the divisor
    assert_eq![Glsl::modulo(-1.0, 3.0), 2.0];
    assert_eq![Glsl::modulo(1.0, -3.0), -2.0];
    // sign of zero is zero
    assert_eq![Glsl::sign(0.0), 0.0];
    assert_eq![Glsl::sign(-2.5), -1.0];
    assert_eq![Glsl::sign(3.0), 1.0];
    // step(edge, x)
    assert_eq![Glsl::step(0.5, 0.49), 0.0];
    assert_eq![Glsl::step(0.5, 0.5), 1.0];
    // smoothstep endpoints and midpoint
    assert_eq![Glsl::smoothstep(0.0, 1.0, -1.0), 0.0];
    assert_eq![Glsl::smoothstep(0.0, 1.0, 0.5), 0.5];
    assert_eq![Glsl::smoothstep(0.0, 1.0, 2.0), 1.0];
    // mix is exact at both ends
    assert_eq![Glsl::mix(0.1, 0.7, 0.0), 0.1];
    assert_eq![Glsl::mix(0.1, 0.7, 1.0), 0.7];
    // clamp with inverted bounds doesn't panic
    let _ = Glsl::clamp(0.5, 1.0, 0.0);
    assert_eq![Glsl::clamp(2.0, 0.0, 1.0), 1.0];
    // usable in const contexts
    const F: f32 = Glsl::fract(-1.75);
    assert_eq![F, 0.25];
}

#[test]
fn vector_operators() {
    let a = g_vec2::new(1.0, 2.0);
    let b = g_vec2::new(3.0, 4.0);
    assert_eq![a + b, g_vec2::new(4.0, 6.0)];
    assert_eq![b - a, g_vec2::splat(2.0)];
    assert_eq![a * b, g_vec2::new(3.0, 8.0)];
    assert_eq![b / a, g_vec2::new(3.0, 2.0)];
    // scalars on either side
    assert_eq![a * 2.0, g_vec2::new(2.0, 4.0)];
    assert_eq![2.0 * a, g_vec2::new(2.0, 4.0)];
    assert_eq![1.0 - a, g_vec2::new(0.0, -1.0)];
    assert_eq![-a, g_vec2::new(-1.0, -2.0)];
    let mut c = a;
    c += b;
    c *= 0.5;
    c -= 1.0;
    assert_eq![c, g_vec2::new(1.0, 2.0)];
    // conversions
    assert_eq![g_vec3::from(1.0), g_vec3::ONE];
    assert_eq![g_vec3::from([1.0, 2.0, 3.0]).to_array(), [1.0, 2.0, 3.0]];
    assert_eq![g_vec4::ZERO, g_vec4::default()];
}

#[test]
fn vector_builtins() {
    let v = g_vec3::new(-0.25, 1.5, 0.0);
    assert_eq![v.fract(), g_vec3::new(0.75, 0.5, 0.0)];
    assert_eq![v.sign(), g_vec3::new(-1.0, 1.0, 0.0)];
    assert_eq![v.abs(), g_vec3::new(0.25, 1.5, 0.0)];
    assert_eq![v.floor(), g_vec3::new(-1.0, 1.0, 0.0)];
    // scalar and vector arguments, like GLSL overloads
    assert_eq![v.clamp(0.0, 1.0), g_vec3::new(0.0, 1.0, 0.0)];
    assert_eq![v.clamp(g_vec3::ZERO, g_vec3::splat(1.0)), g_vec3::new(0.0, 1.0, 0.0)];
    assert_eq![v.max(0.0), g_vec3::new(0.0, 1.5, 0.0)];
    assert_eq![v.step(0.0), g_vec3::new(0.0, 1.0, 1.0)];
    assert_eq![v.modulo(1.0), g_vec3::new(0.75, 0.5, 0.0)];
    assert_eq![g_vec3::ZERO.mix(g_vec3::ONE, 0.25), g_vec3::splat(0.25)];
    assert_eq![g_vec2::new(-1.0, 2.0).smoothstep(0.0, 1.0), g_vec2::new(0.0, 1.0)];
    // geometric
    let x = g_vec3::new(1.0, 0.0, 0.0);
    let y = g_vec3::new(0.0, 1.0, 0.0);
    assert_eq![x.cross(y), g_vec3::new(0.0, 0.0, 1.0)];
    // (without std, sqrt is approximated)
    assert![(g_vec2::new(3.0, 4.0).length() - 5.0).abs() < 1e-5];
    let n = g_vec2::new(3.0, 4.0).normalize() - g_vec2::new(0.6, 0.8);
    assert![n.abs().dot(g_vec2::ONE) < 1e-5];
    assert_eq![g_vec2::new(1.0, -1.0).reflect(g_vec2::new(0.0, 1.0)), g_vec2::new(1.0, 1.0)];
    assert_eq![x.dot(y), 0.0];
    // sizes
    assert_eq![g_vec2::new(1.0, 2.0).extend(3.0), g_vec3::new(1.0, 2.0, 3.0)];
    assert_eq![g_vec3::new(1.0, 2.0, 3.0).extend(4.0).truncate(), g_vec3::new(1.0, 2.0, 3.0)];
    // doubles share the same semantics
    assert_eq![g_dvec2::new(-0.25, -1.0).fract(), g_dvec2::new(0.75, 0.0)];
    assert_eq![g_dvec3::new(-1.0, 0.0, 2.0).sign(), g_dvec3::new(-1.0, 0.0, 1.0)];
}

#[test]
fn swizzle() {
    let v = g_vec4::new(1.0, 2.0, 3.0, 4.0);
    assert_eq![g_swz!(v; w), 4.0];
    assert_eq![g_swz!(v; y x), g_vec2::new(2.0, 1.0)];
    assert_eq![g_swz!(v; b g r), g_vec3::new(3.0, 2.0, 1.0)];
    assert_eq![g_swz!(v; q p t s), g_vec4::new(4.0, 3.0, 2.0, 1.0)];
    // other scalar types
    assert_eq![g_swz!(g_ivec2 { x: 7, y: 9 }; y y x), crate::g_ivec3 { x: 9, y: 9, z: 7 }];
    let u = g_uvec3 { x: 1, y: 2, z: 3 };
    assert_eq![g_swz!(u; z x), crate::g_uvec2 { x: 3, y: 1 }];
    // the vector expression is evaluated once
    let mut n = 0;
    let s = g_swz!({ n += 1; v }; x x y y);
    assert_eq![(n, s), (1, g_vec4::new(1.0, 1.0, 2.0, 2.0))];
}

#[test]
fn raster_interop() {
    // cell centers, with y flipped
    assert_eq![g_vec2::frag_coord(0, 0, 540), g_vec2::new(0.5, 539.5)];
    assert_eq![g_vec2::frag_coord(959, 539, 540), g_vec2::new(959.5, 0.5)];
    // clamped, scaled and rounded to nearest
    assert_eq![g_vec4::new(-1.0, 0.5, 1.5, f32::NAN).to_unorm8(), [0, 128, 255, 0]];
    assert_eq![g_vec3::new(0.0, 1.0 / 255.0, 0.499 / 255.0).to_unorm8(), [0, 1, 0]];
}

/// A shader written once for any scalar: rings around the center.
fn rings<S: GlslFloat>(frag_coord: GlslVec2<S>, res: GlslVec2<S>) -> GlslVec4<S> {
    let half = S::from_f32(0.5);
    let p = (frag_coord - res * half) / res.y;
    let ring = (p.length() * S::from_f32(8.0)).fract().step(half);
    GlslVec4::new(ring, p.x.abs(), p.y.abs(), S::ONE)
}
#[test]
fn generic_scalars() {
    let single = rings(g_vec2::new(70.0, 40.0), g_vec2::new(100.0, 100.0));
    let double = rings(g_dvec2::new(70.0, 40.0), g_dvec2::new(100.0, 100.0));
    assert_eq![single, g_vec4::new(1.0, 0.2, 0.1, 1.0)];
    assert_eq![double.x, 1.0];
    assert![(double.y - 0.2).abs() < 1e-12 && (double.z - 0.1).abs() < 1e-12];
    // GLSL semantics through the trait, even on a concrete f32
    assert_eq![GlslFloat::fract(-0.25_f32), 0.75];
    assert_eq![GlslFloat::sign(0.0_f32), 0.0];
    // non-float vectors are plain data
    assert_eq![g_bvec2::new(true, false).to_array(), [true, false]];
    assert_eq![g_swz!(g_bvec2::splat(true); x x y), crate::g_bvec3::new(true, true, true)];
}
