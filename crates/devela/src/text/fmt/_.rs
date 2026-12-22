//
#![doc = crate::_DOC_TEXT_FMT!()] // public
#![doc = crate::_doc!(modules: crate::text; fmt)]
#![doc = crate::_doc!(flat:"text")]
#![doc = crate::_doc!(extends: fmt)]
//

crate::mods_in! {
    /* integrations */

    mod _test_size_of_report; // __test_size_of_report!
    #[cfg(feature = "source")]
    mod version; // Version/VersionFull buffered encoding

    /* definitions */

    mod buf; // FmtWriter, format_buf!
    mod cat; // fmtcat!
    // mod case; // WIP
    mod namespace; // Fmt
    mod_ num; // FmtNum, FmtNumGroup, FmtNumShape, FmtNumConf, FmtNumRound, FmtNumSign, fmt_num! WIP
    // mod table; // WIP
}
crate::mods_out! { // _mods, _reexports, _hidden
    _mods {
        pub use super::namespace::*;
        #[doc(inline)]
        pub use super::{
            buf::{FmtWriter, format_buf},
            cat::fmtcat,
            // case::*,
            num::_all::*,
            // table::*,
        };
    }
    _reexports {
        #[doc(inline)]
        pub use crate::boot::base::text::{DebugExt, DebugWith};
        pub use crate::boot::rust::text::fmt::*;
    }
    _hidden {
        #[doc(hidden)]
        pub use super::{
            cat::__fmtcat,
            num::_hidden::*,
            _test_size_of_report::__test_size_of_report,
        };
    }
}
