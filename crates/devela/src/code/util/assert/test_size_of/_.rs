//
//!
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod define; // test_size_of!
}
crate::mods_out! { // _mods, _hidden
    _mods {
        #[doc(inline)]
        pub use super::define::test_size_of;
    }
    _hidden {
        pub use super::define::{__test_size_of, __test_size_of_select};
    }
}
