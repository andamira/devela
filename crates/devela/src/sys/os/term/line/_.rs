//
//! Terminal line modes, prompts, status lines, and interactive input.
//

crate::mods_in! {
    mod input; // TermLineMode
    // mod prompt; // TermPrompt WIP
    #[cfg(feature = "std")]
    mod status; // TermStatusLine
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            input::*,
            // prompt::*,
        };
        #[cfg(feature = "std")]
        pub use super::status::TermStatusLine;
    }
}
