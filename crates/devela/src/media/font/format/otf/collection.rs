//
//! Defines [`OtfCollection`].
//
// <https://learn.microsoft.com/en-us/typography/opentype/spec/otff#font-collections>

use super::define::{u16_at, u32_at};
use crate::{Otf, OtfError, is};

/// The bytes before the offsets of the fonts.
const HEADER_LEN: usize = 12;

#[doc = crate::_tags!(font codec)]
/// Several fonts in one file, usually named `.ttc` or `.otc`.
#[doc = crate::_doc_meta!{
    location("media/font", struct OtfCollection),
    test_size_of(OtfCollection<'_> = {
        64: 32 align 8, 32: 16 align 4, 16a1: 8 align 1, 16a2: 8 align 2,
    }; niche Option),
}]
/// Its fonts can share tables, and each one is read as an [`Otf`].
///
/// # Examples
/// ```
/// use devela::{Otf, OtfCollection, OtfError};
///
/// /// Reads a lone font, or one of those in a collection.
/// fn open(data: &[u8], index: u32) -> Result<Otf<'_>, OtfError> {
///     match OtfCollection::parse(data) {
///         Ok(collection) => collection.font(index),
///         Err(OtfError::NotCollection) => Otf::parse(data),
///         Err(error) => Err(error),
///     }
/// }
/// assert_eq!(open(b"", 0).unwrap_err(), OtfError::NotSfnt);
/// ```
#[must_use]
#[derive(Clone, Copy, Debug)]
pub struct OtfCollection<'a> {
    /// The whole file: table offsets count from its start.
    data: &'a [u8],
    /// Where the table directory of each font starts, a `u32` each.
    offsets: &'a [u8],
}

impl<'a> OtfCollection<'a> {
    /// Reads the header of the collection in `data`.
    ///
    /// Each font gets checked when it's asked for, with [`font`][Self::font].
    ///
    /// # Errors
    /// - [`OtfError::NotCollection`] if `data` doesn't start like one.
    /// - [`OtfError::Unsupported`] for a version of the header past `2`.
    /// - [`OtfError::Truncated`] if `data` ends before the header does.
    pub const fn parse(data: &'a [u8]) -> Result<Self, OtfError> {
        let [b't', b't', b'c', b'f', ..] = *data else {
            return Err(OtfError::NotCollection);
        };
        // the second version adds a signature after the offsets
        let Some(version) = u16_at(data, 4) else { return Err(OtfError::Truncated) };
        is! { !matches!(version, 1 | 2), return Err(OtfError::Unsupported) }
        let Some(count) = u32_at(data, 8) else { return Err(OtfError::Truncated) };
        // in `u64` since it can overflow a 16 or 32-bit `usize`
        let len = count as u64 * 4;
        is! { HEADER_LEN as u64 + len > data.len() as u64, return Err(OtfError::Truncated) }
        let (_, rest) = data.split_at(HEADER_LEN);
        let (offsets, _) = rest.split_at(len as usize);
        Ok(Self { data, offsets })
    }

    /// Returns the number of fonts.
    #[must_use]
    pub const fn font_count(&self) -> u32 {
        (self.offsets.len() / 4) as u32
    }

    /// Reads the font at `index`, checking it as [`Otf::parse`] does.
    ///
    /// # Errors
    /// [`OtfError::MissingFont`] if `index` is not below
    /// [`font_count`][Self::font_count], and what [`Otf::parse`] returns
    /// for a font that can't be read.
    pub const fn font(&self, index: u32) -> Result<Otf<'a>, OtfError> {
        is! { index >= self.font_count(), return Err(OtfError::MissingFont) }
        let Some(start) = u32_at(self.offsets, index as usize * 4) else {
            return Err(OtfError::Truncated);
        };
        Otf::parse_at(self.data, start)
    }
}
