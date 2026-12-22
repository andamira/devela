//
//! NativeActivity callbacks on the Android main thread.
//

crate::mods_in! {
    #[crate::macro_apply(crate::_android)]
    mod _raw;
    mod define;
    #[crate::macro_apply(crate::_android)]
    mod host;
    #[crate::macro_apply(crate::_android)]
    mod timer;
}
crate::mods_out! {
    _mods {
        pub use super::define::{AndroidActivity, AndroidActivityContext};
    }
}
