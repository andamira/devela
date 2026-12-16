//
//! Defines the [`Slice`] namespace.
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    // impls
    mod take;
    mod split;
    mod chunk;
    mod bytes;
}
crate::mods_out! { // _reexports
    _reexports {
        #[doc(inline)]
        pub use crate::boot::base::sys::{Slice, slice};
    }
}

/// Returns the smaller of two lengths.
pub(super) const fn _min(a: usize, b: usize) -> usize {
    if a < b { a } else { b }
}
