//
//! Font systems and shaped text.
//

crate::mods_in! {
    #[cfg(feature = "cosmic_text")]
    mod_ cosmic;
}
crate::mods_out! {
    _mods {
        #[cfg(feature = "cosmic_text")]
        pub use super::cosmic::{FontCosmic, TextCosmic, TextCosmicAlign};
    }
}
