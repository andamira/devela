//
//! Defines [`XSurfaceUi`].
//

use super::super::super::software::Rows;
use crate::{FontBitmap, XError, XSurfaceFrame, is};
use crate::{UiDensity, UiDrawListView, UiTextMeasure};

#[doc = crate::_tags!(ui unix)]
/// A graphic-form UI adapter for X11 pixel surfaces.
#[doc = crate::_doc_meta! {
    location("sys/device/display/x11", struct XSurfaceUi),
    #[cfg(target_pointer_width = "64")]
    test_size_of(XSurfaceUi = 8|64),
}]
/// Projects backend-neutral UI drawing records directly into an
/// [`XSurfaceFrame`].
///
/// Geometry is converted from logical UI space into pixels using the configured
/// [`UiDensity`].
///
/// Text is measured by a [`UiTextMeasure`] face and drawn with a [`FontBitmap`].
/// Each glyph starts at the pen position the face measured. The font keeps its
/// aspect: it is scaled by the largest whole factor that fits both the face's
/// line box and each glyph's advance, and glyph baselines sit on the face's baseline.
///
/// When the face is measured by the same font with square units, as with
/// [`UiTextFont::from_px`], glyphs land exactly where they were measured.
/// Any other font is fitted into the face, as into a [`UiTextCell`],
/// so the layout still holds.
///
/// The current implementation supports little-endian, 32-bit stored XRGB surfaces.
///
/// [`UiTextFont::from_px`]: crate::UiTextFont::from_px
/// [`UiTextCell`]: crate::UiTextCell
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct XSurfaceUi {
    density: UiDensity,
}

#[rustfmt::skip]
impl XSurfaceUi {
    /// Constructs an X11 surface UI adapter.
    pub const fn new(density: UiDensity) -> Self {
        Self { density }
    }

    /// Returns the logical-to-pixel density.
    pub const fn density(&self) -> UiDensity { self.density }
}

impl XSurfaceUi {
    /// Renders a painter-ordered UI draw list into `surface`.
    ///
    /// Text runs are measured by `face` and drawn with `font`.
    pub fn render_with<S, T, M, F>(
        &self,
        draws: &UiDrawListView<'_, S, T>,
        surface: &mut XSurfaceFrame<'_>,
        face: &M,
        font: &F,
        resolve: impl FnMut(&S) -> [u8; 4],
    ) -> Result<(), XError>
    where
        T: AsRef<str>,
        M: UiTextMeasure + ?Sized,
        F: FontBitmap + ?Sized,
    {
        let mut pixels = Xrgb8888Surface::new(surface)?;

        pixels.render(self.density, draws, face, font, resolve);
        Ok(())
    }
}

struct Xrgb8888Surface<'a> {
    width: usize,
    height: usize,
    stride: usize,
    bytes: &'a mut [u8],
}

impl<'a> Xrgb8888Surface<'a> {
    fn new(frame: &'a mut XSurfaceFrame<'_>) -> Result<Self, XError> {
        if cfg!(target_endian = "big") {
            return Err(XError::Other("XSurfaceUi does not yet support big-endian XRGB surfaces"));
        }
        if frame.bits_per_pixel() != 32 {
            return Err(XError::Other("XSurfaceUi currently requires 32 stored bits per pixel"));
        }
        let width = frame.width() as usize;
        let height = frame.height() as usize;
        let stride = frame.bytes_per_line() as usize;
        is![stride < width * 4, return Err(XError::Other("X11 surface stride is too short"))];
        let required =
            stride.checked_mul(height).ok_or(XError::Other("X11 surface byte length overflow"))?;

        let bytes = frame.bytes_mut();
        is![bytes.len() < required, return Err(XError::Other("X11 surface storage is too short"))];
        Ok(Self {
            width,
            height,
            stride,
            bytes: &mut bytes[..required],
        })
    }
}

impl Rows for Xrgb8888Surface<'_> {
    const BGRX: bool = true;

    fn height_px(&self) -> i32 {
        self.height as i32
    }

    fn row(&mut self, y: usize) -> &mut [u8] {
        let start = y * self.stride;
        &mut self.bytes[start..start + self.width * 4]
    }
}
