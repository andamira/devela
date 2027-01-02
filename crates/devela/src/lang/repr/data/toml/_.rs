//
#![doc = crate::_tags!(wip)]
#![doc = crate::_DOC_LANG_REPR_DATA_TOML!()] // public
#![doc = crate::_doc!(modules: crate::lang::repr::data; toml)]
#![doc = crate::_doc!(flat:"lang")]
#![doc = crate::_doc!(hr)]
//!
//! [TOML 1.1](https://toml.io/en/v1.1.0) is read as a sequence of events,
//! without allocating. Each [`TomlEvent`] records what's written:
//! a dotted key is one event, and values are converted only on request.
//!
//! The reader is still to come.
//

crate::mods_in! {
    mod error; // TomlError[Kind]
    mod event; // TomlEvent, TomlScalar
    mod string; // TomlKey, TomlStr, TomlStrKind
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            error::*,
            event::*,
            string::*,
        };
    }
}
