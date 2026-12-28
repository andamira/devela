//
//! Spectrum 48K.
//

crate::mods_in! {
    #[cfg(feature = "spectrum")]
    mod namespace;
    #[cfg(feature = "spectrum")]
    mod screen;
}
crate::mods_out! { // _mods
    _mods {
        #[cfg(feature = "spectrum")]
        pub use super::{
            namespace::ComputerSpectrum48,
        };
    }
}
