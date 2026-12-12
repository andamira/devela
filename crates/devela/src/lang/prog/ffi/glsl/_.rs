//
//! <a href="https://es.wikipedia.org/wiki/GLSL"><abbr title="OpenGL Shading Language">
//! GLSL</abbr></a> interfacing.
//!
//! - <https://www.khronos.org/opengl/wiki/Data_Type_(GLSL)>
//! - <https://registry.khronos.org/OpenGL/specs/es/3.0/GLSL_ES_Specification_3.00.pdf>
//!
//! Matrices are column-major order, and they implement a few methods for correctly indexing.
//!
//! Float vectors implement GLSL's component-wise operators and built-in functions,
//! with GLSL semantics where they differ from Rust's (`fract`, `mod`, `sign`, `clamp`).
//! The scalar functions are in the [`Glsl`][crate::Glsl] namespace,
//! and swizzles are read with [`g_swz!`][crate::g_swz].
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod impls; // impl g_vec*, g_dvec*
    mod scalar; // Glsl, GlslScalar
    // mod shaders; // WIP
    mod swizzle; // g_swz!
    mod types; // g_*
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            scalar::{Glsl, GlslScalar},
            // shaders::*,
            swizzle::g_swz,
            types::*,
        };
    }
}
