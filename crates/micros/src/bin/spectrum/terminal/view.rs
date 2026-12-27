//
//! Turns the picture into the bytes that show it.
//

use super::{
    fit::{exact, fit, resize},
    style::Style,
};
use devela::{Error, KittyImage, Palette, RasterIndexed8, SixelColor, SixelEncoder, ext, is, pos};
use devela::{TermColor, TermColors, TermGrid, TermRenderer, TermSize, TermStyle};
use devela::{TermTile, Termel, TermelMeta};
use devela_micros::{Spectrum48Picture, SpectrumColor};

type Cell = Termel<char, TermStyle, TermColors, TermelMeta>;
type Grid = TermGrid<Cell, Vec<Cell>>;

/// The numbers of the images in the terminal. They alternate, to not see how one is replaced.
const IMAGES: [KittyImage; 2] = [KittyImage::new(0x5A58_4801), KittyImage::new(0x5A58_4802)];

pub(super) struct View {
    size: TermSize,
    style: Style,
    border: bool,
    /// What the terminal shows, and what it should show.
    shown: Grid,
    frame: Grid,
    render: TermRenderer<Vec<u8>>,
    /// The picture in its final size.
    pixels: Vec<u8>,
    encoded: Vec<u8>,
    /// Which of the images is shown.
    image: usize,
    status: String,
    output: Vec<u8>,
}

