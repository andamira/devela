//
//! MIDI adapters.
//

crate::mods_in! {
    #[cfg(feature = "midir")]
    mod midir;
}
crate::mods_out! {
    _mods {
        #[cfg(feature = "midir")]
        pub use super::midir::{MidirInput, MidirOutput};
    }
}
