//
//! Fixed-point type generation: public grammar, private emitters, and examples.
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;
    #[cfg(any(test, feature = "_docs_examples"))]
    mod _example; // FixedExample

    mod define; // fixed!
    mod _internal; // __FixedMath, __fixed!
    mod_ impls; // operation-family emitters
}
crate::mods_out! { // _mods, _hidden
    _mods {
        pub use super::define::fixed;
        #[cfg(feature = "_docs_examples")]
        pub use super::_example::FixedExample;
    }
    _hidden {
        #[doc(hidden)]
        pub use super::{
            _internal::{__FixedMath, __fixed},
            impls::_hidden::*,
        };
    }
}
