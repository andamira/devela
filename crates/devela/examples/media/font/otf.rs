//
//! Draws a line of text with a TrueType font, saves it as a PGM image,
//! and previews it in the terminal.
//!
//! ```sh
//! cargo run --release --example font_otf -F std,otf,pnm,term -- FONT.ttf "some text" 96
//!
//! # alternatively:
//! ./x rre font_otf -F std,otf,pnm,term -- FONT.ttf "some text" 96
//! ```
//!
//! The text and the size of the em square, in pixels, are optional.
//! The font must have TrueType outlines: CFF ones are not read yet.
//! The preview needs a terminal with 24-bit color, and fits in `COLUMNS`.
//

use devela::{AffineMap2, Ansi, Extent2, FontGlyphId, Otf, OtfError, Pnm};
use devela::{RasterGrid, RasterPathFill};
use std::{env, error::Error, fs};

const TEXT: &str = "¡Feliz año!";
const PIXELS: f32 = 96.0;
const OUT: &str = "font_otf.pgm";
const USAGE: &str = "usage: font_otf FONT.ttf [TEXT] [PIXELS, from 1 to 1000]";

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

    let data = fs::read(path)?;
    let font = Otf::parse(&data)?;

    let image = Image::of_text(&font, &text, pixels)?;
    image.save(OUT)?;
    println!("saved {OUT}, {}×{}", image.width, image.height);

    // One column for each pixel, so the preview may need a smaller size.
    let columns: f32 = env::var("COLUMNS").ok().and_then(|c| c.parse().ok()).unwrap_or(80.0);
    let fits = pixels * (columns - 1.0) / image.width as f32;
    Image::of_text(&font, &text, pixels.min(fits))?.print();
    Ok(())
}

/// A grayscale image, white on black.
struct Image {
    gray: Vec<u8>,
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
            // Where the font's metrics put the left side of a glyph elsewhere
            // than its outline does, the metrics win.
            let [min, _] = outline.bounds();
            let shift = font
                .side_bearing_x(glyph)
                .map_or(0.0, |bearing| f32::from(bearing) - f32::from(min.x()));
            let place = AffineMap2::translating(shift, 0.0)
                .then(&AffineMap2::scaling(scale, -scale))
                .then(&AffineMap2::translating(pen, baseline));
            for command in outline {
                fill.command(command.mapped(&place));
            }
            pen += advance(glyph) * scale;
        }

        let (width, height) = (width as usize, height as usize);
        let mut gray = vec![0; width * height];
        for element in fill.elements() {
            let [x, y] = element.coord().dim;
            gray[y as usize * width + x as usize] = element.coverage().get();
        }
        Ok(Self { gray, width, height })
    }

    /// Writes the image to a PGM file.
    fn save(&self, path: &str) -> Result<(), Box<dyn Error>> {
        let mut pgm = vec![0; self.gray.len() + 32];
        let len = Pnm::encode_p5_gray8(&self.gray, self.width, self.height, &mut pgm)?;
        fs::write(path, &pgm[..len])?;
        Ok(())
    }

    /// Prints the image with half blocks: two rows of pixels for each line.
    fn print(&self) {
        let pixel = |x, y| [self.gray.get(y * self.width + x).copied().unwrap_or(0); 3];
        for y in (0..self.height).step_by(2) {
            for x in 0..self.width {
                print!("{}▀", Ansi::RGB(pixel(x, y), pixel(x, y + 1)));
            }
            println!("{}", Ansi::RESET);
        }
    }
}
