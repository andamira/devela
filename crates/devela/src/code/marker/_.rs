//
#![doc = crate::_DOC_CODE_MARKER!()] // public
#![doc = crate::_doc!(modules: crate::code; marker)]
#![doc = crate::_doc!(flat:"code")]
#![doc = crate::_doc!(extends: marker)]
//

crate::mods_in! {
    mod prim; // Prim, PrimFitPtr
    mod type_marker; // zero-cost generic type markers
}
crate::mods_out! { // _mods, _reexports
    _mods {
        pub use super::{
            prim::*,
            type_marker::type_marker,
        };
    }
    _reexports {
        #[doc(inline)]
        pub use crate::{
            boot::base::code::ReprMode,
            boot::rust::code::marker::*,
        };
    }
}
