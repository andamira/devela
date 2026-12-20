//
//! Draw lists on Android software frames.
//

use super::super::software::Rows;
use crate::{AndroidSurfaceFrame, FontBitmap, UiDensity, UiDrawListView, UiTextMeasure};

#[doc = crate::_tags!(android display ui)]
/// Draws logical UI records on an opaque Android software frame.
#[doc = crate::_doc_meta!{
    location("sys/device/display/android", struct AndroidSurfaceUi),
    test_size_of(AndroidSurfaceUi = 16|128),
}]
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AndroidSurfaceUi {
    density: UiDensity,
    origin: [u32; 2],
}

impl AndroidSurfaceUi {
    /// Projects from the top left of the frame.
    pub const fn new(density: UiDensity) -> Self {
        Self { density, origin: [0; 2] }
    }

    /// Sets the logical origin's position in physical pixels.
    pub const fn at(mut self, x: u32, y: u32) -> Self {
        self.origin = [x, y];
        self
    }

    /// Returns the logical-to-pixel density.
    pub const fn density(&self) -> UiDensity {
        self.density
    }

    /// Composites the list in painter order, clipped to the frame from the origin.
    pub fn render_with<S, T, M, F>(
        &self,
        draws: &UiDrawListView<'_, S, T>,
        surface: &mut AndroidSurfaceFrame<'_>,
        face: &M,
        font: &F,
        resolve: impl FnMut(&S) -> [u8; 4],
    ) where
        T: AsRef<str>,
        M: UiTextMeasure + ?Sized,
        F: FontBitmap + ?Sized,
    {
        let [x, y] = self.origin;
        if x >= surface.width() || y >= surface.height() {
            return;
        }
        AndroidRows { surface, x, y }.render(self.density, draws, face, font, resolve);
    }
}

struct AndroidRows<'a, 'b> {
    surface: &'a mut AndroidSurfaceFrame<'b>,
    x: u32,
    y: u32,
}

impl Rows for AndroidRows<'_, '_> {
    const BGRX: bool = false;

    fn height_px(&self) -> i32 {
        (self.surface.height() - self.y) as i32
    }

    fn row(&mut self, y: usize) -> &mut [u8] {
        let row = self.surface.row_mut(self.y + y as u32).expect("clipped frame row");
        row[self.x as usize..].as_flattened_mut()
    }
}
