//
#![doc = crate::_DOC_LANG_REPR_DATA!()]
#![doc = crate::_doc!(modules: crate::lang::repr; data)]
#![doc = crate::_doc!(flat:"lang")]
#![doc = crate::_doc!(hr)]
//

crate::mods_in! {
    // mod_ csv; // WIP
    // mod_ ini;
    // mod_ json;
    #[cfg(feature = "toml")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "toml")))]
    mod_ toml; // TOML reading
    // mod_ usv;
    // mod_ uxf;
    // mod_ yaml;
}
crate::mods_out! { // _mods
    _mods {
        #[cfg(feature = "toml")]
        pub use super::toml::_all::*;
        // pub use super::{
        //     csv::_all::*,
        //     // ini::_all::*,
        //     // json::_all::*,
        //     // usv::_all::*,
        //     // yaml::_all::*,
        // };
    }
}
