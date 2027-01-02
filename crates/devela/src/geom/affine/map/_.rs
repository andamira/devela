//
#![doc = crate::_DOC_GEOM_AFFINE_MAP!()] //
#![doc = crate::_doc!(modules: crate::geom::affine; map)]
#![doc = crate::_doc!(flat:"geom")]
#![doc = crate::_doc!(hr)]
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod define; // AffineMap, AffineMap2
}
crate::mods_out! { // _mods
    _mods {
        pub use super::define::{AffineMap, AffineMap2};
    }
}
