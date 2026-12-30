//
#![doc = crate::_DOC_TEXT_UNICODE!()] // public
#![doc = crate::_doc!(modules: crate::text; unicode: grapheme, scalar)]
#![doc = crate::_doc!(flat:"text")]
#![doc = crate::_doc!(extends: char)]
//

crate::mods_in! {
        // mod case;
    #[cfg(feature = "grapheme")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "grapheme")))]
    pub mod_ grapheme; // Grapheme[NonNul|U8], Grapheme[Boundary|Machine|Prop[Cb|InCb|s]|Scanner]
        // mod norm;
        // mod prop; // Unicode properties
    #[allow(hidden_glob_reexports, reason = "re-exported `char`")]
    pub mod_ scalar; // Char[Ascii|Iter], Digits, UnicodeScalar, char[7|8|16|utf8]
    mod_ width; // (CharMap, WIDTHS)
}
crate::mods_out! { // _mods, _pub_mods, _reexports, _hidden
    _mods {
        // pub use super::{
        //     // case::*,
        //     // norm::*,
        //     // prop::*,
        //     // width::*,
        // };
    }
    _pub_mods {
        pub use super::{
            scalar::_all::*,
        };
        #[cfg(feature = "grapheme")]
        pub use super::{
            grapheme::_all::*,
        };

    }
    _reexports {
        #[doc(inline)]
        pub use super::scalar::{CharIter, UnicodeScalar};
        #[doc(inline)] #[cfg(feature = "grapheme")]
        pub use super::grapheme::GraphemeMachine;
    }
    _hidden {
        #[doc(hidden)]
        pub use super::scalar::_hidden::*;
    }
}
