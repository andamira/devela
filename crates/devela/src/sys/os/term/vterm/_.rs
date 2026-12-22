//
//! Virtual terminal: parsing the output of a program, and applying it to a screen.
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod mode; // TermScreenMode
    mod output; // TermOutput, TermOutputCsi
    mod parser; // TermOutputParser
    mod_ screen; // TermScreen, TermScreenCell
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            mode::TermScreenMode,
            output::{TermOutput, TermOutputCsi},
            parser::TermOutputParser,
            screen::_all::*,
        };
    }
}
