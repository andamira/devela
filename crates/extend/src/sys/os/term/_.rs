//
//! Terminal backends. Enable `crossterm` for [`TermCrossterm`].
//

crate::mods_in! {
    mod_ crossterm;
}
crate::mods_out! {
    _mods {
        pub use super::crossterm::{TermCrossterm, TermCrosstermRestore};
    }
}
