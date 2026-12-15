//
//! Defines the [`Translit`] namespace.
//

#[doc = crate::_tags!(text namespace)]
/// Lossy text transliteration utilities.
#[doc = crate::_doc_meta!{
    location("text", struct Translit),
}]
/// Provides small, mostly `const` mappings
/// from Unicode scalars to simpler textual approximations.
///
/// # Features
/// The ASCII approximations need the `translit` feature, because of the size
/// of their tables. Superscripts and subscripts are always available.
#[derive(Debug)]
pub struct Translit;
