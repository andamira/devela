//
//! Turns the picture into the bytes that show it.
//

use super::{
    super::{
        fit::resize,
        host::prelude::*,
        info::{SEPARATOR, divide_in, place_status},
        layout::{Framing, Layout},
        session::Spectrum48Session as Session,
    },
    style::Style,
};
use core::mem;
use devela::{
    Error, KittyImage, Palette, RasterIndexed8, SixelColor, SixelEncoder, Zlib, ext, is, pos,
};
use devela::{TermColor, TermColors, TermGrid, TermRenderer, TermSize, TermStyle};
use devela::{TermTile, Termel, TermelMeta};
use devela_micros::{Spectrum48Picture, SpectrumColor};

type Cell = Termel<char, TermStyle, TermColors, TermelMeta>;
type Grid = TermGrid<Cell, Vec<Cell>>;

/// The numbers of the images in the terminal. They alternate, to not see how one is replaced.
const IMAGES: [KittyImage; 2] = [KittyImage::new(0x5A58_4801), KittyImage::new(0x5A58_4802)];

/// How the picture is shown.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shape {
    pub(super) style: Style,
    pub(super) framing: Framing,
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
    /// The pixels of a Kitty image, and then compressed.
    rgba: Vec<u8>,
    packed: Vec<u8>,
    encoded: Vec<u8>,
    /// Which of the images is shown.
    image: usize,
    /// The rows for the status.
    status: usize,
    output: Vec<u8>,
}

