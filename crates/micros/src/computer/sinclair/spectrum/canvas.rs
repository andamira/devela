//
//! Defines [`SpectrumAttrCanvas`].
//

#[cfg(feature = "image")]
use crate::CanvasRaster;
use crate::{Canvas, CanvasRead, Extent2, Position2, RegionS2, SpectrumAttribute, is, whilst};

#[doc = crate::_tags!(hw image)]
/// A [`Canvas`] over the 32×24 attributes of a ZX Spectrum display.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum", struct SpectrumAttrCanvas),
    #[cfg(target_pointer_width = "16")]
    test_size_of(SpectrumAttrCanvas<'_> = 2|16; niche Option),
    #[cfg(target_pointer_width = "32")]
    test_size_of(SpectrumAttrCanvas<'_> = 4|32; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(SpectrumAttrCanvas<'_> = 8|64; niche Option),
}]
/// Each canvas cell is one 8×8 display cell, and its color is a whole
/// [`SpectrumAttribute`]. With a blank bitmap, the cell shows its paper;
/// [`SpectrumAttribute::solid`] and [`solid_rgb8`][SpectrumAttribute::solid_rgb8]
/// make cells that show their color over any bitmap.
///
/// It borrows the attribute bytes, row by row, wherever they are:
/// the display itself (see `ComputerSpectrum48::attributes_mut`),
/// a `.scr` image ([`from_screen`][Self::from_screen]), or any other buffer.
///
/// Writes are ordinary memory writes. Cells outside the grid are ignored.
///
/// With the `image` feature it is also a [`CanvasRaster`][crate::CanvasRaster],
/// so [`CanvasRasterExt`][crate::CanvasRasterExt] can paint it cell by cell.
///
/// # Example
/// ```
/// # #[cfg(feature = "image")] {
/// use devela::CanvasRasterExt;
/// use devela_micros::{SpectrumAttrCanvas, SpectrumAttribute as Attr, SpectrumColor as Color};
///
/// let mut screen = [0_u8; 6912]; // a .scr image: bitmap, then attributes
/// let mut canvas = SpectrumAttrCanvas::from_screen(&mut screen);
/// let Ok(()) = canvas.canvas_paint(|cell| {
///     let (x, y) = (cell.x() as u8, cell.y() as u8);
///     Attr::solid_rgb8([x * 8, y * 10, 0xFF - x * 8])
/// });
/// assert_eq!(canvas.get(0, 0), Some(Attr::solid(Color::Blue, true)));
/// assert_eq!(canvas.get(31, 23), Some(Attr::solid(Color::Yellow, true)));
/// # }
/// ```
#[derive(Debug)]
pub struct SpectrumAttrCanvas<'a> {
    attrs: &'a mut [u8; 768],
}

impl<'a> SpectrumAttrCanvas<'a> {
    /// The number of columns.
    pub const COLUMNS: u8 = 32;
    /// The number of rows.
    pub const ROWS: u8 = 24;

    /// Borrows 768 attribute bytes, row by row.
    #[must_use]
    pub const fn new(attrs: &'a mut [u8; 768]) -> Self {
        Self { attrs }
    }
    /// Borrows the attributes of a whole display: the 6144-byte bitmap, then the attributes.
    #[must_use]
    pub const fn from_screen(screen: &'a mut [u8; 6912]) -> Self {
        match screen.last_chunk_mut::<768>() {
            Some(attrs) => Self { attrs },
            None => unreachable!(),
        }
    }

