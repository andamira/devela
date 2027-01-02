//
#![doc = crate::_DOC_TEXT_METRIC!()] // public
#![doc = crate::_doc!(modules: crate::text; metric)]
#![doc = crate::_doc!(flat:"text")]
#![doc = crate::_doc!(hr)]
//!
//! Defines the primitive quantities, indices, cursors, ranges, and positions
//! used to address text-oriented sequences and measure inline space.
//!
//! These types do not prescribe whether a sequence is indexed by
//! bytes, Unicode scalars, graphemes, or layout symbols.
//! That interpretation belongs to the consuming abstraction.
//

use crate::{_impl_init, Char, is, whilst};

#[doc = crate::_tags!(text)]
/// Basic text-domain unit.
#[doc = crate::_doc_meta!{
    location("text/metric", type TextUnit),
    test_size_of2(TextUnit = {
        64: 4 align 4, 32: 4 align 4, 16a1: 4 align 1, 16a2: 4 align 2,
    }; niche !Option),
}]
/// `TextUnit` is the base primitive quantity used by text-related abstractions.
///
/// Depending on context, it may represent:
/// - positional magnitude in a text sequence
/// - inline extent or consumed space during layout
/// - other caller-defined text quantities
///
/// It has no inherent physical meaning and does not correspond directly to pixels,
/// glyphs, or characters unless a downstream layer defines that interpretation.
///
/// More specific wrappers such as [`TextIndex`] refine this primitive into a stricter role.
pub type TextUnit = u32;

#[doc = crate::_tags!(text layout)]
/// Price of a layout choice, such as ending a line at a given place.
#[doc = crate::_doc_meta!{
    location("text/metric", type TextCost),
    test_size_of2(TextCost = {
        64: 2 align 2, 32: 2 align 2, 16a1: 2 align 1, 16a2: 2 align 2,
    }; niche !Option),
}]
/// Lower is preferred. Zero is neutral and negative values are bonuses.
/// [`TextCost::MAX`] forbids the choice.
///
/// Costs are relative: they only mean something compared with each other,
/// within the same set of rules.
pub type TextCost = i16;

#[must_use]
#[doc = crate::_tags!(text layout)]
/// Position within a caller-defined text-oriented sequence.
#[doc = crate::_doc_meta!{
    location("text/metric", struct TextIndex),
    test_size_of2(TextIndex = {
        64: 4 align 4, 32: 4 align 4, 16a1: 4 align 1, 16a2: 4 align 2,
    }; niche !Option),
}]
/// The sequence may represent bytes, Unicode scalars, graphemes, layout symbols,
/// or other text-derived units chosen by the caller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TextIndex(pub u32);
_impl_init![Self(0) => TextIndex];

// pub struct TextOffset(pub i32); // MAYBE

#[rustfmt::skip]
impl TextIndex {
    /// Creates a new text index.
    pub const fn new(value: u32) -> Self { Self(value) }

    /// Returns the next index.
    /// # Panics
    /// Panics on overflow.
    pub const fn next(self) -> Self { Self(self.0 + 1) }
    /// Returns the next index, or `None` on overflow.
    pub const fn checked_next(self) -> Option<Self> {
        match self.0.checked_add(1) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }
    /// Converts to `usize` for indexing slices.
    pub const fn as_usize(self) -> usize { self.0 as usize }
}

#[must_use]
#[doc = crate::_tags!(text)]
/// Continuation point within a caller-defined text traversal.
#[doc = crate::_doc_meta!{
    location("text/metric", struct TextCursor),
    test_size_of2(TextCursor = {
        64: 4 align 4, 32: 4 align 4, 16a1: 4 align 1, 16a2: 4 align 2,
    }; niche !Option),
}]
/// A `TextCursor` marks where a text-oriented process should resume.
///
/// The underlying sequence may represent bytes, Unicode scalars, graphemes,
/// layout symbols, or other caller-defined text units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TextCursor {
    /// Index of the next element in the traversal sequence.
    pub index: TextIndex,
}
_impl_init![Self::new_prim(0) => TextCursor];

impl TextCursor {
    /// Creates a new cursor at the given index.
    pub const fn new(index: TextIndex) -> Self {
        Self { index }
    }
    /// Creates a new cursor at the given primitive index.
    pub const fn new_prim(index: TextUnit) -> Self {
        Self { index: TextIndex(index) }
    }
}

#[must_use]
#[doc = crate::_tags!(text quant)]
/// A half-open range within a caller-defined text-oriented sequence.
#[doc = crate::_doc_meta!{
    location("text/metric", struct TextRange),
    test_size_of2(TextRange = {
        64: 8 align 4, 32: 8 align 4, 16a1: 8 align 1, 16a2: 8 align 2,
    }; niche !Option),
}]
/// `TextRange` covers the interval `[start, end)`,
/// including `start` and excluding `end`.
///
/// The underlying sequence may represent bytes, Unicode scalars, graphemes,
/// layout symbols, or other caller-defined text units.
///
/// Empty ranges are valid and satisfy `start == end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextRange {
    /// The first index included in the range.
    pub start: TextIndex,
    /// The first index excluded from the range.
    pub end: TextIndex,
}
_impl_init![Self::from_prim(0, 0) => TextRange];
impl TextRange {
    /// Creates a new half-open range from text indices.
    /// # Panics
    /// Panics if `start > end`.
    pub const fn new(start: TextIndex, end: TextIndex) -> Self {
        assert!(start.0 <= end.0, "TextRange requires start <= end");
        Self { start, end }
    }
    /// Creates a range from primitive indices.
    /// # Panics
    /// Panics if `start > end`.
    pub const fn from_prim(start: TextUnit, end: TextUnit) -> Self {
        Self::new(TextIndex(start), TextIndex(end))
    }
    /// Creates some range from a start index and a length, or `None` on overflow.
    pub const fn from_start_len(start: TextIndex, len: TextUnit) -> Option<Self> {
        match start.0.checked_add(len) {
            Some(end) => Some(Self { start, end: TextIndex(end) }),
            None => None,
        }
    }

