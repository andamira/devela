//
//! Defines [`TermelText`] and [`TermelSpan`].
//!
//! What a grid needs from the value and the metadata of its cells,
//! to write and render text cluster by cluster.
//
// TOC
// - trait TermelText
// - trait TermelSpan
// - impls

#[cfg(feature = "grapheme")]
use crate::{GraphemeNonNul, GraphemeU8};
use crate::{TermelMeta, char7, char8, char16, charu, charu_niche, unwrap};

#[doc = crate::_tags!(term text)]
/// The textual value of a terminal cell: a scalar, or a grapheme cluster.
#[doc = crate::_doc_meta!{
    location("sys/os/term/grid", trait TermelText),
}]
/// Implemented for scalars, which hold clusters of one scalar of their range:
/// `char`, [`charu`], [`charu_niche`], [`char16`], [`char8`] and [`char7`].
/// And for grapheme clusters up to `CAP` bytes (with `grapheme`):
/// `GraphemeU8<CAP>` and `GraphemeNonNul<CAP>`.
///
/// A value must be `Copy`, like the cells of a grid,
/// so clusters of any length stay out (`GraphemeString`).
pub trait TermelText: Copy {
    /// The value of a blank cell: a space.
    const BLANK: Self;

    /// The value written in place of a cluster it can't hold:
    /// U+FFFD `�` if it can hold it, or `?`.
    const REPLACEMENT: Self;

    /// Returns a value holding the whole `cluster`, or `None` if it can't.
    fn from_cluster(cluster: &str) -> Option<Self>;

    /// Returns the text of the value, encoding it in `buf` if needed.
    fn as_text<'a>(&'a self, buf: &'a mut [u8; 4]) -> &'a str;
}

#[doc = crate::_tags!(term layout)]
/// What a terminal cell's metadata says about the columns it starts.
#[doc = crate::_doc_meta!{
    location("sys/os/term/grid", trait TermelSpan),
}]
/// `()` makes every cell one column wide. [`TermelMeta`] lets a cell start a
/// cluster of several columns, followed by continuation cells.
pub trait TermelSpan: Copy {
    /// Returns the columns this cell starts: its width, or 0 for a continuation.
    fn span(&self) -> u8;
}

/* impls */

/// Returns the scalar of a cluster of exactly one scalar.
const fn single_scalar(cluster: &str) -> Option<charu> {
    match charu::from_str_with_len(cluster) {
        Some((c, len)) if len as usize == cluster.len() => Some(c),
        _ => None,
    }
}

impl TermelText for char {
    const BLANK: Self = ' ';
    const REPLACEMENT: Self = '\u{FFFD}';

    /// Returns the scalar of a cluster of exactly one scalar.
    fn from_cluster(cluster: &str) -> Option<Self> {
        Some(single_scalar(cluster)?.to_char())
    }
    fn as_text<'a>(&'a self, buf: &'a mut [u8; 4]) -> &'a str {
        self.encode_utf8(buf)
    }
}

macro_rules! impl_termel_text_for_utf8_scalar {
    ($($t:ty),+) => { $(
        impl TermelText for $t {
            const BLANK: Self = <$t>::from_char(' ');
            const REPLACEMENT: Self = <$t>::from_char('\u{FFFD}');

            /// Returns the scalar of a cluster of exactly one scalar.
            fn from_cluster(cluster: &str) -> Option<Self> {
                Some(<$t>::from_char(single_scalar(cluster)?.to_char()))
            }
            fn as_text<'a>(&'a self, buf: &'a mut [u8; 4]) -> &'a str {
                self.as_str_into(buf)
            }
        }
    )+ };
}
impl_termel_text_for_utf8_scalar![charu, charu_niche];

macro_rules! impl_termel_text_for_narrow_scalar {
    ($($t:ty: $replacement:literal),+) => { $(
        impl TermelText for $t {
            const BLANK: Self = unwrap![ok <$t>::try_from_char(' ')];
            const REPLACEMENT: Self = unwrap![ok <$t>::try_from_char($replacement)];

            /// Returns the scalar of a cluster of exactly one scalar, if in range.
            fn from_cluster(cluster: &str) -> Option<Self> {
                <$t>::try_from_charu(single_scalar(cluster)?).ok()
            }
            fn as_text<'a>(&'a self, buf: &'a mut [u8; 4]) -> &'a str {
                self.to_char().encode_utf8(buf)
            }
        }
    )+ };
}
impl_termel_text_for_narrow_scalar![char16: '\u{FFFD}', char8: '?', char7: '?'];

#[cfg(feature = "grapheme")]
macro_rules! impl_termel_text_for_grapheme {
    ($($t:ident),+) => { $(
        impl<const CAP: usize> TermelText for $t<CAP> {
            const BLANK: Self = match Self::from_char(' ') {
                Ok(blank) if !blank.is_empty() => blank,
                _ => panic!(concat!("a ", stringify!($t), " cell needs a CAP of at least 1")),
            };
            const REPLACEMENT: Self = match Self::from_char('\u{FFFD}') {
                Ok(r) if !r.is_empty() => r,
                _ => match Self::from_char('?') {
                    Ok(r) if !r.is_empty() => r,
                    _ => panic!(concat!("a ", stringify!($t), " cell needs a CAP of at least 1")),
                },
            };

            /// Returns the cluster if it fits in `CAP` bytes.
            fn from_cluster(cluster: &str) -> Option<Self> {
                if cluster.is_empty() || cluster.len() > CAP {
                    return None;
                }
                Self::from_str(cluster).ok().filter(|g| g.len() == cluster.len())
            }
            fn as_text<'a>(&'a self, _buf: &'a mut [u8; 4]) -> &'a str {
                self.as_str()
            }
        }
    )+ };
}
#[cfg(feature = "grapheme")]
impl_termel_text_for_grapheme![GraphemeU8, GraphemeNonNul];

impl TermelSpan for () {
    fn span(&self) -> u8 {
        1
    }
}
impl TermelSpan for TermelMeta {
    /// An origin starts its width, a continuation none, and an unoccupied cell one.
    fn span(&self) -> u8 {
        match (self.width(), self.is_continuation()) {
            (Some(width), _) => width,
            (None, true) => 0,
            (None, false) => 1,
        }
    }
}
