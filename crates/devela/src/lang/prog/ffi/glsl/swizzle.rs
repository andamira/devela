//
//! Defines [`g_swz!`].
//

#[doc = crate::_tags!(construction lang)]
/// Reads a GLSL swizzle: a scalar or vector made from the components of a vector.
#[doc = crate::_doc_meta!{
    location("lang/prog/ffi/glsl", macro g_swz),
}]
///
/// The components follow a semicolon, separated by spaces,
/// using the GLSL letter sets `x y z w`, `r g b a` or `s t p q`.
/// One component returns a scalar, and 2 to 4 return a vector of the same scalar type.
///
/// The vector expression is evaluated once.
/// Unlike GLSL, letter sets can be mixed, and swizzles can't be assigned to.
///
/// Being a macro, it generates only the swizzles that are used,
/// instead of 340 methods per 4-component vector type.
///
/// # Example
/// ```
/// # use devela::{g_swz, g_vec2, g_vec3, g_vec4, g_ivec2};
/// let v = g_vec4::new(1.0, 2.0, 3.0, 4.0);
/// assert_eq![g_swz!(v; y x), g_vec2::new(2.0, 1.0)];
/// assert_eq![g_swz!(v; b g r), g_vec3::new(3.0, 2.0, 1.0)];
/// assert_eq![g_swz!(v; x y y x), g_vec4::new(1.0, 2.0, 2.0, 1.0)];
/// assert_eq![g_swz!(v; q), 4.0];
///
/// let i = g_ivec2 { x: 7, y: 9 };
/// assert_eq![g_swz!(i; y y), g_ivec2 { x: 9, y: 9 }];
/// ```
#[macro_export]
#[cfg_attr(cargo_primary_package, doc(hidden))]
macro_rules! g_swz· {
    ($v:expr; $a:ident) => {{
        let v = $v;
        $crate::__g_swz!(%c v $a)
    }};
    ($v:expr; $a:ident $b:ident) => {{
        let v = $v;
        $crate::GlslVec2::new($crate::__g_swz!(%c v $a), $crate::__g_swz!(%c v $b))
    }};
    ($v:expr; $a:ident $b:ident $c:ident) => {{
        let v = $v;
        $crate::GlslVec3::new(
            $crate::__g_swz!(%c v $a), $crate::__g_swz!(%c v $b), $crate::__g_swz!(%c v $c))
    }};
    ($v:expr; $a:ident $b:ident $c:ident $d:ident) => {{
        let v = $v;
        $crate::GlslVec4::new(
            $crate::__g_swz!(%c v $a), $crate::__g_swz!(%c v $b),
            $crate::__g_swz!(%c v $c), $crate::__g_swz!(%c v $d))
    }};
}
#[doc(inline)]
pub use g_swz· as g_swz;

// Private arms of `g_swz!`.
#[doc(hidden)]
#[macro_export]
#[rustfmt::skip]
macro_rules! __g_swz· {
    // component selection
    (%c $v:ident x) => { $v.x }; (%c $v:ident r) => { $v.x }; (%c $v:ident s) => { $v.x };
    (%c $v:ident y) => { $v.y }; (%c $v:ident g) => { $v.y }; (%c $v:ident t) => { $v.y };
    (%c $v:ident z) => { $v.z }; (%c $v:ident b) => { $v.z }; (%c $v:ident p) => { $v.z };
    (%c $v:ident w) => { $v.w }; (%c $v:ident a) => { $v.w }; (%c $v:ident q) => { $v.w };
}
#[doc(hidden)]
pub use __g_swz· as __g_swz;
