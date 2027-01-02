//
//!
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod define; // test_size_of!
    mod define2; // test_size_of2!
    mod _internal; // __test_size_of!
}
crate::mods_out! { // _mods
    _mods {
        #[doc(inline)]
        pub use super::{
            define::test_size_of,
            define2::test_size_of2,
        };
    }
    _hidden {
        pub use super::{
            _internal::__test_size_of,
            define2::{__test_size_of2, __test_size_of2_select},
        };
    }
}
