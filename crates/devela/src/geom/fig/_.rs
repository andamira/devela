//
#![doc = crate::_DOC_GEOM_FIG!()] // public
#![doc = crate::_doc!(modules: crate::geom; fig)]
#![doc = crate::_doc!(flat:"geom")]
#![doc = crate::_doc!(hr)]
//

crate::mods_in! {
    pub mod_ curve; // Curved geometric primitives and parametric paths
    // mod_ fold; // Discrete folded structures and crease patterns
    // mod_ mesh; //
    // mod_ poly; // Polygonal and polyhedral geometric figures
    // mod_ set; // Sets of figures
}
crate::mods_out! { // _mods
    _mods {
        // pub use super::{
        //     fold::_all::*,
        //     mesh::_all::*,
        //     poly::_all::*,
        //     set::_all::*,
        // };
    }
    _pub_mods {
        pub use super::{
            curve::_all::*,
        };
    }
}
