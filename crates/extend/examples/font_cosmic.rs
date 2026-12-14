//
//! Render a multilingual specimen with system fonts or a single supplied font.
//

use devela::{Pnm, RasterByteSlice, RasterFormat, ext};
use devela_extend::media::font::{FontCosmic, TextCosmicAlign};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut fonts = match std::env::args_os().nth(1) {
        Some(path) => FontCosmic::from_bytes(std::fs::read(path)?).ok_or("invalid font")?,
        None => FontCosmic::system(),
    };
    let (w, h) = (960, 480);
    let mut pixels = [249, 246, 235].repeat(w * h);
    let mut dst =
        RasterByteSlice::dense_mut(RasterFormat::RGB8, ext![w as u32, h as u32], &mut pixels)
            .unwrap();
    let mut missing = 0;
    for (y, size, color, text) in [
        (28, 54., [154, 57, 28, 255], "devela · Tipografía"),
        (
            118,
            38.,
            [27, 55, 62, 255],
            "AVATAR · office · affinity\nÁrbol · pingüino · corazón\nΕλληνικά · Кириллица\nالسلام عليكم\nこんにちは世界",
        ),
    ] {
        let mut layout = fonts.layout(size, 65.).unwrap();
        layout.set_size(w as u32 - 60, h as u32 - y as u32);
        layout.set_text(text, None, Some(TextCosmicAlign::Center));
        layout.for_each_glyph(|_, _, id| missing += usize::from(id == 0));
        layout.draw_rgb8(&mut dst, [30, y], color).unwrap();
    }
    let mut ppm = vec![0; pixels.len() + 64];
    let len = Pnm::encode_p6_rgb8(&pixels, w, h, &mut ppm)?;
    std::fs::write("font_cosmic.ppm", &ppm[..len])?;
    println!("font_cosmic.ppm · {missing} missing glyphs");
    Ok(())
}
