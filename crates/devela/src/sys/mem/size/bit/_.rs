//
//! Functionality related to memory bit size.
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod impls; // BitSized implementations
}
crate::mods_out! { // _reexports
    _reexports {
        #[doc(inline)]
        pub use crate::boot::base::sys::BitSized;
    }
}
