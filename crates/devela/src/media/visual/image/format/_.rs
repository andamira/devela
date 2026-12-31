//
#![doc = crate::_DOC_MEDIA_VISUAL_IMAGE_FORMAT!()] // public
#![doc = crate::_doc!(modules: crate::media::visual::image; format)]
#![doc = crate::_doc!(flat:"media")]
#![doc = crate::_doc!(hr)]
//!
//! # Formats
//!
//! | Format | Type | Feature | Samples | Compression | Decodes | Encodes | Bytes | Example |
//! | ------ | ---- | ------- | ------- | ----------- | ------- | ------- | ----: | :-----: |
//! | GIF | [`Gif`] | `gif` | a palette of up to 256 colors, animation | LZW | all | indexed | 55 | <img src="data:image/gif;base64,R0lGODlhCAAIAPAAAP///9wePCH5BAQAAAAALAAAAAAIAAgAAAIORAKGqHkPo4wKpsruuQUAOw==" alt="GIF" width="48" style="image-rendering:pixelated"> |
//! | PBM | [`Pnm`] | `pnm` | 1-bit | none | P1, P4 | P1, P4 | 15 | <img src="data:image/x-portable-bitmap;base64,UDQKOCA4CmaZ////fjwY" alt="PBM" width="48" style="image-rendering:pixelated"> |
//! | PGM | [`Pnm`] | `pnm` | gray | none | P2, P5 | P2, P5 | 75 | <img src="data:image/x-portable-graymap;base64,UDUKOCA4CjI1NQr/YGD//2Bg/2D//2Bg//9gYGBgYGBgYGBgYGBgYGBgYGBgYGBgYGBg/2BgYGBgYP///2BgYGD//////2Bg////" alt="PGM" width="48" style="image-rendering:pixelated"> |
//! | PPM | [`Pnm`] | `pnm` | RGB | none | P3, P6 | P3, P6 | 203 | <img src="data:image/x-portable-pixmap;base64,UDYKOCA4CjI1NQr////cHjzcHjz////////cHjzcHjz////cHjz////////cHjzcHjz////////cHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjzcHjz////cHjzcHjzcHjzcHjzcHjzcHjz////////////cHjzcHjzcHjzcHjz////////////////////cHjzcHjz///////////8=" alt="PPM" width="48" style="image-rendering:pixelated"> |
//! | PNG | [`Png`] | `png` | gray, RGB, indexed, alpha, 1 to 16 bits | DEFLATE | all | 8-bit, or indexed | 95 | <img src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAgAAAAIAQMAAAD+wSzIAAAABlBMVEX////cHjwqf1xyAAAAFElEQVR4AWNIY5jJ8B8M6xhsGCQAK/YEz3k3MOIAAAAASUVORK5CYII=" alt="PNG" width="48" style="image-rendering:pixelated"> |
//! | QOI | [`Qoi`] | `qoi` | RGB, RGBA, 8 bits | runs and differences | all | all | 55 | <img src="data:image/qoi;base64,cW9pZgAAAAgAAAAIAwBV/twePMAmwAPAJgMmwAPAJsAD1yYDxCbBA8ImwwPAJsEAAAAAAAAAAQ==" alt="QOI" width="48" style="image-rendering:pixelated"> |
//!
//! The example is the same 8×8 picture in each format, with the size of its encoding:
//! red over white, except in PBM and PGM. Browsers only show the PNG and GIF ones.
//!
//! More formats, through external libraries, are in `devela_extend`.
//!
#![cfg_attr(feature = "gif", doc = "[`Gif`]: crate::Gif")]
#![cfg_attr(not(feature = "gif"), doc = "[`Gif`]: #formats")]
#![cfg_attr(feature = "pnm", doc = "[`Pnm`]: crate::Pnm")]
#![cfg_attr(not(feature = "pnm"), doc = "[`Pnm`]: #formats")]
#![cfg_attr(feature = "png", doc = "[`Png`]: crate::Png")]
#![cfg_attr(not(feature = "png"), doc = "[`Png`]: #formats")]
#![cfg_attr(feature = "qoi", doc = "[`Qoi`]: crate::Qoi")]
#![cfg_attr(not(feature = "qoi"), doc = "[`Qoi`]: #formats")]
//

crate::mods_in! {
    #[cfg(feature = "gif")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "gif")))]
    mod_ gif; // Gif, GifFrames, GifWriter
    // mod_ jpeg; // FUTURE
    #[cfg(feature = "pnm")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "pnm")))]
    mod_ netpbm; // Pnm
    #[cfg(feature = "png")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "png")))]
    mod_ png; // Png
    #[cfg(feature = "qoi")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "qoi")))]
    mod_ qoi; // Qoi
    #[cfg(any(feature = "png", feature = "pnm", feature = "qoi"))]
    mod rgba; // conversion of the decoded pixels
}
crate::mods_out! { // _mods
    _mods {
        #[cfg(feature = "gif")]
        pub use super::gif::_all::*;
        // pub use super::jpg::_all::*;
        #[cfg(feature = "pnm")]
        pub use super::netpbm::_all::*;
        #[cfg(feature = "png")]
        pub use super::png::_all::*;
        #[cfg(feature = "qoi")]
        pub use super::qoi::_all::*;
    }
}
