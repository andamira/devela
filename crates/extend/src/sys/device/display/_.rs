//
//! Display adapters.
//

crate::mods_in! {
    #[cfg(feature = "sdl3")]
    mod_ sdl3;
}
crate::mods_out! {
    _mods {
        #[cfg(feature = "sdl3")]
        pub use super::sdl3::Sdl3Backend;
    }
}
