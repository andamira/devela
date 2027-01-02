//
//! Defines text wrapping types.
//

use crate::{_impl_init, ConstInit, is};
use crate::{TextCost, TextCursor, TextIndex, TextLayoutSpan, TextUnit};
use crate::{TextSegment, TextSegmentKind};
use {TextBreakKind as Break, TextSegmentKind as Kind};

#[doc = crate::_tags!(text layout)]
/// Reason why a wrapped text line ended.
#[doc = crate::_doc_meta!{
    location("text/layout", enum TextBreakKind),
    test_size_of2(TextBreakKind = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TextBreakKind {
    #[doc = crate::_tags!(init)]
    /// The line ended between segments.
    #[default]
    Between,

    /// The line ended by splitting a segment.
    Inside,

    /// The line ended because of an explicit hard break.
    Hard,
}
_impl_init![Self::Between => TextBreakKind];

#[doc = crate::_tags!(text layout)]
/// A wrapped visual text line.
#[doc = crate::_doc_meta!{
    location("text/layout", struct TextLine),
    test_size_of2(TextLine = {
        64: 24 align 4, 32: 24 align 4, 16a1: 18 align 1, 16a2: 20 align 2,
    }; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextLine {
    /// Covered source range and consumed inline extent.
    pub span: TextLayoutSpan,

    /// Continuation point, if more content remains.
    pub carry: Option<TextCursor>,

    /// How this line ended.
    pub break_kind: TextBreakKind,
}
_impl_init![Self::INIT => TextLine];

impl TextLine {
    /// An empty line.
    pub const INIT: Self = Self {
        span: TextLayoutSpan::INIT,
        carry: None,
        break_kind: Break::Between,
    };
    /// Creates a wrapped text line.
    #[must_use]
    pub const fn new(
        span: TextLayoutSpan,
        carry: Option<TextCursor>,
        break_kind: TextBreakKind,
    ) -> Self {
        Self { span, carry, break_kind }
    }
}

#[doc = crate::_tags!(text layout iterator)]
/// Iterates wrapped visual lines over text segments.
#[doc = crate::_doc_meta!{
    location("text/layout", struct TextWrapIter),
    test_size_of2(TextWrapIter = {
        64: 40 align 8, 32: 24 align 4, 16a1: 15 align 1, 16a2: 16 align 2,
    }; niche Option),
}]
///
/// `TextWrapIter` applies simple prose wrapping over semantic segments,
/// deciding one line at a time:
/// - each line ends at its cheapest glue that fits, the latest among equals,
///   so with equal costs every line is filled as much as possible;
/// - negative costs count as zero: a bonus needs something to be weighed
///   against, such as the unused width a whole-paragraph search measures;
/// - glue at [`TextCost::MAX`] is never a line end;
/// - glue vanishes at line ends, and its units count only between boxes;
/// - hard breaks force a line end.
///
/// When no glue fits, the line ends between adjacent boxes, then inside a box
/// whose range length equals its units, and otherwise the box overflows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextWrapIter<'a> {
    segments: &'a [TextSegment],
    cursor: usize,
    width: TextUnit,
    split: Option<TextIndex>,
}

impl<'a> TextWrapIter<'a> {
    /// Creates a text wrapping iterator.
    #[must_use]
    pub const fn new(segments: &'a [TextSegment], width: TextUnit) -> Self {
        Self { segments, cursor: 0, width, split: None }
    }

    /// Returns the current segment cursor.
    #[must_use]
    pub const fn cursor(&self) -> usize {
        self.cursor
    }
    /// Returns the wrapping width.
    #[must_use]
    pub const fn width(&self) -> TextUnit {
        self.width
    }
    /// Returns whether a segment is currently being split across lines.
    #[must_use]
    pub const fn is_splitting(&self) -> bool {
        self.split.is_some()
    }