impl View {
    pub(super) fn new(size: TermSize, shape: Shape) -> Result<Self, Box<dyn Error>> {
        let grid = Self::grid(size)?;
        let cells = usize::from(size.cols) * usize::from(size.rows);
        let layout = Self::layout(size, shape, 0);
        Ok(Self {
            size,
            shape,
            layout,
            shown: grid.clone(),
            frame: grid,
            // Enough for cells that all have their own colors.
            render: TermRenderer::with_buf_len(size.cols, size.rows, 1024 + cells * 64),
            pixels: vec![],
            rgba: vec![],
            packed: vec![],
            encoded: vec![],
            image: 0,
            status: 0,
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
    pub(super) fn change(
        &mut self,
        size: TermSize,
        shape: Shape,
        session: &Session<'_>,
    ) -> Result<(), Box<dyn Error>> {
        let mut output = self.forget_images()?;
        *self = Self::new(size, shape)?;
        output.append(&mut self.output);
        self.output = output;
        // The question needs a row, even if the status is hidden.
        let status = is![session.is_asking(), "?".into(), session.status(&self.describe())];
        self.place_status(&status);
        Ok(())
    }
    /// Decides the rows of the status, that affects the place of the picture.
    fn place_status(&mut self, status: &str) {
        let layout = |rows| {
            let fits = rows < self.frame.height();
            fits.then(|| Self::layout(self.size, self.shape, rows))
        };
        (self.status, self.layout) = place_status(status, self.width(), layout);
    }
    /// The width for the texts.
    fn width(&self) -> usize {
        self.frame.width().saturating_sub(2)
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

    /// Returns the bytes that show the current state.
    pub(super) fn draw(&mut self, session: &Session<'_>) -> Result<&[u8], Box<dyn Error>> {
        self.render.clear_buffer();
        self.render.try_push_str("\x1b[?2026h")?; // everything at once
        let (picture, style) = (self.describe(), self.shape.style.name());
        let room = [self.width(), self.frame.height() - self.status];
        if let Some(lines) = session.page(&picture, Some(style), room) {
            (0..room[1]).for_each(|y| self.draw_text("", 0, y, TermStyle::default()));
            let widest = lines.iter().map(|line| line.chars().count()).max().unwrap_or(0);
            let x = self.width().saturating_sub(widest) / 2;
            let y = room[1].saturating_sub(lines.len()) / 2;
            for (i, line) in lines.iter().take(room[1]).enumerate() {
                self.draw_text(line, x, y + i, TermStyle::default());
            }
        } else {
            self.draw_picture(session.picture())?;
        }
        let first = self.frame.height() - self.status;
        let question = session.is_asking().then_some(Session::QUESTION);
        match question.or(session.message()) {
            Some(message) => {
                self.draw_text(message, 0, first, TermStyle::default());
                (1..self.status).for_each(|i| self.draw_text("", 0, first + i, TermStyle::DIM));
            }
            None => {
                let status = session.status(&picture);
                for (i, line) in divide_in(&status, self.width(), self.status).iter().enumerate() {
                    self.draw_text(line, 0, first + i, TermStyle::DIM);
                }
            }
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

    fn draw_picture(&mut self, picture: &Spectrum48Picture) -> Result<(), Box<dyn Error>> {
        match self.shape.style {
            Style::Tile(tile) => self.draw_tiles(picture, tile),
            Style::Kitty => self.draw_kitty(picture),
            Style::Sixel => self.draw_sixel(picture),
        }
    }
    /// Draws a text in a row, that is left without anything else.
    fn draw_text(&mut self, text: &str, x: usize, y: usize, style: TermStyle) {
        let Some(row) = self.frame.row_mut(y) else { return };
        row.fill(Cell::BLANK);
        for (cell, c) in row.iter_mut().skip(1 + x).zip(text.chars()) {
            // The name of a file can have anything.
            let c = is![c.is_control(), '?', c];
            *cell = Cell::from_value_meta(c, style, TermColors::default(), *cell.meta());
        }
    }

    /// Decides the size of the picture, leaving some rows for the status.
    fn layout(size: TermSize, shape: Shape, status: usize) -> Layout {
        let Shape { style, framing: Framing { border, scale } } = shape;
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
        let Shape { style, framing: Framing { border, scale } } = self.shape;
        let exact = match style {
            Style::Tile(tile) => {
                let dots = tile.pixels().dim.map(|n| n as usize);
                Layout::exact_cells(border, dots, Self::aspect(dots), scale)
            }
            _ => Layout::exact_cells(border, Self::cell(self.size), [1, 1], scale),
        };
        let ([cols, rows], exact) = ([self.size.cols, self.size.rows], [exact[0], exact[1] + 1]);
        let sign = is![usize::from(cols) >= exact[0] && usize::from(rows) >= exact[1], '≥', '<'];
        let (style, scale) = (style.name(), self.layout.scale());
        let [exact_cols, exact_rows] = exact;
        let mut text =
            format!("{style} {scale}{SEPARATOR}{cols}×{rows} {sign} {exact_cols}×{exact_rows}");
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
        let room = [self.frame.width(), self.frame.height() - self.status];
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
        // Compressed, it takes around a hundredth, looking back one pixel and one row.
        self.rgba.clear();
        // The dots outside of the picture don't have a color, and are transparent.
        let color = |&i: &u8| colors.get(usize::from(i)).copied().unwrap_or_default();
        self.rgba.extend(self.pixels.iter().flat_map(color));
        self.packed.resize(Zlib::max_encoded_len(self.rgba.len()), 0);
        let row = u16::try_from(w * 4).unwrap_or(0); // 0 is ignored
        let packed = Zlib::new(&[4, row]).encode_to_slice(&self.rgba, &mut self.packed)?;
        self.encoded.resize(KittyImage::encoded_data_len(packed) + 64, 0);
        let (new, old) = (IMAGES[self.image], IMAGES[self.image ^ 1]);
        self.image ^= 1;
        let len = new.encode_zlib(extent, &self.packed[..packed], &mut self.encoded)?;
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

#[cfg(test)]
mod _test {
    use super::*;
    use devela::TermTile;

    #[test]
    fn images_of_any_size() {
        // Some leave dots around the picture.
        for (cols, rows, x, y) in [(250, 60, 2500, 1320), (101, 31, 909, 589), (20, 8, 160, 128)] {
            let size = TermSize { cols, rows, x, y };
            for style in [Style::Kitty, Style::Sixel] {
                let mut view =
                    View::new(size, Shape { style, framing: Framing::default() }).unwrap();
                view.draw_picture(&Spectrum48Picture::new()).unwrap();
            }
        }
    }

    #[test]
    fn status_rows_never_reduce_the_screen() {
        let status = "a name that is long · 1x · 100×30 < 130×51 · F10 quit · F9 style · F4 border";
        for (cols, rows, expected) in [(40, 30, 3), (40, 12, 1), (200, 30, 1), (3, 2, 1), (1, 2, 1)]
        {
            let size = TermSize { cols, rows, x: 0, y: 0 };
            for style in [Style::Tile(TermTile::Octant), Style::Kitty, Style::Sixel] {
                let mut view =
                    View::new(size, Shape { style, framing: Framing::default() }).unwrap();
                view.place_status("1x");
                let screen = view.layout.screen;
                view.place_status(status);
                assert_eq!((view.status, view.layout.screen), (expected, screen), "{cols}");
                view.draw_picture(&Spectrum48Picture::new()).unwrap();
            }
        }
    }
}
