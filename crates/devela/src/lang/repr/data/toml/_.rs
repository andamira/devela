//
#![doc = crate::_tags!(wip)]
#![doc = crate::_DOC_LANG_REPR_DATA_TOML!()] // public
#![doc = crate::_doc!(modules: crate::lang::repr::data; toml)]
#![doc = crate::_doc!(flat:"lang")]
#![doc = crate::_doc!(hr)]
//!
//! [TOML 1.1](https://toml.io/en/v1.1.0) is read by [`TomlEvents`] as a sequence
//! of events, without allocating. Each [`TomlEvent`] records what's written:
//! a dotted key is one event, and values are converted only on request.
//!
//! Not all the grammar is [read yet][TomlEvents#whats-read-so-far].
//

crate::mods_in! {
    mod error; // TomlError[Kind]
    mod event; // TomlEvent, TomlScalar
    mod key; // TomlKey, TomlKeyPart, TomlKeyParts
    mod reader; // TomlEvents
    mod string; // TomlStr, TomlStrKind

    #[cfg(test)]
    mod _test;
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            error::*,
            event::*,
            key::*,
            reader::*,
            string::*,
        };
    }
}
