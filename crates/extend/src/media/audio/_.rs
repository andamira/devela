//
//! Audio decoder adapters.
//

crate::mods_in! {
    #[cfg(feature = "symphonia")]
    mod symphonia;
}
crate::mods_out! {
    _mods {
        #[cfg(feature = "symphonia")]
        pub use super::symphonia::PcmSymphonia;
    }
}
