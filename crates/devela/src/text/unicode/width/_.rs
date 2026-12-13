//
//! The cells Unicode scalars take in a terminal.
//!
//! The base widths are generated from the UCD by `tools/gen_unicode.rs`.
//
crate::mods_in! {
    #[cfg(test)]
    mod _test;

    mod map; // CharMap
    mod table; // WIDTHS, WIDTHS_UNICODE_VERSION, WIDTH_AMBIGUOUS
}
pub(crate) use {map::CharMap, table::*};

// The ambiguous flag stays out of the nibble that holds the cells.
const _: () = assert!(WIDTH_AMBIGUOUS & 0x0F == 0);
