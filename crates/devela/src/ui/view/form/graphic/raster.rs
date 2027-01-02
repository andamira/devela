//
//! Defines [`RasterUi`].
//

use crate::{FontBitmap, RasterByteSlice, RasterFormat, RasterLayout, is};
use crate::{UiDensity, UiDrawListView, UiRows, UiTextMeasure};

#[doc = crate::_tags!(ui image)]
/// Draws logical UI records on borrowed raster bytes.
#[doc = crate::_doc_meta!{
    location("ui/view", struct RasterUi),
    test_size_of2(RasterUi = {
        64: 16 align 4, 32: 16 align 4, 16a1: 16 align 1, 16a2: 16 align 2,
    }),
}]
/// It needs no window or system, so any host able to show an image can present a UI.
///
/// Text is measured by a [`UiTextMeasure`] face and drawn with a [`FontBitmap`],
/// scaled by the largest whole factor that fits the face.
///
/// # Example
/// ```
/// # use devela::{Fonts, RasterByteSlice, RasterFormat, RasterUi, ext};
/// # use devela::{Lunit, UiDensity, UiDraw, UiDrawList, UiRect, UiTextCell};
/// let rect = UiRect::from_xy_wh(Lunit::px(1), Lunit::px(0), Lunit::px(1), Lunit::px(1));
/// let list = UiDrawList::from_array([UiDraw::<_, &str>::rect_fill(rect, [255, 128, 0, 255])]);
///
/// let mut bytes = [0; 2 * 4];
/// let mut raster = RasterByteSlice::dense_mut(RasterFormat::BGRX8, ext![2, 1], &mut bytes).unwrap();
/// RasterUi::new(UiDensity::ONE)
///     .render_with(&list.as_view(), &mut raster, &UiTextCell::DEFAULT, &Fonts::BIT_3_5, |c| *c)
///     .unwrap();
/// assert_eq!(bytes, [0, 0, 0, 0, 0, 128, 255, 0]);
/// ```
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RasterUi {
    density: UiDensity,
    origin: [u32; 2],
}

impl RasterUi {
    /// Projects from the top left of the raster.
    pub const fn new(density: UiDensity) -> Self {
        Self { density, origin: [0; 2] }
    }

    /// Sets the logical origin's position in pixels.
    pub const fn at(mut self, x: u32, y: u32) -> Self {
        self.origin = [x, y];
        self
    }

    /// Returns the logical-to-pixel density.
    pub const fn density(&self) -> UiDensity {
        self.density
    }

    /// Composites the list in painter order, clipped to the raster from the origin.
    ///
    /// Pixels not covered by the list are left as they were.
    ///
    /// Returns `None`, without drawing, unless the format is [`RGBX8`], [`RGBA8`]
    /// or [`BGRX8`], and the layout is valid and fits the bytes.
    /// The result is opaque: `RGBA8` is written with full alpha.
    ///
    /// [`RGBX8`]: RasterFormat::RGBX8
    /// [`RGBA8`]: RasterFormat::RGBA8
    /// [`BGRX8`]: RasterFormat::BGRX8
    #[must_use]
    pub fn render_with<S, T, M, F>(
        &self,
        draws: &UiDrawListView<'_, S, T>,
        raster: &mut RasterByteSlice<&mut [u8]>,
        face: &M,
        font: &F,
        resolve: impl FnMut(&S) -> [u8; 4],
    ) -> Option<()>
    where
        T: AsRef<str>,
        M: UiTextMeasure + ?Sized,
        F: FontBitmap + ?Sized,
    {
        let (format, layout) = (raster.format(), raster.layout());
        let bgrx = match format {
            RasterFormat::BGRX8 => true,
            RasterFormat::RGBX8 | RasterFormat::RGBA8 => false,
            _ => return None,
        };
        // The unchecked constructors could have skipped these.
        is! { layout.bytes_per_pixel != 4, return None }
        is! { raster.bytes().len() < layout.min_len_bytes()?, return None }
        let ([x, y], [w, h]) = (self.origin, layout.extent.dim);
        is! { x >= w || y >= h, return Some(()) }
        let bytes = raster.bytes_mut();
        if bgrx {
            RasterRows::<true> { bytes, layout, x, y }.render(
                self.density,
                draws,
                face,
                font,
                resolve,
            );
        } else {
            RasterRows::<false> { bytes, layout, x, y }.render(
                self.density,
                draws,
                face,
                font,
                resolve,
            );
        }
        Some(())
    }
}

