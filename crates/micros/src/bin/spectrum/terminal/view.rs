//
//! Turns the picture into the bytes that show it.
//

use super::{
    fit::{Scale, resize},
    layout::{Border, Layout},
    style::Style,
};
use devela::{Error, KittyImage, Palette, RasterIndexed8, SixelColor, SixelEncoder, ext, is, pos};
use devela::{TermColor, TermColors, TermGrid, TermRenderer, TermSize, TermStyle};
use devela::{TermTile, Termel, TermelMeta};
use devela_micros::{Spectrum48Picture, SpectrumColor};
use std::mem;

type Cell = Termel<char, TermStyle, TermColors, TermelMeta>;
type Grid = TermGrid<Cell, Vec<Cell>>;

/// The numbers of the images in the terminal. They alternate, to not see how one is replaced.
const IMAGES: [KittyImage; 2] = [KittyImage::new(0x5A58_4801), KittyImage::new(0x5A58_4802)];

/// What separates the parts of the status. It can be divided there.
pub(super) const SEPARATOR: &str = " · ";
/// The most rows for the status.
const STATUS_ROWS: usize = 3;

/// How the picture is shown.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shape {
    pub(super) style: Style,
    pub(super) border: Border,
    pub(super) scale: Scale,
}

pub(super) struct View {
    size: TermSize,
    shape: Shape,
    layout: Layout,
    /// What the terminal shows, and what it should show.
    shown: Grid,
    frame: Grid,
    render: TermRenderer<Vec<u8>>,
    /// The picture in its final size.
    pixels: Vec<u8>,
    encoded: Vec<u8>,
    /// Which of the images is shown.
    image: usize,
    /// The rows of the status, and what is shown instead for a while.
    status: Vec<String>,
    message: Option<String>,
    output: Vec<u8>,
}

impl View {
    pub(super) fn new(size: TermSize, shape: Shape) -> Result<Self, Box<dyn Error>> {
        let grid = Self::grid(size)?;
        let cells = usize::from(size.cols) * usize::from(size.rows);
        let layout = Self::layout(size, shape, 1);
        Ok(Self {
            size,
            shape,
            layout,
            shown: grid.clone(),
            frame: grid,
            // Enough for cells that all have their own colors.
            render: TermRenderer::with_buf_len(size.cols, size.rows, 1024 + cells * 64),
            pixels: vec![],
            encoded: vec![],
            image: 0,
            status: vec![String::new()],
            message: None,
            // It starts from a clean screen.
            output: b"\x1b[0m\x1b[2J".into(),
        })
    }
    fn grid(size: TermSize) -> Result<Grid, Box<dyn Error>> {
        let (cols, rows) = (usize::from(size.cols), usize::from(size.rows));
        is! { cols == 0 || rows < 2, return Err("the terminal is too small".into()) }
        Ok(TermGrid::new(vec![Cell::BLANK; cols * rows], ext!(cols, rows))?)
    }

    /// Changes everything that affects how it looks, starting again from a clean screen.
    pub(super) fn change(&mut self, size: TermSize, shape: Shape) -> Result<(), Box<dyn Error>> {
        let mut output = self.forget_images()?;
        *self = Self::new(size, shape)?;
        output.append(&mut self.output);
        self.output = output;
        Ok(())
    }
    /// Returns the bytes that remove the images.
    pub(super) fn forget_images(&self) -> Result<Vec<u8>, Box<dyn Error>> {
        let (mut output, mut buf) = (vec![], [0; 64]);
        if self.shape.style == Style::Kitty {
            for image in IMAGES {
                let len = image.delete(&mut buf)?;
                output.extend(&buf[..len]);
            }
        }
        Ok(output)
    }

    /// Changes the status, that takes several rows if it's too long and they don't make
    /// the screen smaller.
    ///
    /// The picture can move, so it's better to call it only after changing the view.
    pub(super) fn set_status(&mut self, status: &str) {
        let mut rows = divide(status, self.frame.width().saturating_sub(2));
        while rows.len() > 1 {
            if rows.len() <= STATUS_ROWS && rows.len() < self.frame.height() {
                let layout = Self::layout(self.size, self.shape, rows.len());
                if layout.screen == self.layout.screen {
                    self.layout = layout;
                    break;
                }
            }
            let last = rows.pop().unwrap();
            let row = rows.last_mut().unwrap();
            *row = [row, last.as_str()].join(SEPARATOR);
        }
        self.status = rows;
    }
    /// Shows a message instead of the status, or shows it again.
    pub(super) fn set_message(&mut self, message: Option<&str>) {
        self.message = message.map(Into::into);
    }

