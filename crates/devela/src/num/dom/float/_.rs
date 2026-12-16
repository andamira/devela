//
#![doc = crate::_DOC_NUM_DOM_FLOAT!()] // public
#![doc = crate::_doc!(modules: crate::num::dom; float)]
#![doc = crate::_doc!(flat:"num")]
#![doc = crate::_doc!(hr)]
//

crate::mods_in! {
    pub(crate) mod _consts; // PI, TAU, SQRT2, …
    pub(crate) mod _docs; // _FLOAT_[ALGORITHM|FORMULA|NOTATION|PIECEWISE]_*!()
    mod _internal; // _FloatInternals

    mod alias; // fsize
    mod bits; // f[32|64]bits[_niche]
    #[cfg(feature = "float")]
    mod ext_float; // FloatExt
    mod float_const; // FloatConst
    #[cfg(feature = "float")]
    mod_ wrapper; // Float
}
crate::mods_out! { // _mods, _reexports, _crate_internals
    _mods {
        pub use super::{
            alias::*,
            bits::*,
            float_const::FloatConst,
        };
        #[cfg(feature = "float")]
        pub use super::{
            ext_float::FloatExt,
            wrapper::_all::Float,
        };
    }
    _reexports {
        pub use crate::boot::rust::num::dom_float::*;
    }
    _crate_internals {
        pub(crate) use super::{
            _consts::*,
            _docs::*,
            _internal::*,
        };
    }
}
