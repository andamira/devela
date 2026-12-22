//
//! Macro emitters for individual fixed-point operation families.
//

crate::mods_in! {
    mod base; // __fixed_impl_base!
    mod fmt; // __fixed_impl_fmt!
    mod glsl; // __fixed_impl_glsl!
    mod trig; // __fixed_impl_trig!
}
crate::mods_out! { // _hidden
    _hidden {
        #[doc(hidden)]
        pub use super::{
            base::__fixed_impl_base,
            fmt::__fixed_impl_fmt,
            glsl::__fixed_impl_glsl,
            trig::__fixed_impl_trig,
        };
    }
}
