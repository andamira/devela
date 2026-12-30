//
#![doc = crate::_DOC_NUM_GRAIN_SIMD!()] // public
#![doc = crate::_doc!(modules: crate::num::grain; simd)]
#![doc = crate::_doc!(flat:"num")]
#![doc = crate::_doc!(extends: simd)]
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    #[cfg(feature = "_docs_examples")]
    mod _example;

    mod _docs;
    mod _helper; //
    mod _math; // __LaneMath

    mod lane; // lane!
}
crate::mods_out! { // _reexports, _hidden
    _mods {
        pub use super::lane::lane;

        #[cfg(feature = "_docs_examples")]
        pub use super::_example::*;
    }
    _reexports {
        pub use crate::boot::rust::num::grain_simd::*;
    }
    _hidden {
        #[doc(hidden)]
        pub use super::{
            _docs::*,
            _helper::{
                __lane_dispatch, __lane_dispatch_no_core_simd,
                _dep_wide_compile, _dep_wide_use, _core_simd_use,
            },
            _math::__LaneMath,
            lane::__lane,
        };
    }
}