    /// Returns the bytes that show the current picture and status.
    pub(super) fn draw(&mut self, picture: &Spectrum48Picture) -> Result<&[u8], Box<dyn Error>> {
        self.render.clear_buffer();
        self.render.try_push_str("\x1b[?2026h")?; // everything at once
        let first = self.frame.height() - self.status.len();
        for (i, status) in self.status.iter().enumerate() {
            let line = match &self.message {
                Some(message) => is![i == 0, message, ""],
                None => status,
            };
            let row = self.frame.row_mut(first + i).unwrap();
            row.fill(Cell::BLANK);
            for (cell, c) in row.iter_mut().skip(1).zip(line.chars()) {
                // The name of a file can have anything.
                let c = is![c.is_control(), '?', c];
                let meta = *cell.meta();
                *cell = Cell::from_value_meta(c, TermStyle::DIM, TermColors::default(), meta);
            }
        }
        match self.shape.style {
            Style::Tile(tile) => self.draw_tiles(picture, tile)?,
            Style::Kitty => self.draw_kitty(picture)?,
            Style::Sixel => self.draw_sixel(picture)?,
        }
        // Only the rows that have changed.
        for y in 0..self.frame.height() {
            if self.frame.row(y) != self.shown.row(y) {
                self.render.try_render_grid_at(&self.frame.view_rows(y..y + 1), 0, y as u16)?;
            }
        }
        self.shown.clone_from(&self.frame);
        self.render.try_push_str("\x1b[?2026l")?;
        self.output.extend(self.render.buffered());
        self.encoded.clear();
        mem::swap(&mut self.encoded, &mut self.output);
        Ok(&self.encoded)
    }

    /// Decides the size of the picture, leaving some rows for the status.
    fn layout(size: TermSize, shape: Shape, status: usize) -> Layout {
        let Shape { style, border, scale } = shape;
        let room = [size.cols.into(), usize::from(size.rows).saturating_sub(status).max(1)];
        match style {
            Style::Tile(tile) => {
                let dots = tile.pixels().dim.map(|n| n as usize);
                Layout::dots(border, room, dots, Self::aspect(dots), scale)
            }
            Style::Sixel => Layout::dots(border, room, Self::cell(size), [1, 1], scale),
            // The terminal enlarges it.
            Style::Kitty => Layout::scaled(border, room, Self::cell(size), scale),
        }
    }
    /// The aspect of the dots of a tile, counting the cells twice as tall as wide.
    fn aspect([across, down]: [usize; 2]) -> [usize; 2] {
        [down, across * 2]
    }
    /// The size of a cell in pixels, or a common one if the terminal doesn't tell.
    fn cell(size: TermSize) -> [usize; 2] {
        match size.pixels_per_cell() {
            (0, _) | (_, 0) => [8, 16],
            (width, height) => [width.into(), height.into()],
        }
    }

    /// Describes how the picture is shown: the size of a pixel, the size of the terminal
    /// compared with the one that shows every pixel, both in cells, and the size of a cell.
    pub(super) fn describe(&self) -> String {
        let Shape { style, border, scale } = self.shape;
        let exact = match style {
            Style::Tile(tile) => {
                let dots = tile.pixels().dim.map(|n| n as usize);
                Layout::exact_cells(border, dots, Self::aspect(dots), scale)
            }
            _ => Layout::exact_cells(border, Self::cell(self.size), [1, 1], scale),
        };
        let ([cols, rows], exact) = ([self.size.cols, self.size.rows], [exact[0], exact[1] + 1]);
        let sign = is![usize::from(cols) >= exact[0] && usize::from(rows) >= exact[1], '≥', '<'];
        let percent = self.layout.percent();
        let decimals = format!("{:02}", percent % 100);
        let decimals = decimals.trim_end_matches('0');
        let dot = is![decimals.is_empty(), "", "."];
        let mut text = format!(
            "{} {}{dot}{decimals}x{SEPARATOR}{cols}×{rows} {sign} {}×{}",
            style.name(),
            percent / 100,
            exact[0],
            exact[1],
        );
        if let (width @ 1.., height @ 1..) = self.size.pixels_per_cell() {
            text += &format!("{SEPARATOR}{width}×{height}px");
        }
        text
    }

    /// Changes the size of the picture, returning its size in dots.
    fn resize(&mut self, picture: &Spectrum48Picture) -> [usize; 2] {
        let (source, layout) = (picture.rows(), &self.layout);
        let size = [Spectrum48Picture::WIDTH, Spectrum48Picture::HEIGHT].map(usize::from);
        let (columns, rows) = (&layout.columns, &layout.rows);
        resize(|x, y| source[y][x], size, columns, rows, &mut self.pixels);
        [columns.len(), rows.len()]
    }
    /// Returns the first cell of the picture, to have it centred.
    fn origin(&self) -> [usize; 2] {
        let room = [self.frame.width(), self.frame.height() - self.status.len()];
        [0, 1].map(|i| room[i].saturating_sub(self.layout.cells[i]) / 2)
    }

