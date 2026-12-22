//
//! The virtual screen of a terminal program.
//

crate::mods_in! {
    mod define; // TermScreen, TermScreenCell

    // impls
    #[cfg(feature = "alloc")]
    mod alloc; // allocated storage
    mod core; // construction, state, damage, resizing
    mod apply; // applying the output of the program
    mod edit; // printing, erasing, moving
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            define::{TermScreen, TermScreenCell},
        };
    }
}
