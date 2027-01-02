//
//! Defines [`TextFit`], [`TextLayoutStep`].
//

use crate::{_impl_init, TextCursor, TextUnit};

#[doc = crate::_tags!(text layout result)]
/// Result of testing whether text fits within an inline extent.
#[doc = crate::_doc_meta!{
    location("text/layout", enum TextFit),
    test_size_of2(TextFit = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextFit {
    /// All remaining symbols were resolved; no continuation is required.
    Full,

    /// Some inline space was consumed, but continuation is still required.
    Partial,

    #[doc = crate::_tags!(init)]
    /// No inline space was consumed and continuation is still required.
    #[default]
    None,
}
_impl_init![Self::None => TextFit];

#[doc = crate::_tags!(text layout result)]
/// Result of a single text layout step.
#[doc = crate::_doc_meta!{
    location("text/layout", struct TextLayoutStep),
    test_size_of2(TextLayoutStep = {
        64: 24 align 8, 32: 20 align 4, 16a1: 12 align 1, 16a2: 14 align 2,
    }; niche Option),
}]
///
/// A layout step consumes a prefix of the symbol stream within a given inline extent,
/// and reports:
/// - how much space was used
/// - which spans were produced
/// - whether layout should continue
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextLayoutStep {
    /// Number of valid [`TextLayoutSpan`][crate::TextLayoutSpan]
    /// records written to the output buffer.
    pub span_count: usize,

    /// Total inline space consumed by this step.
    pub consumed: TextUnit,

    /// Continuation cursor, if not all symbols were consumed.
    ///
    /// `None` indicates that layout reached the end of the symbol stream.
    pub carry: Option<TextCursor>,

    /// Result of testing whether the text fit the available extent.
    pub fit: TextFit,
}
impl TextLayoutStep {
    /// Creates a new text layout step outcome.
    pub const fn new(
        span_count: usize,
        consumed: TextUnit,
        carry: Option<TextCursor>,
        fit: TextFit,
    ) -> Self {
        TextLayoutStep { span_count, consumed, carry, fit }
    }
}
_impl_init![Self::new(0, TextUnit::INIT, None, TextFit::INIT) => TextLayoutStep];
