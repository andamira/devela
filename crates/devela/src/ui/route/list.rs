//
//! Defines [`RouteList`].
//
// Boundary: it only knows identities and positions.
// What each row is, its geometry and its drawing remain external.
//

use crate::{Cmp, RouteFocus, UiId, is, whilst};
use core::ops::Range;

#[doc = crate::_tags!(ui interaction)]
/// The focus and the scrolled position of a list of rows.
#[doc = crate::_doc_meta! {
    location("ui/route", struct RouteList),
    #[cfg(all(target_pointer_width = "32", target_u64_align4))]
    test_size_of(RouteList = 12|96; niche !Option),
    #[cfg(all(target_pointer_width = "32", not(target_u64_align4)))]
    test_size_of(RouteList = 16|128; niche !Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(RouteList = 16|128; niche !Option),
}]
/// Rows are known by their identity, not by their position, so the focus stays in the
/// same one when others appear or disappear, and while the list is scrolled.
///
/// The identities are given each time, in order, with how many rows fit in the view.
///
/// # Example
/// ```
/// # use devela::{RouteList, UiId};
/// let ids = [1, 2, 3, 4, 5].map(UiId::new);
/// let mut list = RouteList::new();
/// list.set_focus(&ids, 0, 3);
/// list.move_focus(&ids, 3, 3);
/// assert_eq!(list.position(&ids), Some(3));
/// assert_eq!(list.visible(ids.len(), 3), 1..4);
///
/// // without the first two rows it's still in the same one
/// assert_eq!(list.position(&ids[2..]), Some(1));
/// ```
#[must_use]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RouteList {
    focus: RouteFocus,
    first: usize,
}

impl RouteList {
    /* constructors */

    /// Constructs the state of a list without focus, from its first row.
    pub const fn new() -> Self {
        Self { focus: RouteFocus::NONE, first: 0 }
    }

    /* queries */

    /// Returns the focus.
    pub const fn focus(self) -> RouteFocus {
        self.focus
    }
    /// Returns the position of the first visible row.
    #[must_use]
    pub const fn first(self) -> usize {
        self.first
    }
    /// Returns the position of the focused row in `ids`, if it's there.
    #[must_use]
    pub const fn position(self, ids: &[UiId]) -> Option<usize> {
        whilst! { i in 0..ids.len(); {
            is! { self.focus.is(ids[i]), return Some(i) }
        }}
        None
    }
    /// Returns the positions of the visible rows, among `len`, when `fit` of them do.
    ///
    /// If there are enough rows, none is left empty at the end.
    #[must_use]
    pub const fn visible(self, len: usize, fit: usize) -> Range<usize> {
        let first = Cmp(self.first).min(len.saturating_sub(fit));
        first..Cmp(len).min(first.saturating_add(fit))
    }
    /// Returns the positions of the rows around the one at `index`, among `len`,
    /// when `fit` of them do.
    ///
    /// It's for the lists that don't keep where they are scrolled.
    /// The row is in the middle, except near the start and the end.
    #[must_use]
    pub const fn visible_around(index: usize, len: usize, fit: usize) -> Range<usize> {
        Self {
            focus: RouteFocus::NONE,
            first: index.saturating_sub(fit / 2),
        }
        .visible(len, fit)
    }

    /* modifiers */

    /// Moves the view to start at the row in the position `first`.
    ///
    /// It isn't limited until it's moved again, or in the [`visible`][Self::visible] rows.
    pub const fn set_first(&mut self, first: usize) {
        self.first = first;
    }
    /// Moves the view some rows, leaving the focus where it is.
    pub const fn scroll(&mut self, len: usize, step: isize, fit: usize) {
        self.set_first(self.first.saturating_add_signed(step));
        self.first = self.visible(len, fit).start;
    }

    /// Focuses the row in the position `index`, if there is one,
    /// and scrolls only as much as needed to show it.
    pub const fn set_focus(&mut self, ids: &[UiId], index: usize, fit: usize) {
        is! { index >= ids.len(), return }
        self.focus = RouteFocus::some(ids[index]);
        let first = if index < self.first {
            index
        } else if index - self.first >= fit {
            (index + 1).saturating_sub(fit)
        } else {
            self.first
        };
        self.set_first(first);
        self.first = self.visible(ids.len(), fit).start;
    }
    /// Removes the focus, leaving the view where it is.
    pub const fn clear_focus(&mut self) {
        self.focus = RouteFocus::NONE;
    }
    /// Moves the focus some rows, stopping at the first and at the last one.
    ///
    /// Without a focused row in `ids`, it focuses the first visible one instead.
    pub const fn move_focus(&mut self, ids: &[UiId], step: isize, fit: usize) {
        let last = ids.len().saturating_sub(1);
        let index = match self.position(ids) {
            Some(i) => Cmp(i.saturating_add_signed(step)).min(last),
            None => self.visible(ids.len(), fit).start,
        };
        self.set_focus(ids, index, fit);
    }
    /// Moves the focus some rows, continuing by the other end.
    ///
    /// Without a focused row in `ids`, it focuses the first visible one instead.
    pub const fn cycle_focus(&mut self, ids: &[UiId], step: isize, fit: usize) {
        is! { ids.is_empty(), return }
        let index = match self.position(ids) {
            Some(i) => {
                // there are never as many rows as to overflow
                let step = step.rem_euclid(ids.len() as isize) as usize;
                (i + step) % ids.len()
            }
            None => self.visible(ids.len(), fit).start,
        };
        self.set_focus(ids, index, fit);
    }
}
