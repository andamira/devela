//
#![doc = crate::_DOC_ERROR_TEXT!()] // public
#![doc = crate::_doc!(modules: crate::error; text)]
#![doc = crate::_doc!(flat:"error")]
#![doc = crate::_doc!(hr)]
//
// TOC
// - individual text-related error types:
//   - InteriorNul
//   - InvalidChar
//   - InvalidUtf8
// - full composite errors:
//   - TextResult
//   - TextError

use crate::{_tags, Boundary1d, DOC_MISMATCHED_CAPACITY, MismatchedCapacity, define_error};
use ::core::str::Utf8Error; // replaced with InvalidUtf8

/* individual errors */

define_error! { individual: pub struct InteriorNul(pub usize);
    +location: "error/text",
    +tag: _tags!(text error),

    DOC_INTERIOR_NUL =
        "An interior NUL byte was found where NUL-terminated text was required.",
    self+f => write!(f, "Interior NUL byte at index {}.", self.0)
}

define_error! { individual: pub struct InvalidChar(char);
    +location: "error/text",
    +test_size_of(4|32; niche Option),
    +tag: _tags!(text error),

    DOC_INVALID_CHAR = "An invalid given character was found.",
    self+f => write!(f, "An invalid {:?} character was found.", self.0)
}

define_error! { individual:
    pub struct InvalidUtf8 {
        /// The index in the given string up to which valid UTF-8 was verified.
        pub valid_up_to: usize,
        /// The length of the error in bytes, if known.
        pub error_len: Option<usize>,
    }
    +location: "error/text",
    +test_size_of(#[cfg(target_pointer_width = "32")] 12|96; niche Option),
    +test_size_of(#[cfg(target_pointer_width = "64")] 24|192; niche Option),
    +tag: _tags!(string error),

    DOC_INVALID_UTF8 = "Invalid UTF-8 found while interpreting a byte sequence.\n\n
This is basically a replication of `core::str::`[`Utf8Error`]`.",
    self+f => if let Some(len) = self.error_len {
        write!(f, "Invalid UTF-8, valid up to: {}, len: {len}", self.valid_up_to)
    } else { write!(f, "Invalid UTF-8, valid up to: {}", self.valid_up_to) }
}
#[rustfmt::skip]
impl From<Utf8Error> for InvalidUtf8 { fn from(f: Utf8Error) -> Self { Self::from_utf8_error(f) } }
impl InvalidUtf8 {
    /// Converts `core::str`[`Utf8Error`] to [`InvalidUtf8`] in compile-time.
    #[must_use]
    pub const fn from_utf8_error(from: Utf8Error) -> InvalidUtf8 {
        let (valid_up_to, error_len) = (from.valid_up_to(), from.error_len());
        InvalidUtf8 { valid_up_to, error_len }
    }
}

/* composite errors */

#[cfg(target_pointer_width = "16")]
crate::test_size_of!(const TextError = 7|56; niche Option);

define_error! { composite: fmt(f)
    #[doc = crate::_tags!(text error_composite)]
    /// An error composite of [`InteriorNul`] + [`InvalidChar`] + [`InvalidUtf8`]
    /// + [`MismatchedCapacity`].
    #[doc = crate::_doc_meta!{
        location("error/text", enum InvalidText),
        #[cfg(target_pointer_width = "32")]
        test_size_of(InvalidText = 20|160; niche Option),
        #[cfg(target_pointer_width = "64")]
        test_size_of(InvalidText = 40|320; niche Option),
    }]
    /// Used in methods of:
    /// [`StringNonNul`][crate::StringNonNul], and `StringU*`.
    pub enum InvalidText {
        +tag: _tags!(text),
        DOC_INTERIOR_NUL: +const InteriorNul(i|0: usize) => InteriorNul(*i),

        +tag: _tags!(text),
        DOC_INVALID_CHAR: +const
            Char(c|0: char) => InvalidChar(*c),

        +tag: _tags!(text),
        DOC_INVALID_UTF8: +const
            Utf8 {
                #[doc = ""] valid_up_to: usize,
                #[doc = ""] error_len: Option<usize>
            } => InvalidUtf8 { valid_up_to: *valid_up_to, error_len: *error_len },

        +tag: _tags!(data),
        DOC_MISMATCHED_CAPACITY: +const MismatchedCapacity {
            /// Which boundary of the capacity constraint applies.
            bound: Boundary1d,
            /// The value involved in the capacity check, if known.
            value: Option<usize>,
            /// The capacity limit involved in the check, if known.
            limit: Option<usize>
        } => MismatchedCapacity { bound: *bound, value: *value, limit: *limit },
    }
}
#[rustfmt::skip]
impl From<Utf8Error> for InvalidText { fn from(f: Utf8Error) -> Self { Self::from_utf8_error(f) } }
impl InvalidText {
    /// Converts `core::str`[`Utf8Error`] to [`InvalidText::Utf8`] in compile-time.
    #[must_use]
    pub const fn from_utf8_error(from: Utf8Error) -> InvalidText {
        let (valid_up_to, error_len) = (from.valid_up_to(), from.error_len());
        InvalidText::Utf8 { valid_up_to, error_len }
    }
}

// TODO:
pub use full_composite::*;
mod full_composite {
    use super::*;
    use crate::{DOC_ELEMENT_NOT_FOUND, ElementNotFound};

    #[doc = crate::_tags!(text result)]
    /// A text-related result.
    pub type TextResult<T> = crate::Result<T, TextError>;

    define_error! { composite: fmt(f)
        +tag: _tags!(text error_composite),

        /// A text-related composite error.
        #[doc = crate::_doc_meta!{
            location("error/text"),
            #[cfg(target_pointer_width = "16")]
            test_size_of(TextError = 7|56; niche Option),
            #[cfg(target_pointer_width = "32")]
            test_size_of(TextError = 20|160; niche Option),
            #[cfg(target_pointer_width = "64")]
            test_size_of(TextError = 40|320; niche Option),
        }]
        #[non_exhaustive]
        pub enum TextError {
            DOC_ELEMENT_NOT_FOUND: +const
                ElementNotFound => ElementNotFound,

            DOC_INTERIOR_NUL: +const
                InteriorNul(i|0: usize) => InteriorNul(*i),

            DOC_INVALID_CHAR: +const
                InvalidChar(c|0: char) => InvalidChar(*c),

            DOC_INVALID_UTF8: +const
                InvalidUtf8 {
                    /// The index in the given string up to which valid UTF-8 was verified.
                    valid_up_to: usize,
                    /// The length of the error in bytes, if known.
                    error_len: Option<usize>
                }
                => InvalidUtf8 { valid_up_to: *valid_up_to, error_len: *error_len },

            DOC_MISMATCHED_CAPACITY: +const MismatchedCapacity {
                /// Which boundary of the capacity constraint applies.
                bound: Boundary1d,
                /// The value involved in the capacity check, if known.
                value: Option<usize>,
                /// The capacity limit involved in the check, if known.
                limit: Option<usize>
            } => MismatchedCapacity { bound: *bound, value: *value, limit: *limit },
        }
    }
    define_error! { composite: from(f): InvalidText, for: TextError {
        InteriorNul(i) => InteriorNul(i),
        Char(c) => InvalidChar(c),
        Utf8 { valid_up_to, error_len } => InvalidUtf8 { valid_up_to, error_len },
        MismatchedCapacity { bound,  value, limit } => MismatchedCapacity { bound, value, limit },
    }}
}
