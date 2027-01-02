//
//! Defines [`Textel`], [`TextelWidth`], [`TextelWidthMode`].
//
//! A textel is a discrete textual element for cell-like lines, grids, or canvases.
//!
//! It stores a textual value together with optional metadata. The metadata can
//! describe representation details such as width, occupancy, continuation state,
//! or backend-specific placement information.
//!
//! [`TextelWidth`] and [`TextelWidthMode`] describe how much cell-like inline
//! extent textual units occupy before or during layout/rendering.
//

use crate::{_impl_init, Char, CharIter, TextUnit, enumint, is};

#[doc = crate::_tags!(text layout data_structure)]
/// A discrete textual element for cell-like lines, grids, or canvases.
#[doc = crate::_doc_meta!{
    location("text/layout", struct Textel),
    test_size_of2(Textel<u8, ()> = 1 align 1; niche !Option),
}]
/// `T` is the textual value. `M` is optional representation metadata, such as
/// width, occupancy, continuation state, or backend-specific placement information.
#[must_use]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Textel<T, M = ()> {
    value: T,
    meta: M,
}
impl<T> Textel<T, ()> {
    /// Creates a textual element without metadata.
    pub const fn new(value: T) -> Self {
        Self { value, meta: () }
    }
}

#[rustfmt::skip]
impl<T, M> Textel<T, M> {
    /// Creates a textual element with metadata.
    pub const fn new_meta(value: T, meta: M) -> Self { Self { value, meta } }

    /// Returns shared references to the value and metadata.
    #[must_use]
    pub const fn parts(&self) -> (&T, &M) { (&self.value, &self.meta) }
    /// Returns exclusive references to the value and metadata.
    #[must_use]
    pub const fn parts_mut(&mut self) -> (&mut T, &mut M) {
        (&mut self.value, &mut self.meta)
    }
    /// Consumes the textel and returns its value and metadata.
    #[must_use]
    pub fn into_parts(self) -> (T, M) { (self.value, self.meta) }

    /// Returns a shared reference to the contained value.
    #[must_use]
    pub const fn value(&self) -> &T { &self.value }
    /// Returns an exclusive reference to the contained value.
    #[must_use]
    pub const fn value_mut(&mut self) -> &mut T { &mut self.value }
    /// Consumes the textel and returns its contained value.
    #[must_use]
    pub fn into_value(self) -> T { self.value }
    /// Returns this textel with a different value.
    pub fn with_value<U>(self, value: U) -> Textel<U, M> {
        Textel::new_meta(value, self.meta)
    }
    /// Maps the contained value.
    pub fn map_value<U>(self, f: impl FnOnce(T) -> U) -> Textel<U, M> {
        Textel::new_meta(f(self.value), self.meta)
    }

    /// Returns a shared reference to the contained metadata.
    #[must_use]
    pub const fn meta(&self) -> &M { &self.meta }
    /// Returns an exclusive reference to the contained metadata.
    #[must_use]
    pub const fn meta_mut(&mut self) -> &mut M { &mut self.meta }
    /// Consumes the textel and returns its contained metadata.
    #[must_use]
    pub fn into_meta(self) -> M { self.meta }
    /// Returns this textel with different metadata.
    pub fn with_meta<N>(self, meta: N) -> Textel<T, N> {
        Textel::new_meta(self.value, meta)
    }
    /// Maps the contained metadata.
    pub fn map_meta<N>(self, f: impl FnOnce(M) -> N) -> Textel<T, N> {
        Textel::new_meta(self.value, f(self.meta))
    }
}

impl<T> From<T> for Textel<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}
impl<T, M> From<(T, M)> for Textel<T, M> {
    fn from((value, meta): (T, M)) -> Self {
        Self::new_meta(value, meta)
    }
}

enumint! {
    #[doc = crate::_tags!(text layout quant)]
    /// Cell-like inline extent occupied by a textel.
    #[doc = crate::_doc_meta!{
        location("text/layout", struct TextelWidth),
        test_size_of2(TextelWidth = 1 align 1; niche Option),
    }]
    /// This is a compact bounded measure, suitable for terminal-like grids,
    /// fixed-cell text canvases, and layout policies that need to distinguish
    /// zero-width, narrow, wide, and custom-width text.
    pub TextelWidth, u8, 0, 63
}
impl TextelWidth {
    /// No occupied inline cells.
    pub const ZERO: Self = Self::P0;

