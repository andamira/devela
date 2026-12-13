//
#![doc = crate::_DOC_TEXT_DRAW!()] // public
#![doc = crate::_doc!(modules: crate::text; draw)]
#![doc = crate::_doc!(flat:"text")]
//

crate::mods_in! {
    mod bar; // TextBar
    // mod box_;
    // mod block;
    // mod braille;
    // mod line;
    // mod lut;
    // mod palette;
    // mod shade;
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            bar::TextBar,
            // box_::*,
            // lut::*,
        };
    }
}
