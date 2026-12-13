// devela::text::unicode::width::map
//
//! Defines [`CharMap`].
//

/// Sorted, disjoint ranges of scalars, each mapped to a byte.
///
/// Searched by halving, in `const`. Scalars outside every range have no value.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CharMap<'a>(pub &'a [(char, char, u8)]);

impl<'a> CharMap<'a> {
    /// Returns the byte of the range holding `c`, if any.
    #[must_use]
    pub const fn get(&self, c: char) -> Option<u8> {
        let (mut lo, mut hi) = (0, self.0.len());
        while lo < hi {
            let mid = (lo + hi) / 2;
            let (start, end, value) = self.0[mid];
            if c < start {
                hi = mid;
            } else if c > end {
                lo = mid + 1;
            } else {
                return Some(value);
            }
        }
        None
    }

    /// Returns whether the ranges are non-empty, sorted and disjoint.
    #[must_use]
    #[allow(dead_code, reason = "used by tests")]
    pub const fn is_valid(&self) -> bool {
        let mut i = 0;
        while i < self.0.len() {
            let (start, end, _) = self.0[i];
            if start > end || (i > 0 && self.0[i - 1].1 >= start) {
                return false;
            }
            i += 1;
        }
        true
    }
}