    /// Returns the attribute bytes, row by row.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 768] {
        self.attrs
    }
    /// Returns the attribute bytes, row by row, for direct writes.
    #[must_use]
    pub const fn as_bytes_mut(&mut self) -> &mut [u8; 768] {
        self.attrs
    }

    /// Returns the attribute at `column`, `row`, or `None` outside the grid.
    #[must_use]
    pub const fn get(&self, column: u8, row: u8) -> Option<SpectrumAttribute> {
        match Self::offset(column, row) {
            Some(i) => Some(SpectrumAttribute::from_u8(self.attrs[i])),
            None => None,
        }
    }
    /// Sets the attribute at `column`, `row`. Cells outside the grid are ignored.
    pub const fn set(&mut self, column: u8, row: u8, attr: SpectrumAttribute) {
        if let Some(i) = Self::offset(column, row) {
            self.attrs[i] = attr.to_u8();
        }
    }
    /// Sets every attribute.
    pub const fn fill(&mut self, attr: SpectrumAttribute) {
        whilst! { i in 0..768; { self.attrs[i] = attr.to_u8(); }}
    }

    /// Sets every attribute from its `column` and `row`, row by row.
    ///
    /// Much faster on a Z80 than the general `canvas_paint`, since the coordinates are bytes
    /// and the cells are visited in order, without offsets or bound checks.
    #[inline(always)]
    pub fn paint(&mut self, mut paint: impl FnMut(u8, u8) -> SpectrumAttribute) {
        let (mut column, mut row) = (0, 0);
        for attr in self.attrs.iter_mut() {
            *attr = paint(column, row).to_u8();
            column += 1;
            is! { column == Self::COLUMNS, { column = 0; row += 1; } }
        }
    }
    /// Sets every attribute, preparing each row apart from its cells.
    ///
    /// `paint` receives each row and returns the closure that receives its columns, in order.
    /// What only depends on the row is then calculated 24 times instead of 768,
    /// and what grows by a fixed step in each column can be added instead of multiplied.
    ///
    /// # Example
    /// ```
    /// use devela_micros::{SpectrumAttrCanvas, SpectrumAttribute as Attr, SpectrumColor as Color};
    ///
    /// let mut attrs = [0; 768];
    /// SpectrumAttrCanvas::new(&mut attrs).paint_rows(|row| {
    ///     let bright = row >= 12;
    ///     move |column| Attr::solid(Color::from_u8(column >> 2), bright)
    /// });
    /// assert_eq!(attrs[4], Attr::solid(Color::Blue, false).to_u8());
    /// assert_eq!(attrs[767], Attr::solid(Color::White, true).to_u8());
    /// ```
    #[inline(always)]
    #[allow(clippy::explicit_counter_loop, reason = "counting in u8 is cheaper than in usize")]
    pub fn paint_rows<F: FnMut(u8) -> SpectrumAttribute>(
        &mut self,
        mut paint: impl FnMut(u8) -> F,
    ) {
        let (rows, _) = self.attrs.as_chunks_mut::<32>();
        let mut y = 0;
        for row in rows {
            let mut paint = paint(y);
            let mut x = 0;
            for attr in row {
                *attr = paint(x).to_u8();
                x += 1;
            }
            y += 1;
        }
    }

    const fn offset(column: u8, row: u8) -> Option<usize> {
        if column < Self::COLUMNS && row < Self::ROWS {
            Some(row as usize * Self::COLUMNS as usize + column as usize)
        } else {
            None
        }
    }
    /// Clips a region to the grid, as `(x0, x1, y0, y1)`.
    fn clip(region: RegionS2<u32>) -> (u8, u8, u8, u8) {
        let (w, h) = (Self::COLUMNS as u32, Self::ROWS as u32);
        let (x0, x1) = (region.x().min(w), region.x().saturating_add(region.w()).min(w));
        let (y0, y1) = (region.y().min(h), region.y().saturating_add(region.h()).min(h));
        (x0 as u8, x1 as u8, y0 as u8, y1 as u8)
    }
}

