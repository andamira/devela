//
//! Clipboard adapters.
//

crate::mods_in! {
    #[cfg(feature = "arboard")]
    mod arboard;
}
crate::mods_out! {
    _mods {
        #[cfg(feature = "arboard")]
        pub use super::arboard::{ClipboardArboard, ClipboardArboardError};
    }
}