    /// Returns `true` if the range is empty.
    pub const fn is_empty(self) -> bool {
        self.start.0 == self.end.0
    }
    /// Returns the range length in sequence units.
    pub const fn len(self) -> TextUnit {
        self.end.0 - self.start.0
    }
}

#[must_use]
#[doc = crate::_tags!(text)]
/// The line and column of a position in a text.
#[doc = crate::_doc_meta!{
    location("text/metric", struct TextLineColumn),
    test_size_of2(TextLineColumn = {
        64: 8 align 4, 32: 8 align 4, 16a1: 8 align 1, 16a2: 8 align 2,
    }; niche !Option),
}]
/// Both count from 1, as compilers and editors report them.
///
/// [`locate`][Self::locate] counts the column in Unicode scalars,
/// not in bytes, graphemes, or terminal cells. A tab counts as one.
///
/// A line ends with `\n`, `\r\n`, or a lone `\r`,
/// the same as for `TextScanner::next_line`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TextLineColumn {
    /// The line number, starting at 1.
    pub line: u32,
    /// The column number, starting at 1.
    pub column: u32,
}
_impl_init![Self { line: 1, column: 1 } => TextLineColumn];
crate::impl_trait![fmt::Display for TextLineColumn |self, f|
    write!(f, "{}:{}", self.line, self.column)
];

impl TextLineColumn {
    /// Returns the line and column of the byte at index `at`.
    ///
    /// An `at` inside a multibyte character gives the position of that character,
    /// and one beyond the end of `bytes` is taken as the end.
    ///
    /// It reads `bytes` from the start on each call,
    /// so it's meant for an occasional position, like that of an error.
    ///
    /// # Example
    /// ```
    /// # use devela::{TextIndex, TextLineColumn};
    /// let text = "ñ = 1\nb = ?";
    /// let pos = TextLineColumn::locate(text.as_bytes(), TextIndex(11));
    /// assert_eq!((pos.line, pos.column), (2, 5));
    /// ```
    pub const fn locate(bytes: &[u8], at: TextIndex) -> Self {
        let mut end = at.as_usize();
        is! { end > bytes.len(), end = bytes.len() }
        let (mut line, mut column) = (1u32, 1u32);
        whilst! { i in 0..end; {
            let byte = bytes[i];
            // the `\r` of a `\r\n` doesn't end the line by itself
            let lone_cr = byte == b'\r' && (i + 1 == bytes.len() || bytes[i + 1] != b'\n');
            if byte == b'\n' || lone_cr {
                line = line.saturating_add(1);
                column = 1;
            } else if Char(byte).is_utf8_boundary() {
                column = column.saturating_add(1);
            }
        }}
        // inside a character, its first byte has already been counted
        if end < bytes.len() && Char(bytes[end]).is_utf8_continuation() && column > 1 {
            column -= 1;
        }
        Self { line, column }
    }
}

#[cfg(test)]
mod _test {
    use crate::{TextIndex, TextLineColumn};

    const fn locate(text: &[u8], at: u32) -> (u32, u32) {
        let pos = TextLineColumn::locate(text, TextIndex(at));
        (pos.line, pos.column)
    }

    #[test]
    fn line_column() {
        assert_eq!(locate(b"", 0), (1, 1));
        assert_eq!(locate(b"ab\ncd", 0), (1, 1));
        assert_eq!(locate(b"ab\ncd", 2), (1, 3)); // the newline itself
        assert_eq!(locate(b"ab\ncd", 3), (2, 1));
        assert_eq!(locate(b"ab\ncd", 5), (2, 3)); // the end
        assert_eq!(locate(b"ab\ncd", 99), (2, 3)); // beyond the end
        assert_eq!(locate(b"ab\n", 3), (2, 1));
        assert_eq!(locate(b"\tx", 1), (1, 2));
    }
    #[test]
    fn line_column_line_endings() {
        let text = b"a\r\nb\rc\n";
        assert_eq!(locate(text, 1), (1, 2)); // `\r` of `\r\n`
        assert_eq!(locate(text, 2), (1, 3)); // `\n` of `\r\n`
        assert_eq!(locate(text, 3), (2, 1));
        assert_eq!(locate(text, 5), (3, 1)); // after a lone `\r`
        assert_eq!(locate(text, 7), (4, 1));
        assert_eq!(locate(b"a\r", 2), (2, 1));
    }
    #[test]
    fn line_column_multibyte() {
        let text = "ñ€𝄞x".as_bytes();
        let columns = [1, 1, 2, 2, 2, 3, 3, 3, 3, 4, 5];
        for (at, column) in columns.into_iter().enumerate() {
            assert_eq!(locate(text, at as u32), (1, column), "at {at}");
        }
        // a stray continuation byte doesn't go back to the previous line
        assert_eq!(locate(b"\n\x80", 1), (2, 1));
    }
    #[test]
    #[cfg(feature = "parse")]
    fn line_column_agrees_with_the_scanner() {
        let text = "a\n\nbb\r\nc\rd";
        let mut scanner = crate::TextScanner::new(text);
        let mut line = 0;
        loop {
            let at = scanner.pos();
            if scanner.next_line().is_none() {
                break;
            }
            line += 1;
            assert_eq!(locate(text.as_bytes(), at.0), (line, 1));
        }
        assert_eq!(line, 5);
    }

    const _: () = {
        let (line, column) = locate(b"a\nbc", 3);
        assert!(line == 2 && column == 2);
    };
}
