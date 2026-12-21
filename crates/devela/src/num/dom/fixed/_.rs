//
#![doc = crate::_DOC_NUM_DOM_FIXED!()] // public
#![doc = crate::_doc!(modules: crate::num::dom; fixed)]
#![doc = crate::_doc!(flat:"num")]
#![doc = crate::_doc!(hr)]
//

crate::mods_in! {
    mod_ r#macro; // fixed!, FixedExample
}
crate::mods_out! { // _mods, _hidden
    _mods {
        pub use super::r#macro::fixed;
        #[cfg(feature = "_docs_examples")]
        pub use super::r#macro::FixedExample;
    }
    _hidden {
        #[doc(hidden)]
        pub use super::r#macro::_hidden::*;
    }
}
