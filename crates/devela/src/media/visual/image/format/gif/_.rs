//
//! The [GIF](https://www.w3.org/Graphics/GIF/spec-gif89a.txt) image format.
//

crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod _decode;
    mod _encode;
    mod error; // GifError
    mod frame; // GifDisposal, GifFrame
    mod frames; // GifFrames
    mod namespace; // Gif
    mod writer; // GifWriter
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{error::*, frame::*, frames::*, namespace::*, writer::*};
    }
}