/// The rows of a checked raster, from an origin inside of it.
struct RasterRows<'a, const BGRX: bool> {
    bytes: &'a mut [u8],
    layout: RasterLayout,
    x: u32,
    y: u32,
}
impl<const BGRX: bool> UiRows for RasterRows<'_, BGRX> {
    const BGRX: bool = BGRX;

    fn height_px(&self) -> i32 {
        (self.layout.extent.dim[1] - self.y).min(i32::MAX as u32) as i32
    }
    fn row(&mut self, y: usize) -> &mut [u8] {
        let start = self.layout.row_offset_bytes(self.y + y as u32).expect("clipped raster row");
        let width = self.layout.extent.dim[0] as usize;
        &mut self.bytes[start..start + width * 4][self.x as usize * 4..]
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use crate::{Boundary1d, Fonts, Lunit, UiDraw, UiDrawList, UiRect, UiTextCell, ext};

    fn draw(raster: &mut RasterByteSlice<&mut [u8]>, ui: RasterUi) -> Option<()> {
        let rect = UiRect::from_xy_wh(Lunit::px(0), Lunit::px(0), Lunit::px(1), Lunit::px(9));
        let list = UiDrawList::from_array([UiDraw::<_, &str>::rect_fill(rect, [1, 2, 3, 255])]);
        ui.render_with(&list.as_view(), raster, &UiTextCell::DEFAULT, &Fonts::BIT_3_5, |c| *c)
    }

    #[test]
    fn origin_padding_and_row_order() {
        // 2×2 pixels, with 1 padding byte per row, and the lower row stored first.
        let layout = RasterLayout::interleaved(ext![2, 2], 4, 9, Boundary1d::Lower);
        let mut bytes = [9; 18];
        let mut raster = RasterByteSlice::new_mut(RasterFormat::RGBX8, layout, &mut bytes).unwrap();
        draw(&mut raster, RasterUi::new(UiDensity::ONE).at(1, 1)).unwrap();
        let mut expected = [9; 18];
        expected[4..8].copy_from_slice(&[1, 2, 3, 255]);
        assert_eq!(bytes, expected);
    }
    #[test]
    fn origin_outside_draws_nothing() {
        let mut bytes = [9; 4];
        let mut raster =
            RasterByteSlice::dense_mut(RasterFormat::BGRX8, ext![1, 1], &mut bytes).unwrap();
        assert!(draw(&mut raster, RasterUi::new(UiDensity::ONE).at(1, 0)).is_some());
        assert_eq!(bytes, [9; 4]);
    }
    #[test]
    fn rejects_other_formats_and_short_bytes() {
        let ui = RasterUi::new(UiDensity::ONE);
        for format in [RasterFormat::RGB8, RasterFormat::BGRA8, RasterFormat::RGBA_PRE8] {
            let mut bytes = [9; 4];
            let mut raster = RasterByteSlice::dense_mut(format, ext![1, 1], &mut bytes).unwrap();
            assert!(draw(&mut raster, ui).is_none());
            assert_eq!(bytes, [9; 4]);
        }
        let layout = RasterLayout::dense_interleaved(ext![2, 1], 4).unwrap();
        let mut bytes = [9; 4];
        let mut raster =
            RasterByteSlice::new_mut_unchecked(RasterFormat::RGBX8, layout, &mut bytes);
        assert!(draw(&mut raster, ui).is_none());
    }
}
