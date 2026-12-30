//
//! <a href="https://es.wikipedia.org/wiki/GLSL"><abbr title="OpenGL Shading Language">
//! GLSL</abbr></a> interfacing.
//!
//! - <https://www.khronos.org/opengl/wiki/Data_Type_(GLSL)>
//! - <https://registry.khronos.org/OpenGL/specs/es/3.0/GLSL_ES_Specification_3.00.pdf>
//!
//! Matrices are column-major order, and they implement a few methods for correctly indexing.
//!
//! Vectors are generic over their scalar, with aliases for the GLSL vector types.
//! Vectors of a [`GlslFloat`][crate::GlslFloat] scalar implement GLSL's component-wise
//! operators and built-in functions, with GLSL semantics where they differ from Rust's
//! (`fract`, `mod`, `sign`, `clamp`), so the same shader code runs on any such scalar.
//! The scalar functions for `f32` are in the [`Glsl`][crate::Glsl] namespace,
//! and swizzles are read with [`g_swz!`][crate::g_swz].
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod impls; // impl GlslVec*
    mod scalar; // Glsl, GlslFloat
    // mod shaders; // WIP
    mod swizzle; // g_swz!
    mod types; // GlslVec*, g_*
}
crate::mods_out! { // _mods, _hidden
    _mods {
        pub use super::{
            scalar::{Glsl, GlslFloat},
            // shaders::*,
            swizzle::g_swz,
            types::*,
        };
    }
    _hidden {
        #[doc(hidden)]
        pub use super::swizzle::__g_swz;
    }
}
