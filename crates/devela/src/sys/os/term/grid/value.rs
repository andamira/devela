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
use crate::GraphemeU8;
use crate::TermelMeta;

#[doc = crate::_tags!(term text)]
/// The textual value of a terminal cell: a scalar, or a grapheme cluster.
#[doc = crate::_doc_meta!{
    location("sys/os/term/grid", trait TermelText),
}]
/// Implemented for `char`, which holds clusters of one scalar, and for
/// `GraphemeU8<CAP>` (with `grapheme`), which holds clusters up to `CAP` bytes.
pub trait TermelText: Copy {
    /// The value of a blank cell: a space.
    const BLANK: Self;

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

impl TermelText for char {
    const BLANK: Self = ' ';

    /// Returns the scalar of a cluster of exactly one scalar.
    fn from_cluster(cluster: &str) -> Option<Self> {
        let mut chars = cluster.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => Some(c),
            _ => None,
        }
    }
    fn as_text<'a>(&'a self, buf: &'a mut [u8; 4]) -> &'a str {
        self.encode_utf8(buf)
    }
}

#[cfg(feature = "grapheme")]
impl<const CAP: usize> TermelText for GraphemeU8<CAP> {
    const BLANK: Self = match Self::from_char(' ') {
        Ok(blank) if !blank.is_empty() => blank,
        _ => panic!("a GraphemeU8 cell needs a CAP of at least 1"),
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
