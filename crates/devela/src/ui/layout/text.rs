//
//! Defines [`UiTextBox`], [`UiTextCell`], [`UiTextFont`], [`UiTextMeasure`].
//
// Boundary: text faces measure text in logical UI space. Which glyphs draw
// that text, and on which surface, is decided by presenters after layout.
//

use crate::{CharIter, Lunit, UiExt, UiPos, UiRect, is};
#[cfg(feature = "bitfont")]
use crate::{Debug, FmtResult, FontBitmap, Formatter};

/* measure */

#[doc = crate::_tags!(ui layout text)]
/// Measures text in logical UI space.
#[doc = crate::_doc_meta!{
    location("ui/layout", trait UiTextMeasure),
}]
/// A text face says how much logical space text occupies, independently of
/// how a presenter draws it. Layout sizes and places text only through this
/// trait, so a layout holds on every surface that honors the face.
///
/// All text in a face shares one line box: [`ascent`] above the baseline and
/// [`descent`] below it, including any gap before the next line.
/// Each Unicode scalar moves the pen by its own [`advance`],
/// so monospace and proportional faces measure in the same way.
///
/// A text run ends before its first line break (`'\n'` or `'\r'`),
/// like the run presented by [`UiDrawKind::Text`][crate::UiDrawKind::Text].
///
/// The trait is object safe, so faces can be selected at runtime.
///
/// [`ascent`]: Self::ascent
/// [`descent`]: Self::descent
/// [`advance`]: Self::advance
pub trait UiTextMeasure {
    /// Returns the advance of the Unicode scalar `c`.
    fn advance(&self, c: char) -> Lunit;

    /// Returns the distance from the line top to the baseline.
    fn ascent(&self) -> Lunit;

    /// Returns the distance from the baseline to the bottom of the line box.
    fn descent(&self) -> Lunit;

    /// Returns the height of one line box.
    fn line_height(&self) -> Lunit {
        self.ascent().sat_add(self.descent())
    }

    /// Measures one unwrapped text run.
    ///
    /// The run ends before the first line break in `text`.
    fn measure_run(&self, text: &str) -> UiTextBox {
        let mut advance = Lunit::ZERO;
        for c in text.chars() {
            is! { is_line_break(c), break }
            advance = advance.sat_add(self.advance(c));
        }
        UiTextBox::new(advance, self.ascent(), self.descent())
    }
}

/// Returns whether `c` ends a text run.
const fn is_line_break(c: char) -> bool {
    matches!(c, '\n' | '\r')
}

/// Returns `count` font pixels, or cells, of `unit` logical size each.
const fn mul_units(count: i64, unit: Lunit) -> Lunit {
    Lunit::new_saturated_up(count.saturating_mul(unit.quanta() as i64))
}

/* measured box */

#[doc = crate::_tags!(ui layout text quant)]
/// The logical box of a measured text run.
#[doc = crate::_doc_meta!{
    location("ui/layout", struct UiTextBox),
    test_size_of2(UiTextBox = {
        64: 12 align 4, 32: 12 align 4, 16a1: 12 align 1, 16a2: 12 align 2,
    }; niche !Option),
}]
/// The box spans the run's advance horizontally and its face's line box
/// vertically. Its top-left corner is the line top at the run's first pen
/// position, and the baseline lies [`ascent`][Self::ascent] below its top.
///
/// A [`UiDrawKind::Text`][crate::UiDrawKind::Text] record whose rectangle
/// starts at the box's top-left corner presents the run inside the box.
#[must_use]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct UiTextBox {
    /// The horizontal advance of the run.
    pub advance: Lunit,
    /// The distance from the line top to the baseline.
    pub ascent: Lunit,
    /// The distance from the baseline to the bottom of the line box.
    pub descent: Lunit,
}
crate::_impl_init![Self::new(Lunit::ZERO, Lunit::ZERO, Lunit::ZERO) => UiTextBox];

#[rustfmt::skip]
impl UiTextBox {
    /// Constructs a text box from its advance and its line box around the baseline.
    pub const fn new(advance: Lunit, ascent: Lunit, descent: Lunit) -> Self {
        Self { advance, ascent, descent }
    }

    /// Returns the width of the box, which is the advance of its run.
    pub const fn width(self) -> Lunit { self.advance }

    /// Returns the height of the box, which is the height of one line box.
    pub const fn height(self) -> Lunit { self.ascent.sat_add(self.descent) }

    /// Returns the extent of the box.
    pub const fn extent(self) -> UiExt { UiExt::new([self.width(), self.height()]) }

