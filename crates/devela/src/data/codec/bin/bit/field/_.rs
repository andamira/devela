crate::mods_in! {
    #[cfg(any(test, doctest))]
    mod _test;

    #[cfg(any(test, feature = "_docs_examples"))]
    mod _example; // BitfieldExample

    mod define; // bitfield!
}
crate::mods_out! { // _mods, _hidden
    _mods {
        #[doc(inline)]
        pub use super::{
            define::bitfield,
        };
        #[cfg(any(test, feature = "_docs_examples"))]
        pub use super::_example::*;
    }
    _hidden {
        #[doc(hidden)]
        pub use super::define::__bitfield;
    }
}
