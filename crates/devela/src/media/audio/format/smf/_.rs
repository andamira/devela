//
//! Standard MIDI Files (SMF).
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod file;
    mod track;
}
crate::mods_out! {
    _mods {
        pub use super::{file::*, track::*};
    }
}