    /// Computes the next wrapped visual line.
    ///
    /// Advances the internal segment cursor and returns the next [`TextLine`],
    /// or `None` when no further line can be produced.
    ///
    /// The returned line records the covered source range,
    /// consumed inline units, continuation cursor, and break kind.
    ///
    /// This performs semantic wrapping over [`TextSegment`]s.
    /// It does not shape, render, scroll, place, or interact with text.
    pub const fn next_line(&mut self) -> Option<TextLine> {
        is! { self.width == 0, return None }
        let len = self.segments.len();
        // Next segment, line start, units and end, and whether it holds a box or split piece.
        let (mut i, line_start, mut line_units, mut last_end, mut content);
        if let Some(split_start) = self.split {
            let seg = self.segments[self.cursor];
            let seg_end = seg.span.end();
            let remaining = seg_end.0 - split_start.0;
            let take = if remaining > self.width { self.width } else { remaining };
            let split_end = TextIndex(split_start.0 + take);
            line_start = split_start;
            line_units = take;
            last_end = split_end;
            content = true;
            if remaining > self.width {
                self.split = Some(split_end);
                let span = TextLayoutSpan::new(line_start, split_end, take);
                return Some(TextLine::new(span, Some(TextCursor::new(split_end)), Break::Inside));
            }
            self.split = None;
            self.cursor += 1;
            i = self.cursor;
            if line_units == self.width {
                let carry = is! { i < len, Some(TextCursor::new(last_end)), None };
                let span = TextLayoutSpan::new(line_start, last_end, line_units);
                return Some(TextLine::new(span, carry, Break::Between));
            }
        } else {
            while self.cursor < len && self.segments[self.cursor].kind.is_glue() {
                self.cursor += 1;
            }
            is! { self.cursor >= len, return None }
            i = self.cursor;
            line_start = self.segments[i].span.start();
            line_units = 0;
            last_end = line_start;
            content = false;
        }
        // The glue run after the last box: its first index and total units.
        let (mut in_glue, mut glue_at, mut glue_units) = (false, i, 0);
        // The best line end so far: glue index, line units and end, cost.
        let mut best: Option<(usize, TextUnit, TextIndex, TextCost)> = None;
        while i < len {
            let seg = self.segments[i];
            match seg.kind {
                Kind::HardBreak => {
                    self.cursor = i + 1;
                    let next = TextCursor::new(seg.span.end());
                    let carry = is! { self.cursor < len, Some(next), None };
                    let span = TextLayoutSpan::new(line_start, last_end, line_units);
                    return Some(TextLine::new(span, carry, Break::Hard));
                }
                Kind::Glue => {
                    if !in_glue {
                        (in_glue, glue_at, glue_units) = (true, i, 0);
                        if content && seg.cost < TextCost::MAX {
                            let cost = is! { seg.cost < 0, 0, seg.cost };
                            let better = match best {
                                Some((_, _, _, best)) => cost <= best,
                                None => true,
                            };
                            is! { better, best = Some((i, line_units, last_end, cost)) }
                        }
                    }
                    glue_units += seg.span.units;
                    i += 1;
                }
                Kind::Box => {
                    let needed = is! { in_glue && content, glue_units, 0 } + seg.span.units;
                    if line_units + needed <= self.width {
                        line_units += needed;
                        last_end = seg.span.end();
                        (content, in_glue) = (true, false);
                        i += 1;
                    } else if let Some((at, units, end, _)) = best {
                        self.cursor = at;
                        let span = TextLayoutSpan::new(line_start, end, units);
                        let cursor = TextCursor::new(end);
                        return Some(TextLine::new(span, Some(cursor), Break::Between));
                    } else if content {
                        // No glue fits: end between this box and the previous one.
                        self.cursor = is! { in_glue, glue_at, i };
                        let span = TextLayoutSpan::new(line_start, last_end, line_units);
                        let cursor = TextCursor::new(last_end);
                        return Some(TextLine::new(span, Some(cursor), Break::Between));
                    } else if can_split_by_unit(seg) {
                        let take = self.width;
                        let split_end = TextIndex(seg.span.start().0 + take);
                        self.split = Some(split_end);
                        self.cursor = i;
                        let span = TextLayoutSpan::new(seg.span.start(), split_end, take);
                        let cursor = TextCursor::new(split_end);
                        return Some(TextLine::new(span, Some(cursor), Break::Inside));
                    } else {
                        // If the segment cannot be split by simple unit/index arithmetic,
                        // keep it whole. This may produce an over-wide line,
                        // but preserves correct source ranges.
                        line_units = seg.span.units;
                        last_end = seg.span.end();
                        i += 1;
                        break;
                    }
                }
            }
        }
        self.cursor = i;
        let carry = if self.cursor < len || self.split.is_some() {
            Some(TextCursor::new(last_end))
        } else {
            None
        };
        let span = TextLayoutSpan::new(line_start, last_end, line_units);
        Some(TextLine::new(span, carry, Break::Between))
    }
}

impl Iterator for TextWrapIter<'_> {
    type Item = TextLine;
    fn next(&mut self) -> Option<Self::Item> {
        self.next_line()
    }
}

const fn can_split_by_unit(seg: TextSegment) -> bool {
    seg.span.end().0 - seg.span.start().0 == seg.span.units
}
