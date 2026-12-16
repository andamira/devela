crate::mods_in! {
    #[cfg(any(test, doctest))]
    mod _test;
}
crate::mods_out! { // _reexports
    _reexports {
        #[doc(inline)]
        pub use crate::boot::base::data::set;
    }
}
