//
//! Draws a line of colored text with an OpenType or TrueType font, saves it as
//! a PPM image, and previews it in the terminal.
//!
//! ```sh
//! cargo run --release --example font_otf -F std,otf,pnm,color,term -- FONT.ttf "some text" 96 0
//!
//! # alternatively:
//! ./x rre font_otf -F std,otf,pnm,color,term -- FONT.ttf "some text" 96 0
//! ```
//!
//! The text, the size of the em square in pixels, and which font of a
//! collection to use, are optional.
//! The preview needs a terminal with 24-bit color, and fits in `COLUMNS`.
//

use devela::{
    AffineMap2, Ansi, Extent2, FontGlyphId, Otf, OtfCollection, OtfError, OtfOutlineKind, Pnm, Rgb8,
};
use devela::{RasterBuf, RasterFormat, RasterGrid, RasterPathFill, RasterSlice};
use std::{env, error::Error, fs};

const TEXT: &str = "¡Feliz año!";
const PIXELS: f32 = 96.0;
const OUT: &str = "font_otf.ppm";
const USAGE: &str = "usage: font_otf FONT [TEXT] [PIXELS, from 1 to 1000] [INDEX]";

const BACKGROUND: Rgb8 = Rgb8::new(20, 22, 30);
/// The ink goes from left to right, through one pair of colors above the middle
/// of the lowercase letters, and through another one below it.
const UPPER: [Rgb8; 2] = [Rgb8::new(255, 196, 64), Rgb8::new(255, 72, 144)];
const LOWER: [Rgb8; 2] = [Rgb8::new(64, 224, 208), Rgb8::new(144, 104, 255)];

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("{USAGE}");
        return Ok(());
    };
    let text = args.next().unwrap_or_else(|| TEXT.into());
    let pixels = args.next().map_or(Ok(PIXELS), |arg| arg.parse())?;
    if !(1.0..=1000.0).contains(&pixels) {
        eprintln!("{USAGE}");
        return Ok(());
    }

    let index = args.next().map_or(Ok(0), |arg| arg.parse())?;

    let data = fs::read(path)?;
    // A file holds either one font, or a collection of them.
    let font = match OtfCollection::parse(&data) {
        Ok(collection) => {
            let font = collection.font(index)?;
            println!("font {index} of a collection of {}", collection.font_count());
            font
        }
        Err(OtfError::NotCollection) => Otf::parse(&data)?,
        Err(error) => return Err(error.into()),
    };

    let image = Image::of_text(&font, &text, pixels)?;
    image.save(OUT)?;
    println!("saved {OUT}, {}×{}", image.width, image.height);

    // One column for each pixel, so the preview may need a smaller size.
    let columns: f32 = env::var("COLUMNS").ok().and_then(|c| c.parse().ok()).unwrap_or(80.0);
    let fits = pixels * (columns - 1.0) / image.width as f32;
    Image::of_text(&font, &text, pixels.min(fits))?.print();
    Ok(())
}

/// An RGB image.
struct Image {
    rgb: Vec<[u8; 3]>,
    width: usize,
    height: usize,
}

impl Image {
    /// Draws a line of `text`, with an em square of `pixels` to each side.
    fn of_text(font: &Otf, text: &str, pixels: f32) -> Result<Self, OtfError> {
        // Fonts measure in their own units, with `y` growing upwards.
        let scale = pixels / f32::from(font.units_per_em());
        let margin = pixels / 8.0;

        // Characters missing from the font get its glyph for that case.
        let glyphs: Vec<FontGlyphId> =
            text.chars().map(|c| font.glyph_id(c).unwrap_or(FontGlyphId::NOTDEF)).collect();
        let advance = |glyph| f32::from(font.advance_x(glyph).unwrap_or(0));
        let length: f32 = glyphs.iter().map(|&glyph| advance(glyph)).sum();

        let width = (length * scale + margin * 2.0).ceil() as u32;
        let ascent = f32::from(font.ascent()) * scale;
        let descent = f32::from(font.descent()) * scale;
        let height = (ascent + descent + margin * 2.0).ceil() as u32;

        // The whole line is a single path.
        let grid = RasterGrid::new(Extent2::new([width, height]));
        let mut cells = vec![0.0; RasterPathFill::cells_len(grid).expect("a small enough grid")];
        let mut fill = RasterPathFill::new(grid, &mut cells).expect("enough cells");

        let (mut pen, baseline) = (margin, margin + ascent);
        for glyph in glyphs {
            let outline = font.outline(glyph)?;
            // Where a TrueType font's metrics put the left side of a glyph
            // elsewhere than its outline does, the metrics win.
            let [min, _] = outline.bounds();
            let shift = match (font.outline_kind(), font.side_bearing_x(glyph)) {
                (OtfOutlineKind::Glyf, Some(bearing)) => f32::from(bearing) - f32::from(min.x()),
                _ => 0.0,
            };
            let place = AffineMap2::translating(shift, 0.0)
                .then(&AffineMap2::scaling(scale, -scale))
                .then(&AffineMap2::translating(pen, baseline));
            for command in outline {
                fill.command(command.mapped(&place));
            }
            pen += advance(glyph) * scale;
        }

        let (width, height) = (width as usize, height as usize);
        // The fill gives the coverage of each cell; its color is ours to choose.
        let mut rgb = vec![BACKGROUND.into_array(); width * height];
        let mut raster = RasterSlice::dense_mut(RasterFormat::RGB8, grid.extent(), &mut rgb)
            .expect("a valid RGB8 raster");
        let middle = (baseline - ascent * 0.3) as u32;
        raster.raster_paint_elements(fill.elements(), |element, under| {
            let [x, y] = element.coord().dim;
            let [left, right] = if y < middle { UPPER } else { LOWER };
            let ink = left.mix(right, (x as usize * 255 / width) as u8);
            Rgb8::from_array(under).mix(ink, element.coverage().get()).into_array()
        });
        Ok(Self { rgb, width, height })
    }

    /// Writes the image to a PPM file.
    fn save(&self, path: &str) -> Result<(), Box<dyn Error>> {
        let mut ppm = vec![0; self.rgb.len() * 3 + 32];
        let bytes = self.rgb.as_flattened();
        let len = Pnm::encode_p6_rgb8(bytes, self.width, self.height, &mut ppm)?;
        fs::write(path, &ppm[..len])?;
        Ok(())
    }

    /// Prints the image with half blocks: two rows of pixels for each line.
    fn print(&self) {
        let background = BACKGROUND.into_array();
        let pixel = |x, y| self.rgb.get(y * self.width + x).copied().unwrap_or(background);
        for y in (0..self.height).step_by(2) {
            for x in 0..self.width {
                print!("{}▀", Ansi::RGB(pixel(x, y), pixel(x, y + 1)));
            }
            println!("{}", Ansi::RESET);
        }
    }
}