    fn draw_tiles(
        &mut self,
        picture: &Spectrum48Picture,
        tile: TermTile,
    ) -> Result<(), Box<dyn Error>> {
        let size = self.resize(picture);
        let colors = SpectrumColor::PALETTE_RGB8.map(TermColor::rgb);
        let extent = ext!(size[0] as u32, size[1] as u32);
        let raster = RasterIndexed8::dense(extent, &self.pixels, Palette::new(&colors[..]))
            .ok_or("wrong picture size")?;
        let [x, y] = self.origin();
        self.frame.draw_indexed(raster, tile, pos!(x, y));
        Ok(())
    }

    fn draw_kitty(&mut self, picture: &Spectrum48Picture) -> Result<(), Box<dyn Error>> {
        let ([w, h], [x, y], cells) = (self.resize(picture), self.origin(), self.layout.cells);
        let colors = SpectrumColor::PALETTE_RGB8.map(|[r, g, b]| [r, g, b, 0xFF]);
        let extent = ext!(w as u32, h as u32);
        let raster = RasterIndexed8::dense(extent, &self.pixels, Palette::new(&colors[..]))
            .ok_or("wrong picture size")?;
        self.encoded.resize(KittyImage::encoded_len(extent) + 64, 0);
        let (new, old) = (IMAGES[self.image], IMAGES[self.image ^ 1]);
        self.image ^= 1;
        let len = new.encode_indexed(raster, &mut self.encoded)?;
        self.output.extend(&self.encoded[..len]);
        self.output.extend(format!("\x1b[{};{}H", y + 1, x + 1).as_bytes());
        let len = new.place(1, ext!(cells[0] as u16, cells[1] as u16), 0, &mut self.encoded)?;
        self.output.extend(&self.encoded[..len]);
        let len = old.delete(&mut self.encoded)?;
        self.output.extend(&self.encoded[..len]);
        Ok(())
    }

    fn draw_sixel(&mut self, picture: &Spectrum48Picture) -> Result<(), Box<dyn Error>> {
        let (size, [x, y]) = (self.resize(picture), self.origin());
        // Terminals draw bands of 6 pixels, and the last one can't touch the status.
        let size = [size[0], (size[1] - size[1] % 6).max(1)];
        self.pixels.truncate(size[0] * size[1]);

        let colors = SpectrumColor::PALETTE_RGB8.map(|[r, g, b]| SixelColor::from_rgb888(r, g, b));
        let extent = ext!(size[0] as u32, size[1] as u32);
        let raster = RasterIndexed8::dense(extent, &self.pixels, Palette::new(&colors[..]))
            .ok_or("wrong picture size")?;
        self.encoded.resize(4096 + self.pixels.len() * 3, 0);
        let len = SixelEncoder::encode_indexed(raster, &mut self.encoded)?;
        self.output.extend(format!("\x1b[{};{}H", y + 1, x + 1).as_bytes());
        self.output.extend(&self.encoded[..len]);
        Ok(())
    }
}

/// Divides a status in rows of some `width`, by its separators.
fn divide(status: &str, width: usize) -> Vec<String> {
    let mut rows: Vec<String> = vec![];
    for part in status.split(SEPARATOR) {
        let len = |text: &str| text.chars().count();
        match rows.last_mut() {
            Some(row) if len(row) + len(SEPARATOR) + len(part) <= width => {
                row.push_str(SEPARATOR);
                row.push_str(part);
            }
            _ => rows.push(part.into()),
        }
    }
    rows
}

#[cfg(test)]
mod _test {
    use super::*;
    use devela::TermTile;

    #[test]
    fn divided_status() {
        assert_eq!(divide("ab · cd · ef", 20), ["ab · cd · ef"]);
        assert_eq!(divide("ab · cd · ef", 7), ["ab · cd", "ef"]);
        assert_eq!(divide("ab · cd · ef", 6), ["ab", "cd", "ef"]);
        assert_eq!(divide("long name · b", 4), ["long name", "b"]);
    }
    #[test]
    fn status_rows_never_reduce_the_screen() {
        let status = "a name that is long · 1x · 100×30 < 130×51 · F10 quit · F9 style · F4 border";
        for (cols, rows, expected) in [(40, 30, 3), (40, 12, 1), (200, 30, 1), (3, 2, 1), (1, 2, 1)]
        {
            let size = TermSize { cols, rows, x: 0, y: 0 };
            for style in [Style::Tile(TermTile::Octant), Style::Kitty, Style::Sixel] {
                let mut view =
                    View::new(size, Shape { style, border: Border::Auto, scale: Scale::Fill })
                        .unwrap();
                let screen = view.layout.screen;
                view.set_status(status);
                assert_eq!((view.status.len(), view.layout.screen), (expected, screen), "{cols}");
                view.draw(&Spectrum48Picture::new()).unwrap();
            }
        }
    }
}
