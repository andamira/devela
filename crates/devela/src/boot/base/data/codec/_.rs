//
//!
//

mod set;

crate::boot::meta::mods_out! { // _mods, _hidden
    _mods {
        pub use super::set::set;
    }
    _hidden {
        #[doc(hidden)]
        pub use super::set::__set;
    }
}