    /// Returns the box placed with its top-left corner at `pos`.
    pub const fn rect_at(self, pos: UiPos) -> UiRect {
        UiRect::from_xy_wh(pos.x(), pos.y(), self.width(), self.height())
    }
    /// Returns the box placed with its first pen position on the baseline at `origin`.
    ///
    /// This is how labels are usually anchored, so that runs measured
    /// with different faces share a baseline.
    pub const fn rect_on_baseline(self, origin: UiPos) -> UiRect {
        UiRect::from_xy_wh(origin.x(), origin.y().sat_sub(self.ascent),
            self.width(), self.height())
    }
}

/* monospace face */

#[doc = crate::_tags!(ui layout text quant)]
/// A monospace text face: every Unicode scalar takes one logical cell.
#[doc = crate::_doc_meta!{
    location("ui/layout", struct UiTextCell),
    test_size_of2(UiTextCell = {
        64: 12 align 4, 32: 12 align 4, 16a1: 12 align 1, 16a2: 12 align 2,
    }; niche !Option),
}]
/// The cell is the logical size of one character. Its width is the advance of
/// every scalar, and its height is the line box, which the baseline divides
/// into ascent and descent.
///
/// A text cell doesn't depend on any font, so any glyph source can fill it:
/// one terminal cell, a scaled bitmap font, an art font spanning several cells,
/// or pixels shown through tiles. Text measures the same on every surface.
///
/// [`DEFAULT`][Self::DEFAULT] is 8×16 logical pixels, with the baseline
/// 12 pixels below the top: the metrics of `Fonts::TERMIVELA_8_16`
/// at one logical pixel per font pixel.
///
/// Double-width scalars and zero-width combining marks still take one cell.
///
/// [`Fonts::TERMIVELA_8_16`]: crate::Fonts::TERMIVELA_8_16
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UiTextCell {
    width: Lunit,
    ascent: Lunit,
    descent: Lunit,
}
crate::_impl_init![Self::DEFAULT => UiTextCell];
impl Default for UiTextCell {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[rustfmt::skip]
impl UiTextCell {
    /// The default text cell: 8×16 logical pixels, with the baseline 12 pixels below the top.
    pub const DEFAULT: Self = Self::new_unchecked(Lunit::px(8), Lunit::px(12), Lunit::px(4));

    const fn new_unchecked(width: Lunit, ascent: Lunit, descent: Lunit) -> Self {
        Self { width, ascent, descent }
    }

    /* constructors */

    /// Constructs a cell from its width and its line box around the baseline.
    ///
    /// Returns `None` if the width or the line height isn't positive,
    /// or if the ascent or the descent is negative.
    pub const fn new(width: Lunit, ascent: Lunit, descent: Lunit) -> Option<Self> {
        if width.quanta() <= 0 || ascent.quanta() < 0 || descent.quanta() < 0
            || ascent.sat_add(descent).quanta() <= 0 { None }
        else { Some(Self::new_unchecked(width, ascent, descent)) }
    }
    /// Constructs a cell from whole logical pixels.
    ///
    /// Returns `None` for the same reasons as [`new`][Self::new].
    pub const fn from_px(width: i32, ascent: i32, descent: i32) -> Option<Self> {
        Self::new(Lunit::px(width), Lunit::px(ascent), Lunit::px(descent))
    }
    /// Constructs a cell from its size, with the baseline at three quarters of its height.
    ///
    /// Use this when the baseline is unknown, as with a terminal cell.
    ///
    /// Returns `None` if either dimension isn't positive.
    pub const fn from_size(width: Lunit, height: Lunit) -> Option<Self> {
        is! { height.quanta() <= 0, return None }
        let descent = height.div_round_i32(4);
        Self::new(width, height.sat_sub(descent), descent)
    }
    /// Constructs a cell from the metrics of a bitmap font whose glyphs share one advance.
    ///
    /// `unit` is the logical size of one font pixel, horizontally and vertically.
    ///
    /// Returns `None` if the font's advances vary, or if the cell would be invalid.
    #[cfg(feature = "bitfont")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "bitfont")))]
    pub fn from_font(font: &dyn FontBitmap, unit: UiExt) -> Option<Self> {
        let advance = font.fixed_advance()?;
        let descent = font.line_advance().saturating_sub(font.ascent());
        Self::new(
            mul_units(advance as i64, unit.w()),
            mul_units(font.ascent() as i64, unit.h()),
            mul_units(descent as i64, unit.h()),
        )
    }

    /* queries */

    /// Returns the width of the cell, which is the advance of every scalar.
    pub const fn width(self) -> Lunit { self.width }
    /// Returns the distance from the line top to the baseline.
    pub const fn ascent(self) -> Lunit { self.ascent }
    /// Returns the distance from the baseline to the bottom of the line box.
    pub const fn descent(self) -> Lunit { self.descent }
    /// Returns the height of the cell, which is the height of one line box.
    pub const fn height(self) -> Lunit { self.ascent.sat_add(self.descent) }

