//
#![doc = crate::_DOC_LANG!()] // public, root
#![doc = crate::_DOC_LANG_MODULES!()]
#![doc = crate::_doc!(flat:"lang")]
#![doc = crate::_doc!(extends: ffi)]
//
// LINKS
// - https://en.wikipedia.org/wiki/Language | https://es.wikipedia.org/wiki/Lenguaje
//
// safety
#![cfg_attr(feature = "safe_lang", forbid(unsafe_code))]
// docs
crate::CONST! { pub(crate) _DOC_LANG_MODULES =
    crate::_doc!(modules: crate; lang: prog, repr, sem); // disc, gram, hum
}

crate::mods_in! {
        mod_ disc; //  Discourse & expression WIP
        mod_ gram; // Grammar machinery WIP
        mod_ hum; // Human languages WIP
    pub mod_ prog; // Programming languages
    pub mod_ repr; // Representation languages WIP
    pub mod_ sem; // semantic relations
}
crate::mods_out! { // _mods, _pub_mods, _reexports, _crate_internals, _hidden
    _mods {
        pub use super::{
            disc::_all::*,
            gram::_all::*,
            hum::_all::*,
        };
    }
    _pub_mods {
        pub use super::{
            prog::_all::*,
            repr::_all::*,
            sem::_all::*,
        };
    }
    _reexports {
        #[doc(inline)]
        pub use super::sem::Relation;
        #[cfg(feature = "script")]
        pub use super::prog::ScriptMachine;
    }
    _crate_internals {
        pub(crate) use super::_DOC_LANG_MODULES;
        pub(crate) use super::prog::_crate_internals::*;
    }
    _hidden {
        pub use super::prog::_hidden::*;
    }
}
