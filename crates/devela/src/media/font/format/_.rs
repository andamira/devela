//
//! Font storage and interchange formats.
//

crate::mods_in! {
    #[cfg(feature = "bdf")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "bdf")))]
    mod_ bdf; // Bdf
    #[cfg(feature = "dvbf")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "dvbf")))]
    mod_ dvbf; // Dvbf
    #[cfg(feature = "otf")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "otf")))]
    mod_ otf; // Otf
}
crate::mods_out! { // _mods
    _mods {
        #[cfg(feature = "bdf")]
        pub use super::bdf::_all::*;
        #[cfg(feature = "dvbf")]
        pub use super::dvbf::_all::*;
        #[cfg(feature = "otf")]
        pub use super::otf::_all::*;
    }
}
