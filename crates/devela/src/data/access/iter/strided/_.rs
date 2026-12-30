//
//!
//

crate::mods_in! {
    #[cfg(all(test, feature = "strided"))]
    mod _test;

    // In sync with:
    // - data/layout/table/backing.rs
    #[cfg(any(feature = "strided", feature = "table"))]
    mod canonical; // StridedIter, StridedIterMut
    mod define; // iter_strided!
}
crate::mods_out! { // _mods, _crate_internals, _hidden
    _mods {
        pub use super::define::iter_strided;
        #[cfg(any(feature = "strided", feature = "table"))]
        pub use super::canonical::{StridedIter, StridedIterMut};
    }
    _hidden {
        #[doc(hidden)]
        pub use super::define::__iter_strided;
    }
}
