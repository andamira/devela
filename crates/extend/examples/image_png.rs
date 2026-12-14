//
//! Encode one RGB raster twice and verify both decoders.
//

use devela::{Pnm, RasterByteSlice, RasterFormat, ext};
use devela_extend::media::visual::image::ImagePng;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const SIDE: usize = 256;
    let mut pixels = Vec::with_capacity(SIDE * SIDE * 3);
    for y in 0..=255u8 {
        for x in 0..=255u8 {
            pixels.extend_from_slice(&[x ^ y, x & y, 255 - (x | y)]);
        }
    }
    let extent = ext![SIDE as u32, SIDE as u32];
    let raster = RasterByteSlice::dense(RasterFormat::RGB8, extent, &pixels).unwrap();

    let mut ppm = vec![0; pixels.len() + 64];
    let len = Pnm::encode_p6_rgb8(raster.bytes(), SIDE, SIDE, &mut ppm)?;
    ppm.truncate(len);
    let mut png = Vec::new();
    ImagePng::encode(raster, &mut png)?;

    assert_eq!(Pnm::decoded_info_u8(&ppm)?, ImagePng::decoded_info_u8(&png)?);
    let mut decoded = vec![0; pixels.len()];
    let (size, channels) = Pnm::decode_u8(&ppm, &mut decoded)?;
    assert_eq!((size.dim, channels), ([SIDE, SIDE], 3));
    assert_eq!(decoded, pixels);
    decoded.fill(0);
    let view = ImagePng::decode_into(&png, &mut decoded)?;
    assert_eq!(view.bytes(), pixels);

    std::fs::write("xor.ppm", &ppm)?;
    std::fs::write("xor.png", &png)?;
    println!("Identical pixels in xor.ppm ({} bytes) and xor.png ({} bytes)", ppm.len(), png.len());
    Ok(())
}
