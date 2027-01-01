//
#![doc = crate::_DOC_CODE_BUILD!()] // private
#![doc = crate::_doc!(modules: crate::code; build)]
#![doc = crate::_doc!(flat: "code")]
#![doc = crate::_doc!(hr)]
//

crate::mods_in! {
    #[cfg(feature = "std")]
    mod namespace; // Build
    mod info; // build_info!, BuildInfo, BuildCommit, BuildStamp
    // mod _util;
}
crate::mods_out! { // _mods, _hidden
    _mods {
        pub use super::info::{BuildCommit, BuildInfo, BuildStamp, build_info};
        #[cfg(feature = "std")]
        pub use super::namespace::Build;
    }
    _hidden {
        #[doc(hidden)]
        pub use devela_macros::__build_parts;
    }
}
