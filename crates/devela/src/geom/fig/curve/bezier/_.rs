//
#![doc = crate::_DOC_GEOM_FIG_CURVE_BEZIER!()] //
#![doc = crate::_doc!(modules: crate::geom::fig::curve; bezier)]
#![doc = crate::_doc!(flat:"geom")]
#![doc = crate::_doc!(hr)]
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod define; // Bezier, BezierQuad, BezierCubic
}
crate::mods_out! { // _mods
    _mods {
        pub use super::define::{Bezier, BezierCubic, BezierQuad};
    }
}