    /// One occupied inline cell.
    ///
    /// This is the usual width of a narrow textual unit.
    pub const ONE: Self = Self::P1;

    /// Two occupied inline cells.
    ///
    /// The usual width of a wide textual unit,
    /// such as many East Asian characters and emoji in terminal-like cell grids.
    pub const TWO: Self = Self::P2;

    /// Returns this width as a layout unit.
    pub const fn to_unit(self) -> TextUnit {
        self.get() as TextUnit
    }
}
_impl_init![Self::ZERO => TextelWidth];
impl Default for TextelWidth {
    /// Returns zero occupied inline cells.
    fn default() -> Self {
        Self::ZERO
    }
}

#[cfg(root_data)]
crate::word! {
    impl TextelWidth => u8 {
        type Error = crate::InvalidValue;
        raw(width) { width.get() }
        try_from_raw(raw) { crate::unwrap![some_ok_or Self::new(raw), crate::InvalidValue] }
    }
}

#[doc = crate::_tags!(text layout)]
/// Width policy for deriving textel inline extent.
#[doc = crate::_doc_meta!{
    location("text/layout", enum TextelWidthMode),
    test_size_of2(TextelWidthMode = 1 align 1; niche Option),
}]
/// This controls how much cell-like inline space a textual unit occupies.
/// The result can be used when producing layout symbols, textels,
/// or terminal-like grid cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TextelWidthMode {
    #[doc = crate::_tags!(init)]
    /// Every textual unit occupies one inline cell.
    #[default]
    Mono,

    /// Every textual unit occupies the given inline width.
    Fixed(TextelWidth),

    /// Unicode East Asian Width based policy.
    EastAsian,

    /// devela's default terminal-like width policy.
    Terminal,
}
_impl_init![Self::Mono => TextelWidthMode];

impl TextelWidthMode {
    /// Returns the inline width of the scalar `c` under this policy.
    ///
    /// - `Mono`: one cell.
    /// - `Fixed(w)`: `w`.
    /// - `EastAsian`: two cells if [fullwidth][Char::is_fullwidth], one otherwise.
    /// - `Terminal`: the [terminal width][Char::width]: zero for controls and
    ///   marks, two for East Asian Wide and Fullwidth characters, one otherwise.
    #[must_use]
    pub const fn char_width(self, c: char) -> TextelWidth {
        match self {
            Self::Mono => TextelWidth::ONE,
            Self::Fixed(width) => width,
            Self::EastAsian => is! { Char(c).is_fullwidth(), TextelWidth::TWO, TextelWidth::ONE },
            Self::Terminal => match Char(c).width() {
                0 => TextelWidth::ZERO,
                1 => TextelWidth::ONE,
                _ => TextelWidth::TWO,
            },
        }
    }

    /// Returns the inline width of `unit` taken as one textual unit,
    /// such as a grapheme cluster.
    ///
    /// `Mono` and `Fixed` count the unit once. `EastAsian` and `Terminal`
    /// take its widest scalar, so combining marks and joiners add nothing,
    /// except that an emoji presentation sequence (with U+FE0F) and a flag
    /// (two regional indicators) take two cells, as terminals that cluster draw them.
    ///
    /// Terminals that don't cluster advance by each scalar's
    /// [`char_width`][Self::char_width] instead, and their sum is the unit's width.
    #[must_use]
    pub const fn unit_width(self, unit: &str) -> TextelWidth {
        match self {
            Self::Mono => TextelWidth::ONE,
            Self::Fixed(width) => width,
            Self::EastAsian | Self::Terminal => {
                let (mut chars, mut widest) = (CharIter::<&str>::new(unit), TextelWidth::ZERO);
                let (mut emoji, mut regional) = (false, 0);
                while let Some(c) = chars.next_char() {
                    let width = self.char_width(c);
                    is! { width.get() > widest.get(), widest = width }
                    match c {
                        '\u{FE0F}' => emoji = true,
                        '\u{1F1E6}'..='\u{1F1FF}' => regional += 1,
                        _ => {}
                    }
                }
                let presented = (emoji && widest.get() > 0) || regional == 2;
                is! { presented && widest.get() < 2, TextelWidth::TWO, widest }
            }
        }
    }
}
