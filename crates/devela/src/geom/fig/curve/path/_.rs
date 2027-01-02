//
#![doc = crate::_DOC_GEOM_FIG_CURVE_PATH!()] //
#![doc = crate::_doc!(modules: crate::geom::fig::curve; path)]
#![doc = crate::_doc!(flat:"geom")]
#![doc = crate::_doc!(hr)]
//

crate::mods_in! {
    mod command; // PathCommand
    mod sink; // PathSink
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            command::PathCommand,
            sink::PathSink,
        };
    }
}
