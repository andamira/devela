//
//! Defines [`GraphemeIter`], an owned grapheme boundary iterator.
//
// TOC
// - struct GraphemeIter
// - impl over charu
// - impl over char

use crate::{
    GraphemeBoundary, GraphemeMachine, GraphemeNonNul, GraphemeU8, IteratorFused, PhantomData,
    StringNonNul, StringU8, charu, is, slice, unwrap,
};

#[doc = crate::_tags!(text iterator)]
/// Owns grapheme segmentation state while scanning a string slice.
#[doc = crate::_doc_meta!{
    location("text/unicode/grapheme", struct GraphemeIter),
    #[cfg(target_pointer_width = "32")]
    test_size_of(GraphemeIter<'_, char> = 12|96; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(GraphemeIter<'_, char> = 24|192; niche Option),
}]
///
/// This is the ergonomic single-buffer counterpart to [`GraphemeScanner`][crate::GraphemeScanner].
/// Use `GraphemeScanner` when a caller-provided [`GraphemeMachine`] must
/// continue across multiple input buffers.
///
/// For scalar-level iteration see [`CharIter`][crate::CharIter].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GraphemeIter<'a, C = char> {
    machine: GraphemeMachine,
    remain: &'a str,
    _char: PhantomData<C>,
}

impl<'a> GraphemeIter<'a, charu> {
    /// Creates a new grapheme iterator over `string`.
    #[must_use]
    pub const fn new_charu(string: &'a str) -> Self {
        Self {
            machine: GraphemeMachine::new(),
            remain: string,
            _char: PhantomData,
        }
    }
    /// Returns the next code point and its grapheme boundary action.
    pub const fn next(&mut self) -> Option<(GraphemeBoundary, charu)> {
        let (next, len) = unwrap![some? charu::from_str_with_len(self.remain)];
        let action = self.machine.next_charu(next);
        self.remain = slice![str self.remain, len as usize, ..];
        Some((action, next))
    }
    /// Returns the remaining unscanned string slice.
    #[must_use]
    pub const fn remaining(&self) -> &'a str {
        self.remain
    }
    /// Returns the current segmentation machine state.
    #[must_use]
    pub const fn machine(&self) -> GraphemeMachine {
        self.machine
    }
    /// Returns the next complete grapheme cluster as a `GraphemeU8`.
    ///
    /// Returns `None` when there are no more graphemes to process.
    ///
    /// A grapheme longer than `CAP` bytes comes in pieces: each call returns
    /// as many of its scalars as fit, and the next call continues with the rest.
    /// A scalar that doesn't fit on its own (`CAP` under 4) returns `None`,
    /// leaving it and the rest of the text unread.
    ///
    /// # Panics
    /// Panics if `CAP > 255`.
    pub const fn next_grapheme_u8<const CAP: usize>(&mut self) -> Option<GraphemeU8<CAP>> {
        let mut g = StringU8::<CAP>::new();
        let mut buf = [0u8; 4];
        while let Some((ch, len)) = charu::from_str_with_len(self.remain) {
            // decide on a copy, so that the scalar starting the next cluster
            // is fed to the machine once, when it's taken
            let mut machine = self.machine;
            let boundary = machine.next_charu(ch);
            if boundary.eq(GraphemeBoundary::Split) && !g.is_empty() {
                return Some(GraphemeU8(g));
            }
            is![g.try_push_str(ch.as_str_into(&mut buf)).is_err(), break];
            self.machine = machine;
            self.remain = slice![str self.remain, len as usize, ..];
        }
        is![!g.is_empty(), Some(GraphemeU8(g)), None]
    }

    /// Returns the next complete grapheme cluster as a `GraphemeNonNul`.
    ///
    /// Returns `None` when there are no more graphemes to process.
    ///
    /// A grapheme longer than `CAP` bytes comes in pieces: each call returns
    /// as many of its scalars as fit, and the next call continues with the rest.
    /// A scalar that doesn't fit on its own (`CAP` under 4) returns `None`,
    /// leaving it and the rest of the text unread.
    pub const fn next_grapheme_nonul<const CAP: usize>(&mut self) -> Option<GraphemeNonNul<CAP>> {
        let mut g = StringNonNul::<CAP>::new();
        let mut buf = [0u8; 4];
        let mut has_content = false;
        while let Some((ch, len)) = charu::from_str_with_len(self.remain) {
            // decide on a copy, so that the scalar starting the next cluster
            // is fed to the machine once, when it's taken
            let mut machine = self.machine;
            let boundary = machine.next_charu(ch);
            if boundary.eq(GraphemeBoundary::Split) && !g.is_empty() {
                return Some(GraphemeNonNul(g));
            }
            is![g.try_push_str(ch.as_str_into(&mut buf)).is_err(), break];
            self.machine = machine;
            has_content = true;
            self.remain = slice![str self.remain, len as usize, ..];
        }
        is![has_content, Some(GraphemeNonNul(g)), None]
    }
}
impl<'a> Iterator for GraphemeIter<'a, charu> {
    type Item = (GraphemeBoundary, charu);

    fn next(&mut self) -> Option<Self::Item> {
        self.next()
    }
}
impl<'a> IteratorFused for GraphemeIter<'a, charu> {}

/* char */

impl<'a> GraphemeIter<'a, char> {
    /// Creates a new grapheme iterator over `string`.
    #[must_use]
    pub const fn new(string: &'a str) -> Self {
        Self {
            machine: GraphemeMachine::new(),
            remain: string,
            _char: PhantomData,
        }
    }
    /// Returns the next code point and its grapheme boundary action.
    pub const fn next(&mut self) -> Option<(GraphemeBoundary, char)> {
        let (next, len) = unwrap![some? charu::from_str_with_len(self.remain)];
        let action = self.machine.next_charu(next);
        self.remain = slice![str self.remain, len as usize, ..];
        Some((action, next.to_char()))
    }
    /// Returns the remaining unscanned string slice.
    #[must_use]
    pub const fn remaining(&self) -> &'a str {
        self.remain
    }
    /// Returns the current segmentation machine state.
    #[must_use]
    pub const fn machine(&self) -> GraphemeMachine {
        self.machine
    }
}

impl<'a> Iterator for GraphemeIter<'a, char> {
    type Item = (GraphemeBoundary, char);

    fn next(&mut self) -> Option<Self::Item> {
        self.next()
    }
}
impl<'a> IteratorFused for GraphemeIter<'a, char> {}
