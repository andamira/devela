//
//! Memory size functionality.
//

crate::mods_in! {
    mod_ bit; // BitSized
    mod_ expr; // size_of_expr!
    // #[cfg(feature = "alloc")]
    // mod_ heap; // WIP
}
crate::mods_out! { // _mods, _reexports, _hidden
    _mods {
        #[doc(inline)]
        pub use super::{
            bit::_all::BitSized,
            expr::size_of_expr,
        };
    }
    _reexports {
        #[doc(inline)]
        pub use crate::boot::base::sys::ByteSized;
        #[doc(inline)]
        pub use crate::Sized;
    }
    _hidden {
        pub use super::{
            expr::_hidden::*,
        };
    }
}
