//
#![doc = crate::_DOC_MEDIA_VISUAL_IMAGE_TERM!()] // public
#![doc = crate::_doc!(flat:"media")]
#![doc = crate::_doc!(hr)]
//!
//! # Terminal protocols
//!
//! These send pictures to a terminal to be shown, and aren't file formats to decode.
//!
//! | Protocol | Type | Features | Samples | Compression | Picture |
//! | -------- | ---- | -------- | ------- | ----------- | ------- |
//! | Sixel | [`SixelEncoder`] | `term` | a palette of up to 256 colors | runs | drawn over the cells |
//! | Kitty | [`KittyImage`] | `term`, `color`, `base64` | RGBA, or indexed | optional zlib | kept, placed and removed |
//!
//! The same picture, with `␛` for the escape character:
//!
//! ```text
//! Sixel: ␛P;1;q"1;1;8;8#0;2;99;99;99#1;2;86;12;24#0`AA@@AA`$#1]||}}||]-#0BBA??ABB$#1??@BB@␛\
//! Kitty: ␛_Ga=t,q=2,f=32,o=z,i=1,s=8,v=8,m=0;eAH7/////ztyNmD8//9/ML4jZwPG/////39Hzub/////wfiOnA0Y////H4zvyNnQHP///x+n/P///+EYXf7///8YGCb///9/OAYAgBawzQ==␛\
//! ```
//!
#![doc = "[`SixelEncoder`]: crate::SixelEncoder"]
#![cfg_attr(all(feature = "base64", feature = "color"), doc = "[`KittyImage`]: crate::KittyImage")]
#![cfg_attr(
    not(all(feature = "base64", feature = "color")),
    doc = "[`KittyImage`]: #terminal-protocols"
)]
//

crate::mods_in! {
    #[cfg(all(feature = "base64", feature = "color"))]
    mod kitty; // KittyImage
    mod_ sixel; // SixelChar, SixelColor, SixelEncoder, SixelPalette
}
crate::mods_out! { // _mods
    _mods {
        pub use super::sixel::_all::*;
        #[cfg(all(feature = "base64", feature = "color"))]
        pub use super::kitty::KittyImage;
    }
}
