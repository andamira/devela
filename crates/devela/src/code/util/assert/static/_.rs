//
//! Static assertions.
//

crate::mods_in! {
    mod r#const;
    // mod r#impl; // MAYBE
}
crate::mods_out! { // _mods, _hidden
    _mods {
        pub use super::{
            r#const::const_assert,
            // r#impl::*,
        };
    }
    _hidden {
        #[doc(hidden)]
        pub use super::r#const::__const_assert;
    }
}