    /* measurement */

    /// Measures one unwrapped text run.
    ///
    /// This is the `const` form of [`UiTextMeasure::measure_run`].
    pub const fn measure_run(self, text: &str) -> UiTextBox {
        let mut chars = CharIter::<&str>::new(text);
        let mut count: i64 = 0;
        while let Some(c) = chars.next_char() {
            is! { is_line_break(c), break }
            count += 1;
        }
        UiTextBox::new(mul_units(count, self.width), self.ascent, self.descent)
    }
    /// Returns the extent of `cols` columns by `lines` lines of cells.
    pub const fn extent(self, cols: i32, lines: i32) -> UiExt {
        UiExt::new([mul_units(cols as i64, self.width), mul_units(lines as i64, self.height())])
    }
    /// Returns how many whole cells fit side by side in `width`.
    pub const fn columns_in(self, width: Lunit) -> i32 {
        width.positive_part().quanta() / self.width.quanta()
    }
    /// Returns how many whole lines fit one above another in `height`.
    pub const fn lines_in(self, height: Lunit) -> i32 {
        height.positive_part().quanta() / self.height().quanta()
    }
}

impl UiTextMeasure for UiTextCell {
    fn advance(&self, _c: char) -> Lunit {
        self.width
    }
    fn ascent(&self) -> Lunit {
        self.ascent
    }
    fn descent(&self) -> Lunit {
        self.descent
    }
    fn measure_run(&self, text: &str) -> UiTextBox {
        UiTextCell::measure_run(*self, text)
    }
}

/* bitmap-font face */

#[doc = crate::_tags!(ui layout text font)]
/// A text face measured by a bitmap font at a logical scale.
#[doc = crate::_doc_meta!{
    location("ui/layout", struct UiTextFont),
    test_size_of2(UiTextFont<'_> = {
        64: 24 align 8, 32: 16 align 4, 16a1: 12 align 1, 16a2: 12 align 2,
    }; niche Option),
}]
/// Each font pixel takes `unit` in logical space, horizontally and vertically.
/// Each glyph advances by its own font advance, so text set in a proportional
/// font measures the way it is drawn.
///
/// Unlike a [`UiTextCell`], this face belongs to its font:
/// a presenter must draw it with the same font for the layout to hold.
#[cfg(feature = "bitfont")]
#[cfg_attr(nightly_doc, doc(cfg(feature = "bitfont")))]
#[derive(Clone, Copy)]
pub struct UiTextFont<'a> {
    font: &'a dyn FontBitmap,
    unit: UiExt,
}

#[rustfmt::skip]
#[cfg(feature = "bitfont")]
impl<'a> UiTextFont<'a> {
    /// Constructs a face from `font`, where one font pixel takes `unit` in logical space.
    pub const fn new(font: &'a dyn FontBitmap, unit: UiExt) -> Self { Self { font, unit } }

    /// Constructs a face from `font`, where one font pixel takes `px` logical pixels each way.
    pub const fn from_px(font: &'a dyn FontBitmap, px: i32) -> Self {
        Self::new(font, UiExt::new([Lunit::px(px), Lunit::px(px)]))
    }

    /// Returns the font that measures this face.
    pub const fn font(&self) -> &'a dyn FontBitmap { self.font }

    /// Returns the logical size of one font pixel.
    pub const fn unit(&self) -> UiExt { self.unit }
}

#[cfg(feature = "bitfont")]
impl Debug for UiTextFont<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("UiTextFont")
            .field("font_ascent", &self.font.ascent())
            .field("font_line_advance", &self.font.line_advance())
            .field("font_fixed_advance", &self.font.fixed_advance())
            .field("unit", &self.unit)
            .finish()
    }
}

#[cfg(feature = "bitfont")]
impl UiTextMeasure for UiTextFont<'_> {
    fn advance(&self, c: char) -> Lunit {
        mul_units(self.font.advance(c) as i64, self.unit.w())
    }
    fn ascent(&self) -> Lunit {
        mul_units(self.font.ascent() as i64, self.unit.h())
    }
    fn descent(&self) -> Lunit {
        let descent = self.font.line_advance().saturating_sub(self.font.ascent());
        mul_units(descent as i64, self.unit.h())
    }
}

#[cfg(test)]
mod _test {
    use super::*;

    const fn px(px: i32) -> Lunit {
        Lunit::px(px)
    }

