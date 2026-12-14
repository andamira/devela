//
//! Terminal backends. Enable `crossterm` for `TermCrossterm`.
//

crate::mods_in! {
    #[cfg(feature = "crossterm")]
    mod_ crossterm;
}
crate::mods_out! {
    _mods {
        #[cfg(feature = "crossterm")]
        pub use super::crossterm::{TermCrossterm, TermCrosstermRestore};
    }
}