impl Canvas for SpectrumAttrCanvas<'_> {
    type Unit = u32;
    type Color = SpectrumAttribute;
    type Error = !;

    fn canvas_extent(&self) -> Extent2<u32> {
        Extent2::new([Self::COLUMNS as u32, Self::ROWS as u32])
    }
    fn canvas_clear(&mut self, color: SpectrumAttribute) -> Result<(), !> {
        self.fill(color);
        Ok(())
    }
    fn canvas_set_color(&mut self, pos: Position2<u32>, color: SpectrumAttribute) -> Result<(), !> {
        if pos.x() < Self::COLUMNS as u32 && pos.y() < Self::ROWS as u32 {
            self.set(pos.x() as u8, pos.y() as u8, color);
        }
        Ok(())
    }
    fn canvas_fill_region(
        &mut self,
        region: RegionS2<u32>,
        color: SpectrumAttribute,
    ) -> Result<(), !> {
        let (x0, x1, y0, y1) = Self::clip(region);
        whilst! { row in y0,..y1; {
            let start = row as usize * Self::COLUMNS as usize;
            whilst! { i in start + x0 as usize,..start + x1 as usize; {
                self.attrs[i] = color.to_u8();
            }}
        }}
        Ok(())
    }
}
impl CanvasRead for SpectrumAttrCanvas<'_> {
    fn canvas_get_color(&self, pos: Position2<u32>) -> Result<SpectrumAttribute, !> {
        let attr = if pos.x() < Self::COLUMNS as u32 && pos.y() < Self::ROWS as u32 {
            self.get(pos.x() as u8, pos.y() as u8)
        } else {
            None
        };
        // Outside the grid reads as the default black on black.
        Ok(attr.unwrap_or(SpectrumAttribute::from_u8(0)))
    }
}
#[cfg(feature = "image")]
impl CanvasRaster for SpectrumAttrCanvas<'_> {}

#[cfg(all(test, feature = "image"))]
mod _test {
    use super::*;
    use crate::{ComputerSpectrum48 as S, SpectrumColor as Color};
    use devela::{CanvasRasterExt, pos, region};

    #[test]
    fn paint_and_decode() {
        let mut screen = [0_u8; 6912];
        let mut canvas = SpectrumAttrCanvas::from_screen(&mut screen);
        let Ok(()) = canvas.canvas_clear(SpectrumAttribute::solid(Color::Blue, false));
        let Ok(()) = canvas.canvas_fill_region(
            region!(30, 22, 10, 10), // clipped
            SpectrumAttribute::solid(Color::Red, true),
        );
        let Ok(()) =
            canvas.canvas_set_color(pos![40, 0], SpectrumAttribute::solid(Color::Red, true));
        let Ok(()) = canvas.canvas_paint_region(region!(0, 0, 2, 1), |cell| {
            SpectrumAttribute::solid(Color::from_u8(cell.x() as u8 + 4), false)
        });
        assert_eq!(canvas.get(1, 0), Some(SpectrumAttribute::solid(Color::Cyan, false)));
        assert_eq!(canvas.get(32, 0), None);
        let Ok(corner) = canvas.canvas_get_color(pos![31, 23]);
        assert_eq!(corner.paper(), Color::Red);

        // the decoded display shows the cells
        let mut line = [[0; 3]; 256];
        assert!(S::screen_line_rgb8(&screen, 191, false, &mut line));
        assert_eq!(line[0], Color::Blue.to_rgb8(false));
        assert_eq!(line[240], Color::Red.to_rgb8(true));
        assert!(S::screen_line_rgb8(&screen, 3, false, &mut line));
        assert_eq!(line[0], Color::Green.to_rgb8(false));
        assert_eq!(line[255], Color::Blue.to_rgb8(false));
    }

    #[test]
    fn paint_forms_agree() {
        let color = |x: u8, y: u8| SpectrumAttribute::solid_rgb8([x * 8, y * 10, x ^ (y * 7)]);
        let (mut a, mut b, mut c) = ([0; 768], [0; 768], [0; 768]);
        let Ok(()) = SpectrumAttrCanvas::new(&mut a)
            .canvas_paint(|cell| color(cell.x() as u8, cell.y() as u8));
        SpectrumAttrCanvas::new(&mut b).paint(color);
        SpectrumAttrCanvas::new(&mut c).paint_rows(|y| move |x| color(x, y));
        assert_eq!(a, b);
        assert_eq!(a, c);
    }
}