impl View {
    pub(super) fn new(size: TermSize, style: Style, border: bool) -> Result<Self, Box<dyn Error>> {
        let grid = Self::grid(size)?;
        let cells = usize::from(size.cols) * usize::from(size.rows);
        Ok(Self {
            size,
            style,
            border,
            shown: grid.clone(),
            frame: grid,
            // Enough for cells that all have their own colors.
            render: TermRenderer::with_buf_len(size.cols, size.rows, 1024 + cells * 64),
            pixels: vec![],
            encoded: vec![],
            image: 0,
            status: String::new(),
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
        style: Style,
        border: bool,
    ) -> Result<(), Box<dyn Error>> {
        let mut output = self.forget_images()?;
        let status = std::mem::take(&mut self.status);
        *self = Self::new(size, style, border)?;
        output.append(&mut self.output);
        (self.output, self.status) = (output, status);
        Ok(())
    }
    /// Returns the bytes that remove the images.
    pub(super) fn forget_images(&self) -> Result<Vec<u8>, Box<dyn Error>> {
        let (mut output, mut buf) = (vec![], [0; 64]);
        if self.style == Style::Kitty {
            for image in IMAGES {
                let len = image.delete(&mut buf)?;
                output.extend(&buf[..len]);
            }
        }
        Ok(output)
    }

    pub(super) fn set_status(&mut self, status: &str) {
        self.status.clear();
        self.status.push_str(status);
    }

    /// Returns the bytes that show the current picture and status.
    pub(super) fn draw(&mut self, picture: &Spectrum48Picture) -> Result<&[u8], Box<dyn Error>> {
        self.render.clear_buffer();
        self.render.try_push_str("\x1b[?2026h")?; // everything at once
        let last = self.frame.height() - 1;
        let line = self.status.chars().chain(std::iter::repeat(' '));
        self.frame.row_mut(last).unwrap().fill(Cell::BLANK);
        for (cell, c) in self.frame.row_mut(last).unwrap().iter_mut().skip(1).zip(line) {
            // The name of a file can have anything.
            let c = is![c.is_control(), '?', c];
            *cell = Cell::from_value_meta(c, TermStyle::DIM, TermColors::default(), *cell.meta());
        }
        match self.style {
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
        std::mem::swap(&mut self.encoded, &mut self.output);
        Ok(&self.encoded)
    }

    /// Returns the size of the source, and changes the size of the picture to the given one.
    fn resize(&mut self, picture: &Spectrum48Picture, size: [usize; 2]) {
        let rows = picture.rows();
        let source = self.source();
        let left = (usize::from(Spectrum48Picture::WIDTH) - source[0]) / 2;
        let top = (usize::from(Spectrum48Picture::HEIGHT) - source[1]) / 2;
        resize(|x, y| rows[top + y][left + x], source, size, &mut self.pixels);
    }
    /// The size of the part of the picture that is shown.
    fn source(&self) -> [usize; 2] {
        is![self.border, [320, 240], [256, 192]]
    }
    /// The size of the terminal, in cells.
    pub(super) fn size(&self) -> [usize; 2] {
        [self.frame.width(), self.frame.height()]
    }
    /// The smallest size of the terminal that shows every pixel, in cells, with the status.
    pub(super) fn exact_size(&self) -> [usize; 2] {
        let (size, dots) = match self.style {
            Style::Tile(tile) => {
                let dots = tile.pixels().dim.map(|n| n as usize);
                (exact(self.source(), Self::aspect(dots)), dots)
            }
            Style::Kitty | Style::Sixel => (self.source(), self.cell()),
        };
        [size[0].div_ceil(dots[0]), size[1].div_ceil(dots[1]) + 1]
    }
    /// The size of a cell in pixels, if the terminal tells it.
    pub(super) fn cell_pixels(&self) -> Option<[u16; 2]> {
        let (width, height) = self.size.pixels_per_cell();
        (width > 0 && height > 0).then_some([width, height])
    }
    /// The aspect of the dots of a tile, counting the cells twice as tall as wide.
    fn aspect([across, down]: [usize; 2]) -> [usize; 2] {
        [down, across * 2]
    }
    /// The cells for the picture. The last row is for the status.
    fn room(&self) -> [usize; 2] {
        [self.frame.width(), self.frame.height() - 1]
    }
    /// The size of a cell in pixels, or a common one if the terminal doesn't tell.
    fn cell(&self) -> [usize; 2] {
        self.cell_pixels().unwrap_or([8, 16]).map(usize::from)
    }
    /// Returns where to put something to have it centred.
    fn centre(&self, cells: [usize; 2]) -> [usize; 2] {
        let room = self.room();
        [0, 1].map(|i| room[i].saturating_sub(cells[i]) / 2)
    }

    fn draw_tiles(
        &mut self,
        picture: &Spectrum48Picture,
        tile: TermTile,
    ) -> Result<(), Box<dyn Error>> {
        let dots = tile.pixels().dim.map(|n| n as usize);
        let ([across, down], room) = (dots, self.room());
        let room = [room[0] * across, room[1] * down];
        let size = fit(self.source(), room, Self::aspect(dots));
        self.resize(picture, size);
        let colors = SpectrumColor::PALETTE_RGB8.map(TermColor::rgb);
        let extent = ext!(size[0] as u32, size[1] as u32);
        let raster = RasterIndexed8::dense(extent, &self.pixels, Palette::new(&colors[..]))
            .ok_or("wrong picture size")?;
        let [x, y] = self.centre([size[0].div_ceil(across), size[1].div_ceil(down)]);
        self.frame.draw_indexed(raster, tile, pos!(x, y));
        Ok(())
    }

    fn draw_kitty(&mut self, picture: &Spectrum48Picture) -> Result<(), Box<dyn Error>> {
        let (source, room, cell) = (self.source(), self.room(), self.cell());
        // The terminal enlarges it, to any size.
        let (space, [w, h]) = ([room[0] * cell[0], room[1] * cell[1]], source);
        let width = space[0].min(space[1] * w / h);
        let cells = [width / cell[0], width * h / w / cell[1]].map(|n| n.max(1));
        let [x, y] = self.centre(cells);
        self.resize(picture, source);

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
        let (room, cell) = (self.room(), self.cell());
        let size = fit(self.source(), [room[0] * cell[0], room[1] * cell[1]], [1, 1]);
        self.resize(picture, size);
        // Terminals draw bands of 6 pixels, and the last one can't touch the status.
        let size = [size[0], (size[1] - size[1] % 6).max(1)];
        self.pixels.truncate(size[0] * size[1]);
        let [x, y] = self.centre([size[0].div_ceil(cell[0]), size[1].div_ceil(cell[1])]);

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
