//
//! Defines [`GraphemeMachineState`].
//

use crate::{GraphemePropCb, GraphemePropInCb, GraphemeProps, impl_trait};

/// The context that grapheme boundary rules need from previous code points.
///
/// Three rules look further back than the previous code point. Each one
/// keeps its own track, and the tracks advance independently, because a code
/// point can matter to more than one. For example, a virama is `Extend` for
/// an emoji sequence and `InCB=Linker` for an Indic conjunct.
///
/// - Regional indicators: whether an odd run of them came last (GB12, GB13).
/// - Emoji sequences: `Extended_Pictographic Extend*`, then its `ZWJ` (GB11).
/// - Indic conjuncts: `InCB=Linker InCB=Extend*` (GB9c).
///
/// Each track is a bit of a single byte.
///
/// Note: While this machine detects cluster boundaries, rendering very long
/// clusters may not be supported by the underlying system.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq)]
pub(crate) struct GraphemeMachineState {
    bits: u8,
}

impl_trait! { PartialEq for GraphemeMachineState |self, other| Self::eq(*self, *other) }
impl_trait! { Hash for GraphemeMachineState |self, state| { self.bits.hash(state); } }

impl GraphemeMachineState {
    #[doc = crate::_tags!(init)]
    /// Initial state at text start or after a boundary: no track is active.
    pub const BASE: Self = Self { bits: 0 };

    /// After an odd run of `Regional_Indicator`: the next one pairs with it (GB12, GB13).
    pub const RI_ODD: Self = Self { bits: 1 << 0 };

    /// After `Extended_Pictographic Extend*`: a `ZWJ` continues the sequence (GB11).
    pub const PICT: Self = Self { bits: 1 << 1 };

    /// After `Extended_Pictographic Extend* ZWJ`: an `Extended_Pictographic` joins (GB11).
    pub const PICT_ZWJ: Self = Self { bits: 1 << 2 };

    /// After `InCB=Linker InCB=Extend*`: an `InCB=Consonant` joins (GB9c).
    pub const LINKER: Self = Self { bits: 1 << 3 };
}

impl GraphemeMachineState {
    /// Returns the union of both states' tracks.
    pub const fn with(self, other: Self) -> Self {
        Self { bits: self.bits | other.bits }
    }

    /// Whether all of `other`'s tracks are active in `self`.
    pub const fn has(self, other: Self) -> bool {
        self.bits & other.bits == other.bits
    }

    /// Const-compatible `Eq`.
    pub const fn eq(self, other: Self) -> bool {
        self.bits == other.bits
    }

    /// Determines if there's a grapheme boundary between `prev` and `next` code points.
    ///
    /// Returns `(has_boundary, new_state)` where:
    /// - `has_boundary`: `true` if code points should be split into separate clusters.
    /// - `new_state`: Updated state for processing the next code point.
    ///
    /// # Correct Use
    /// - Pass `None` for `prev` at text start.
    /// - Use the returned state for the next call.
    /// - Ensure `prev` from current call matches `next` from previous call.
    pub const fn transition(
        self,
        prev: Option<GraphemeProps>,
        next: GraphemeProps,
    ) -> (bool, GraphemeMachineState) {
        use GraphemePropCb::{
            CR, Extend, ExtendedPictographic, L, LF, LV, LVT, Prepend, RegionalIndicator,
            SpacingMark, T, V, Zwj,
        };

        let next_state = self.next_state(next);
        // GB1: Break at the start of input (GB2, at its end, is the caller's)
        let Some(prev) = prev else {
            return (true, next_state);
        };

        #[rustfmt::skip]
        macro_rules! _pair_matches {
            ($prev:pat, $next:pat) => {
                matches!(prev.gcb_property(), $prev) && matches!(next.gcb_property(), $next)
            };
        }
        #[rustfmt::skip]
        macro_rules! _one_matches {
            ($which:expr, $pat:pat) => { matches!($which.gcb_property(), $pat) };
        }

        // GB3: Keep CR+LF together
        if _pair_matches!(CR, LF) {
            return (false, next_state);
        }
        // GB4/5: Break around controls
        if prev.is_any_control() || next.is_any_control() {
            return (true, next_state);
        }
        // GB6-8: Keep Hangul syllables together
        if _pair_matches!(L, L | V | LV | LVT)
            || _pair_matches!(LV | V, V | T)
            || _pair_matches!(LVT | T, T)
        {
            return (false, next_state);
        }

        // GB9: Keep extending code points and ZWJ with previous
        if _one_matches!(next, Extend | Zwj) {
            return (false, next_state);
        }
        // GB9a: Keep SpacingMarks with previous
        if _one_matches!(next, SpacingMark) {
            return (false, next_state);
        }
        // GB9b: Keep Prepend code points with next
        if _one_matches!(prev, Prepend) {
            return (false, next_state);
        }
        // GB9c: Keep Indic conjuncts together: InCB=Linker InCB=Extend* × InCB=Consonant
        if self.has(Self::LINKER) && matches!(next.incb_property(), GraphemePropInCb::Consonant) {
            return (false, next_state);
        }
        // GB10: (Obsolete - removed from Unicode specification)

        // GB11: Keep emoji ZWJ sequences together
        if self.has(Self::PICT_ZWJ) && _one_matches!(next, ExtendedPictographic) {
            return (false, next_state);
        }
        // GB12/13: Keep emoji flag pairs together
        if self.has(Self::RI_ODD) && _one_matches!(next, RegionalIndicator) {
            return (false, next_state);
        }

        // GB999: Default to breaking
        (true, next_state)
    }

    /// Returns the next state after processing the given code point,
    /// advancing each track on its own.
    const fn next_state(self, next: GraphemeProps) -> Self {
        use {GraphemePropCb as P, GraphemePropInCb as I};
        let mut state = Self::BASE;

        // a regional indicator pairs with an unpaired one before it
        if matches!(next.gcb_property(), P::RegionalIndicator) && !self.has(Self::RI_ODD) {
            state = state.with(Self::RI_ODD);
        }
        // an emoji sequence starts, extends, or reaches its ZWJ
        match next.gcb_property() {
            P::ExtendedPictographic => state = state.with(Self::PICT),
            P::Extend if self.has(Self::PICT) => state = state.with(Self::PICT),
            P::Zwj if self.has(Self::PICT) => state = state.with(Self::PICT_ZWJ),
            _ => {}
        }
        // a linker starts a conjunct, and extenders keep it open
        match next.incb_property() {
            I::Linker => state = state.with(Self::LINKER),
            I::Extend if self.has(Self::LINKER) => state = state.with(Self::LINKER),
            _ => {}
        }
        state
    }
}
