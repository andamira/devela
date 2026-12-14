//
//! Gamepad adapters.
//

crate::mods_in! {
    #[cfg(feature = "gilrs")]
    mod gilrs;
}
crate::mods_out! {
    _mods {
        #[cfg(feature = "gilrs")]
        pub use super::gilrs::GilrsBackend;
    }
}
