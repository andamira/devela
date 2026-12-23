//
//! [Sixel] encoding functionality.
//!
//! [Sixel]: https://en.wikipedia.org/wiki/Sixel
//
// DOCS
// - https://en.wikipedia.org/wiki/Sixel
// - https://vt100.net/docs/vt3xx-gp/chapter14.html
// - https://invisible-island.net/xterm/ctlseqs/ctlseqs.html#h3-Sixel-Graphics
// - https://www.digiater.nl/openvms/decus/vax90b1/krypton-nasa/all-about-sixels.text
// - https://nick-black.com/dankwiki/index.php/Sixel
// - https://www.arewesixelyet.com

crate::mods_in! {
    mod char; // SixelChar
    mod color; // SixelColor
    mod encoder; // SixelEncoder
    #[cfg(feature = "color")]
    mod indexed; // SixelEncoder::encode_indexed
    mod palette; // SixelPalette, SixelPaletteIter
}
crate::mods_out! { // _mods
    _mods {
        pub use super::{
            char::*,
            color::*,
            encoder::*,
            palette::*,
        };
    }
}
