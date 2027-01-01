//
#![doc = crate::_DOC_TEXT_PARSE!()] // public
#![doc = crate::_doc!(modules: crate::text; parse)]
#![doc = crate::_doc!(flat:"text")]
#![doc = crate::_doc!(hr)]
//

crate::mods_in! {
    mod byte_search; // ByteSearch, dep_memchr fns alternatives
    mod error; // TextParseError[Kind]

    #[cfg(feature = "parse")]
    mod_ scanner; // TextScanner
    #[cfg(feature = "parse")]
    pub(crate) mod version; // version parsing, re-exported only from code::source
    #[cfg(feature = "parse")]
    pub(crate) mod version_req; // version requirements, idem
}
crate::mods_out! { // _mods, _reexports
    _mods {
        pub use super::{
            byte_search::*,
            error::*,
        };
        #[cfg(feature = "parse")]
        pub use super::scanner::_all::*;
    }
    _reexports {
        pub use crate::boot::rust::text::parse::*;
    }
}

crate::_impl_init![ParseIntErrorKind::Empty => ParseIntErrorKind];
