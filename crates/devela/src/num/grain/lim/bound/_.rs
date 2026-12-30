//
//! Bounded numeric carriers and range-preserving arithmetic.
//

crate::mods_in! {
    #[cfg(all(test, feature = "niche"))]
    mod _test;

    #[cfg(any(test, feature = "_docs_examples"))]
    #[cfg(feature = "niche")]
    mod _example; // BoundI8Example, (BoundI8SymExample)

    mod define; // bound_int!
    mod _internal; // __bound_int!
    mod signed;
    // mod unsigned; // TODO
}
crate::mods_out! { // _mods, _crate_internals, _hidden
    _mods {
        pub use super::{
            define::bound_int,
        };

        #[cfg(any(test, feature = "_docs_examples"))]
        #[cfg(feature = "niche")]
        pub use super::_example::*;
    }
    _crate_internals {
        #[cfg(any(test, feature = "_docs_examples"))]
        #[cfg(feature = "niche")]
        pub(crate) use super::_example::*;
    }
    _hidden {
        pub use super::{
            _internal::__bound_int,
            signed::__bound_int_impl_signed,
            // unsigned::__bound_int_impl_unsigned,
        };
    }
}