    #[test]
    fn default_cell_matches_termivela_metrics() {
        let cell = UiTextCell::DEFAULT;
        assert_eq!((cell.width(), cell.ascent(), cell.descent()), (px(8), px(12), px(4)));
        assert_eq!(cell.height(), px(16));
    }
    #[test]
    fn cell_rejects_invalid_metrics() {
        assert!(UiTextCell::from_px(0, 12, 4).is_none());
        assert!(UiTextCell::from_px(8, -1, 4).is_none());
        assert!(UiTextCell::from_px(8, 12, -1).is_none());
        assert!(UiTextCell::from_px(8, 0, 0).is_none());
        assert!(UiTextCell::from_px(8, 0, 16).is_some());
    }
    #[test]
    fn cell_from_size_guesses_the_baseline() {
        let cell = UiTextCell::from_size(px(10), px(20)).unwrap();
        assert_eq!((cell.ascent(), cell.descent()), (px(15), px(5)));
        assert!(UiTextCell::from_size(px(10), px(0)).is_none());
    }
    #[test]
    fn cell_measures_one_run() {
        const BOX: UiTextBox = UiTextCell::DEFAULT.measure_run("Continue");
        assert_eq!(BOX.width(), px(64));
        assert_eq!(BOX.height(), px(16));
        // The run ends before the first line break.
        assert_eq!(UiTextCell::DEFAULT.measure_run("ab\ncd").width(), px(16));
        assert_eq!(UiTextCell::DEFAULT.measure_run("ab\rcd").width(), px(16));
        assert_eq!(UiTextCell::DEFAULT.measure_run("").width(), Lunit::ZERO);
        // One cell per Unicode scalar, not per byte.
        assert_eq!(UiTextCell::DEFAULT.measure_run("añ€").width(), px(24));
    }
    #[test]
    fn trait_and_const_measures_agree() {
        let face: &dyn UiTextMeasure = &UiTextCell::DEFAULT;
        for text in ["", "a", "devela UI", "x\ny", "añ€"] {
            assert_eq!(face.measure_run(text), UiTextCell::DEFAULT.measure_run(text));
        }
        assert_eq!(face.line_height(), px(16));
    }
    #[test]
    fn cell_grid_helpers() {
        let cell = UiTextCell::DEFAULT;
        assert_eq!(cell.extent(60, 16), UiExt::new([px(480), px(256)]));
        assert_eq!(cell.columns_in(px(63)), 7);
        assert_eq!(cell.columns_in(px(-8)), 0);
        assert_eq!(cell.lines_in(px(48)), 3);
    }
    #[test]
    fn box_placement() {
        let b = UiTextCell::DEFAULT.measure_run("abc");
        let origin = UiPos::new([px(10), px(30)]);
        assert_eq!(b.rect_at(origin), UiRect::from_xy_wh(px(10), px(30), px(24), px(16)));
        assert_eq!(b.rect_on_baseline(origin), UiRect::from_xy_wh(px(10), px(18), px(24), px(16)));
    }

    #[cfg(feature = "bitfont")]
    mod font {
        use super::*;
        use crate::Fonts;

        /// A proportional test font: `i` is 2 pixels wide, every other glyph 5.
        struct Narrow;
        #[rustfmt::skip]
        impl FontBitmap for Narrow {
            fn ascent(&self) -> u16 { 5 }
            fn line_advance(&self) -> u16 { 7 }
            fn advance(&self, c: char) -> u16 { if c == 'i' { 2 } else { 5 } }
            fn fixed_advance(&self) -> Option<u16> { None }
            fn glyph_pixels(&self, _: char, _: &mut dyn FnMut(i32, i32)) -> bool { false }
        }

        #[test]
        fn cell_from_fixed_font() {
            let unit = UiExt::new([px(2), px(2)]);
            let cell = UiTextCell::from_font(&Fonts::BIT_3_5, unit).unwrap();
            assert_eq!((cell.width(), cell.ascent(), cell.descent()), (px(8), px(8), px(4)));
            assert!(UiTextCell::from_font(&Narrow, unit).is_none());
        }
        #[test]
        fn font_face_measures_like_its_cell() {
            let unit = UiExt::new([px(2), px(2)]);
            let face = UiTextFont::new(&Fonts::BIT_3_5, unit);
            let cell = UiTextCell::from_font(&Fonts::BIT_3_5, unit).unwrap();
            for text in ["", "devela", "x\ny"] {
                assert_eq!(face.measure_run(text), cell.measure_run(text));
            }
        }
        #[test]
        fn font_face_measures_proportional_advances() {
            let face = UiTextFont::from_px(&Narrow, 1);
            let b = face.measure_run("mini");
            assert_eq!(b.width(), px(5 + 2 + 5 + 2));
            assert_eq!((b.ascent, b.descent), (px(5), px(2)));
            // Anisotropic units scale each axis on its own.
            let face = UiTextFont::new(&Narrow, UiExt::new([px(1), px(3)]));
            assert_eq!(face.measure_run("ii").width(), px(4));
            assert_eq!(face.line_height(), px(21));
        }
    }
}
