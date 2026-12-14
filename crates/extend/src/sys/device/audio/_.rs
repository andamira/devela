//
//! Audio device adapters.
//

crate::mods_in! {
    #[cfg(feature = "cpal")]
    mod cpal;
}
crate::mods_out! {
    _mods {
        #[cfg(feature = "cpal")]
        pub use super::cpal::{CpalHost, CpalStream};
    }
}
