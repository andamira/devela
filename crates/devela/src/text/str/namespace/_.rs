//
//! Defines the [`Str`] namespace.
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    // impls
    mod utf8_traversal; // UTF-8 conversion and traversal
    mod boundary; // equality and boundary
    mod writing; // writing, transliteration and repetition
    mod take;
    mod split;
}
crate::mods_out! { // _reexports
    _reexports {
        #[doc(inline)]
        pub use crate::boot::base::text::Str;
    }
}
