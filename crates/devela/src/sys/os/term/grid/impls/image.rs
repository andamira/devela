//
//! Drawing images over the cells of a grid.
//

use super::text::unspan;
use crate::{Position2, RasterIndexed8, TermColor, TermColors, TermGrid, TermStyle};
use crate::{TermTile, Termel, TermelMeta, TermelText, is};

/// The maximum number of pixels of a tile.
const MAX: usize = 8;

/// # Images
#[rustfmt::skip]
impl<T: TermelText, S> TermGrid<Termel<T, TermStyle, TermColors, TermelMeta>, S>
where S: AsRef<[Termel<T, TermStyle, TermColors, TermelMeta>]>
    + AsMut<[Termel<T, TermStyle, TermColors, TermelMeta>]> {
    /// Draws an indexed raster over the cells from `position`, dividing them in `tile`s.
    ///
    /// The indices without a color in the palette are transparent. A cell with only
    /// transparent pixels isn't changed, and one with some of them keeps its background.
    ///
    /// Each cell can only show two colors. If it has more, the most repeated ones are kept,
    /// and the pixels with the other ones take the closest of the two.
    ///
    /// The part that falls outside of the grid isn't drawn.
    pub fn draw_indexed(&mut self, raster: RasterIndexed8<'_, TermColor>, tile: TermTile,
        position: Position2<usize>) {
        let ([width, height], [w, h]) = (raster.extent().dim, tile.pixels().dim);
        let [x0, y0] = position.dim;
        let (cols, rows) = (width.div_ceil(w), height.div_ceil(h));
        for row in 0..rows {
            let Some(cells) = self.row_mut(y0.saturating_add(row as usize)) else { break };
            for col in 0..cols {
                let x = x0.saturating_add(col as usize);
                is! { x >= cells.len(), break }
                let mut pixels = [None; MAX];
                for i in 0..w * h {
                    let at = Position2::new([col * w + i % w, row * h + i / w]);
                    pixels[i as usize] = raster.color_at(at).copied();
                }
                let pixels = &pixels[..(w * h) as usize];
                let Some((fg, bg)) = cell_colors(pixels, tile) else { continue };
                let mut pattern = 0;
                for (i, color) in pixels.iter().enumerate() {
                    let Some(color) = *color else { continue };
                    if bg.is_none_or(|bg| closest(color, fg, bg)) {
                        pattern |= tile.bit(i as u32 % w, i as u32 / w);
                    }
                }
                // What was seen as the background of the cell.
                let cell = cells[x];
                let under = is! { cell.style().has(TermStyle::INVERSE), cell.fg(), cell.bg() };
                unspan(cells, x, 1);
                let mut buf = [0; 4];
                let text = tile.encode(pattern).encode_utf8(&mut buf);
                cells[x] = Termel::from_value_meta(
                    T::from_cluster(text).unwrap_or(T::REPLACEMENT), TermStyle::new(),
                    TermColors::new(fg, bg.unwrap_or(under)),
                    TermelMeta::origin(1).unwrap());
            }
        }
    }
}

/// Returns the foreground of a cell with the given pixels, and its background if it's opaque.
///
/// Returns `None` if all the pixels are transparent.
fn cell_colors(
    pixels: &[Option<TermColor>],
    tile: TermTile,
) -> Option<(TermColor, Option<TermColor>)> {
    let repeats = |color| pixels.iter().filter(|p| **p == color).count();
    // The first one among the most repeated.
    let most = |except| {
        let mut best = None;
        for &pixel in pixels.iter().filter(|p| p.is_some() && **p != except) {
            is! { best.is_none_or(|b| repeats(pixel) > repeats(b)), best = Some(pixel) }
        }
        best.flatten()
    };
    let fg = most(None)?;
    let opaque = !pixels.contains(&None) && !matches!(tile, TermTile::Braille);
    Some((fg, is! { opaque, Some(most(Some(fg)).unwrap_or(fg)), None }))
}

/// Returns whether `color` is closer to `a` than to `b`.
fn closest(color: TermColor, a: TermColor, b: TermColor) -> bool {
    is! { color == a, return true }
    is! { color == b, return false }
    let distance = |other: TermColor| {
        let (x, y) = (color.rgb_components()?, other.rgb_components()?);
        Some(x.iter().zip(y).map(|(x, y)| (*x as i32 - y as i32).pow(2)).sum::<i32>())
    };
    // The ones that aren't RGB can't be compared.
    match (distance(a), distance(b)) {
        (Some(a), Some(b)) => a <= b,
        _ => true,
    }
}
