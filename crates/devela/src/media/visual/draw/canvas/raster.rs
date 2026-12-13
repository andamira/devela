//
//! Defines [`CanvasRaster`], [`CanvasRasterExt`].
//

use crate::{Canvas, Position2, RasterGrid, RasterLineIter, RasterTriangleIter, RegionS2, is, pos};

#[doc = crate::_tags!(image)]
/// A [`Canvas`] whose spatial units are canonical raster cells.
#[doc = crate::_doc_meta!{
    location("media/visual/draw", trait CanvasRaster),
}]
/// Implementing `CanvasRaster` declares that the canvas extent defines
/// a [`RasterGrid`] with `u32` cell coordinates.
///
/// Raster cells use an upper-left origin, with positive `x` extending rightward
/// and positive `y` extending downward.
///
/// This trait describes raster geometry only. It does not imply pixel storage,
/// byte layout, color encoding, readback, compositing, or presentation.
///
/// Rasterization algorithms may use signed `i64` lattice positions before
/// clipping and projecting them into the raster grid.
pub trait CanvasRaster: Canvas<Unit = u32> {}

#[doc = crate::_tags!(image)]
/// Extension methods for a canonical raster [`CanvasRaster`].
#[doc = crate::_doc_meta!{
    location("media/visual/draw", trait CanvasRasterExt),
}]
/// This trait is implemented for every [`CanvasRaster`].
///
/// Its methods derive canonical software-raster operations from the minimal [`Canvas`] contract,
/// without requiring or exposing any particular raster storage representation.
pub trait CanvasRasterExt: CanvasRaster {
    /// Returns the canonical raster grid covering this canvas.
    fn canvas_raster_grid(&self) -> RasterGrid {
        RasterGrid::new(self.canvas_extent())
    }

    /// Draws a canonical aliased one-cell-wide raster line.
    ///
    /// `start` and `end` are signed raster-lattice positions and may lie outside
    /// the canvas. The line is clipped to the canvas grid using [`RasterLineIter`].
    fn canvas_draw_line(
        &mut self,
        start: Position2<i64>,
        end: Position2<i64>,
        color: Self::Color,
    ) -> Result<(), Self::Error>
    where
        Self::Color: Copy,
    {
        let mut iter = RasterLineIter::new(self.canvas_raster_grid(), start, end);
        while let Some(element) = iter.next() {
            self.canvas_set_color(element.coord(), color)?;
        }
        Ok(())
    }

    /// Draws the outline of a raster region.
    fn canvas_draw_region(
        &mut self,
        region: RegionS2<u32>,
        color: Self::Color,
    ) -> Result<(), Self::Error>
    where
        Self::Color: Copy,
    {
        let (x, y) = (region.x() as i64, region.y() as i64);
        let (w, h) = (region.w() as i64, region.h() as i64);
        is! { w == 0 || h == 0, return Ok(()) }
        let (right, bottom) = (x + w - 1, y + h - 1);
        is! { h == 1, return self.canvas_draw_line(pos![x, y], pos![right, y], color) }
        is! { w == 1, return self.canvas_draw_line(pos![x, y], pos![x, bottom], color) }
        self.canvas_draw_line(pos![x, y], pos![right, y], color)?;
        self.canvas_draw_line(pos![right, y], pos![right, bottom], color)?;
        self.canvas_draw_line(pos![right, bottom], pos![x, bottom], color)?;
        self.canvas_draw_line(pos![x, bottom], pos![x, y], color)
    }
    /// Fills a triangle with `color`.
    ///
    /// `a`, `b` and `c` are signed raster-lattice positions, in either winding,
    /// and may lie outside the canvas. Covered cells follow [`RasterTriangleIter`]'s
    /// top-left fill rule, and are written one row run at a time
    /// through [`canvas_fill_region`][crate::Canvas::canvas_fill_region].
    fn canvas_fill_triangle(
        &mut self,
        a: Position2<i64>,
        b: Position2<i64>,
        c: Position2<i64>,
        color: Self::Color,
    ) -> Result<(), Self::Error>
    where
        Self::Color: Copy,
    {
        let mut iter = RasterTriangleIter::new(self.canvas_raster_grid(), a, b, c);
        while let Some(run) = iter.next_run() {
            self.canvas_fill_region(run, color)?;
        }
        Ok(())
    }
    /// Fills the triangle fan around `points[0]` with `color`.
    ///
    /// Fills the triangles `(p0, p1, p2)`, `(p0, p2, p3)`… Neighboring triangles
    /// share an edge, so a convex polygon in either winding, or any polygon
    /// star-shaped around its first point with its points in angular order,
    /// is covered once per cell. Fewer than three points fill nothing.
    #[doc(alias = "polygon")]
    fn canvas_fill_fan(
        &mut self,
        points: &[Position2<i64>],
        color: Self::Color,
    ) -> Result<(), Self::Error>
    where
        Self::Color: Copy,
    {
        is! { points.len() < 3, return Ok(()) }
        let first = points[0];
        for pair in points[1..].windows(2) {
            self.canvas_fill_triangle(first, pair[0], pair[1], color)?;
        }
        Ok(())
    }

    /// Paints the whole canvas with the colors returned by `paint`.
    ///
    /// See [`canvas_paint_region`][Self::canvas_paint_region].
    fn canvas_paint(
        &mut self,
        paint: impl FnMut(Position2<u32>) -> Self::Color,
    ) -> Result<(), Self::Error> {
        let bounds = self.canvas_raster_grid().bounds();
        self.canvas_paint_region(bounds, paint)
    }
    /// Paints `region` with the color returned by `paint` for each cell.
    ///
    /// Unlike [`canvas_fill_region`][crate::Canvas::canvas_fill_region],
    /// the color can vary per cell, as in a gradient, a pattern or a fragment shader.
    ///
    /// `paint` receives the coordinates of each cell, row by row from the upper-left.
    /// The region is clipped to the canvas.
    fn canvas_paint_region(
        &mut self,
        region: RegionS2<u32>,
        mut paint: impl FnMut(Position2<u32>) -> Self::Color,
    ) -> Result<(), Self::Error> {
        let extent = self.canvas_extent();
        let (x0, y0) = (region.x().min(extent.w()), region.y().min(extent.h()));
        let x1 = region.x().saturating_add(region.w()).min(extent.w());
        let y1 = region.y().saturating_add(region.h()).min(extent.h());
        for y in y0..y1 {
            for x in x0..x1 {
                let cell = pos![x, y];
                self.canvas_set_color(cell, paint(cell))?;
            }
        }
        Ok(())
    }
    /// Paints a triangle with the color returned by `paint` for each covered cell.
    ///
    /// Covers the same cells as [`canvas_fill_triangle`][Self::canvas_fill_triangle],
    /// one row run at a time through [`canvas_paint_region`][Self::canvas_paint_region].
    fn canvas_paint_triangle(
        &mut self,
        a: Position2<i64>,
        b: Position2<i64>,
        c: Position2<i64>,
        mut paint: impl FnMut(Position2<u32>) -> Self::Color,
    ) -> Result<(), Self::Error> {
        let mut iter = RasterTriangleIter::new(self.canvas_raster_grid(), a, b, c);
        while let Some(run) = iter.next_run() {
            self.canvas_paint_region(run, &mut paint)?;
        }
        Ok(())
    }
}

impl<C: CanvasRaster + ?Sized> CanvasRasterExt for C {}
