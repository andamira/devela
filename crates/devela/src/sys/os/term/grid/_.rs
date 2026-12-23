//
#![doc = crate::_DOC_SYS_OS_TERM_GRID!()] // public
#![doc = crate::_doc!(modules: crate::sys::os::term; grid)]
#![doc = crate::_doc!(flat:"sys")]
#![doc = crate::_doc!(hr)]
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod color; // TermColor[s|Kind|Mode]
    mod define; // TermGrid
    mod error; // TermGridError
    mod meta; // TermelMeta, TermOccupancy
    mod style; // TermStyle[Ext]
    mod termel; // Termel
    #[cfg(all(feature = "braille", feature = "color", feature = "image", feature = "unitile"))]
    mod tile; // TermTile
    mod value; // TermelSpan, TermelText

    mod_ impls; // impls for TermGrid
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            color::*,
            define::*,
            error::*,
            meta::*,
            style::*,
            termel::*,
            value::*,
        };
        #[cfg(all(feature = "braille", feature = "color", feature = "image", feature = "unitile"))]
        pub use super::tile::TermTile;
    }
}
