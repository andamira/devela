//
//!
//

mod impl_trait;
mod is;
mod lets;
mod sf;
mod whilst;

crate::boot::meta::mods_out! { // _mods, _hidden
    _mods {
        pub use super::{
            impl_trait::impl_trait,
            is::is,
            lets::lets,
            sf::sf,
            whilst::whilst,
        };
    }
    _hidden {
        #[doc(hidden)]
        pub use super::is::__is;
    }
}
