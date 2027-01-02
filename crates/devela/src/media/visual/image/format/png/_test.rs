use crate::{ImageError, Png, PngError, RasterFormat};

/// A 3×5 gray image with a different filter in each row, its data in several chunks.
const FILTERS: [u8; 145] = [
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x05, 0x08, 0x00, 0x00, 0x00, 0x00, 0xA5, 0x1A, 0x09,
    0x7E, 0x00, 0x00, 0x00, 0x05, 0x49, 0x44, 0x41, 0x54, 0x78, 0xDA, 0x63, 0xE0, 0x12, 0x2B, 0x91,
    0x5C, 0xE7, 0x00, 0x00, 0x00, 0x05, 0x49, 0x44, 0x41, 0x54, 0xD1, 0x60, 0xE4, 0xE7, 0xE7, 0x42,
    0x85, 0x92, 0xAF, 0x00, 0x00, 0x00, 0x05, 0x49, 0x44, 0x41, 0x54, 0x67, 0xFA, 0x2B, 0xA7, 0xCB,
    0x57, 0xAD, 0x9C, 0x40, 0x00, 0x00, 0x00, 0x05, 0x49, 0x44, 0x41, 0x54, 0x7C, 0xE8, 0xD1, 0x65,
    0x16, 0x03, 0x70, 0x48, 0x64, 0x00, 0x00, 0x00, 0x05, 0x49, 0x44, 0x41, 0x54, 0xD6, 0x6F, 0xAC,
    0x00, 0x26, 0x2B, 0x13, 0x15, 0x9C, 0x00, 0x00, 0x00, 0x03, 0x49, 0x44, 0x41, 0x54, 0x01, 0x05,
    0x3D, 0xDD, 0x17, 0x9C, 0xC1, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60,
    0x82,
];
/// A 5×5 interlaced image with a palette of 4 colors, 2 of them translucent.
const INTERLACED: [u8; 121] = [
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x05, 0x02, 0x03, 0x00, 0x00, 0x01, 0x87, 0x06, 0xFE,
    0xE0, 0x00, 0x00, 0x00, 0x0C, 0x50, 0x4C, 0x54, 0x45, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00,
    0xFF, 0x00, 0x00, 0x00, 0xFF, 0x9B, 0xC0, 0x13, 0xDC, 0x00, 0x00, 0x00, 0x02, 0x74, 0x52, 0x4E,
    0x53, 0x00, 0x80, 0x9B, 0x2B, 0x4E, 0x18, 0x00, 0x00, 0x00, 0x1A, 0x49, 0x44, 0x41, 0x54, 0x78,
    0xDA, 0x63, 0x60, 0x00, 0x83, 0x06, 0x20, 0xEC, 0x60, 0x28, 0x60, 0xB8, 0x00, 0xC4, 0x39, 0x0E,
    0x0C, 0xC7, 0x0E, 0x00, 0x00, 0x2B, 0x98, 0x05, 0x6B, 0x06, 0x3A, 0x94, 0x59, 0x00, 0x00, 0x00,
    0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];
/// A 2×2 gray image of 16 bits.
const GRAY16: [u8; 75] = [
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x02, 0x10, 0x00, 0x00, 0x00, 0x00, 0x07, 0x4D, 0x8E,
    0xBB, 0x00, 0x00, 0x00, 0x12, 0x49, 0x44, 0x41, 0x54, 0x78, 0xDA, 0x63, 0x60, 0x64, 0xFA, 0xFF,
    0x8F, 0xA1, 0x81, 0x81, 0x81, 0x11, 0x00, 0x0F, 0x11, 0x02, 0x82, 0xDE, 0xE9, 0x60, 0x2C, 0x00,
    0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];
/// A 10×2 gray image of 1 bit.
const GRAY1: [u8; 71] = [
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x0A, 0x00, 0x00, 0x00, 0x02, 0x01, 0x00, 0x00, 0x00, 0x00, 0x49, 0x1A, 0x70,
    0x7D, 0x00, 0x00, 0x00, 0x0E, 0x49, 0x44, 0x41, 0x54, 0x78, 0xDA, 0x63, 0x58, 0xEF, 0xC0, 0xB0,
    0xDE, 0x01, 0x00, 0x06, 0x0F, 0x01, 0xDF, 0xE1, 0x28, 0x96, 0x20, 0x00, 0x00, 0x00, 0x00, 0x49,
    0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

#[test]
fn filters_and_split_data() {
    let mut out = [0; 20];
    assert_eq![Png::decode_buffer_len(&FILTERS), Ok(20)];
    assert_eq![Png::decoded_len_u8(&FILTERS), Ok(15)];
    let (extent, channels) = Png::decode_u8(&FILTERS, &mut out).unwrap();
    assert_eq![(extent.dim, channels), ([3, 5], 1)];
    assert_eq![out[..15], [10, 20, 40, 15, 30, 45, 12, 60, 90, 200, 100, 50, 205, 90, 55]];
}

#[test]
fn interlaced_with_palette() {
    assert_eq![Png::info(&INTERLACED).unwrap().format, RasterFormat::INDEXED8];
    assert_eq![Png::palette(&INTERLACED).map(<[_]>::len), Ok(4)];
    assert_eq![Png::transparency(&INTERLACED), Ok(&[0, 128][..])];
    let mut out = [0; 64];
    let _ = Png::decode_u8(&INTERLACED, &mut out).unwrap();
    let expected: [u8; 25] = core::array::from_fn(|i| ((i % 5 + i / 5) % 4) as u8);
    assert_eq![out[..25], expected];
}

#[test]
fn other_depths() {
    let mut out = [0; 32];
    let _ = Png::decode_u8(&GRAY16, &mut out).unwrap();
    let samples: [u16; 4] =
        core::array::from_fn(|i| u16::from_ne_bytes([out[2 * i], out[2 * i + 1]]));
    assert_eq![samples, [0x0102, 0xFFFE, 0x8000, 0x0001]];
    // the small gray depths are scaled
    let _ = Png::decode_u8(&GRAY1, &mut out).unwrap();
    let row = [255, 0, 255, 0, 255, 255, 255, 255, 0, 255];
    assert_eq![out[..10], row];
    assert_eq![out[10..20], row];
}

#[test]
fn errors() {
    let mut out = [0; 20];
    let mut decode = |image: &[u8]| Png::decode_u8(image, &mut out).map(|_| ());
    let png = |error| Err(ImageError::Png(error));
    for short in 0..FILTERS.len() {
        assert![decode(&FILTERS[..short]).is_err()];
    }
    let mut bad = FILTERS;
    bad[0] = 0;
    assert_eq![decode(&bad), Err(ImageError::InvalidMagicNumber)];
    // the header checksum
    bad = FILTERS;
    bad[32] ^= 1;
    assert_eq![decode(&bad), png(PngError::ChecksumMismatch)];
    // the end chunk checksum
    bad = FILTERS;
    bad[FILTERS.len() - 1] ^= 1;
    assert_eq![decode(&bad), png(PngError::ChecksumMismatch)];
    assert_eq![
        Png::decode_u8(&FILTERS, &mut out[..19]),
        Err(ImageError::InsufficientBuffer { needed: 20, available: 19 })
    ];
}

#[test]
fn encode_and_decode() {
    let pixels: [u8; 4 * 6 * 4] = core::array::from_fn(|i| (i / 9) as u8);
    let (mut work, mut image, mut out) = ([0; 200], [0; 300], [0; 200]);
    macro_rules! round {
        ($encode:ident, $channels:expr, $format:ident) => {
            let pixels = &pixels[..4 * 6 * $channels];
            let len = Png::$encode(pixels, 4, 6, &mut work, &mut image).unwrap();
            assert![len <= Png::max_encoded_len(4, 6, RasterFormat::$format).unwrap()];
            assert_eq![Png::info(&image[..len]).unwrap().format, RasterFormat::$format];
            let (extent, channels) = Png::decode_u8(&image[..len], &mut out).unwrap();
            assert_eq![(extent.dim, channels), ([4, 6], $channels)];
            assert_eq![&out[..pixels.len()], pixels];
        };
    }
    round!(encode_gray8, 1, GRAY8);
    round!(encode_rgb8, 3, RGB8);
    round!(encode_rgba8, 4, RGBA8);
}

#[test]
fn encode_palettes() {
    let mut palette = [[0; 3]; 256];
    for (i, color) in palette.iter_mut().enumerate() {
        *color = [i as u8, 0, 255];
    }
    for (colors, depth) in [(1, 1), (2, 1), (3, 2), (4, 2), (5, 4), (16, 4), (17, 8), (256, 8)] {
        let indices: [u8; 11 * 3] = core::array::from_fn(|i| (i * 7 % colors) as u8);
        let (mut work, mut image, mut out) = ([0; 40], [0; 900], [0; 40]);
        let palette = &palette[..colors];
        let len = Png::encode_indexed8(&indices, 11, 3, palette, &[9], &mut work, &mut image);
        let image = &image[..len.unwrap()];
        assert_eq![image[24], depth];
        assert_eq![Png::palette(image), Ok(palette)];
        assert_eq![Png::transparency(image), Ok(&[9][..])];
        let _ = Png::decode_u8(image, &mut out).unwrap();
        assert_eq![out[..33], indices];
    }
}

#[test]
fn encode_errors() {
    let (mut work, mut out) = ([0; 16], [0; 128]);
    let palette = [[0; 3]; 2];
    assert_eq![
        Png::encode_indexed8(&[0, 2], 2, 1, &palette, &[], &mut work, &mut out),
        Err(ImageError::InvalidPixel)
    ];
    assert![Png::encode_indexed8(&[0], 1, 1, &[], &[], &mut work, &mut out).is_err()];
    assert![Png::encode_gray8(&[], 0, 1, &mut work, &mut out).is_err()];
    assert![Png::encode_gray8(&[0; 3], 2, 2, &mut work, &mut out).is_err()];
    assert![Png::encode_gray8(&[0; 4], 2, 2, &mut work[..5], &mut out).is_err()];
    for short in 0..60 {
        assert![Png::encode_gray8(&[0; 4], 2, 2, &mut work, &mut out[..short]).is_err()];
    }
}

#[test]
fn at_compile_time() {
    const PIXELS: [u8; 15] = {
        let mut out = [0; 20];
        assert![Png::decode_u8(&FILTERS, &mut out).is_ok()];
        let mut pixels = [0; 15];
        pixels.copy_from_slice(out.split_at(15).0);
        pixels
    };
    assert_eq![PIXELS[..3], [10, 20, 40]];
}

#[test]
fn decode_to_rgba8() {
    // the palette and its transparency, from an interlaced image
    let mut indices = [0; 64];
    let _ = Png::decode_u8(&INTERLACED, &mut indices).unwrap();
    let palette = Png::palette(&INTERLACED).unwrap();
    let mut out = [0; 100];
    assert_eq![Png::decode_rgba8(&INTERLACED, &mut out).map(|e| e.dim), Ok([5, 5])];
    for (pixel, &index) in out.chunks(4).zip(&indices[..25]) {
        let [r, g, b] = palette[index as usize];
        let alpha = [0, 128, 255, 255][index as usize];
        assert_eq![pixel, [r, g, b, alpha]];
    }
    // 16-bit gray is rounded
    let (mut samples, mut out) = ([0; 10], [0; 16]);
    let _ = Png::decode_u8(&GRAY16, &mut samples).unwrap();
    let _ = Png::decode_rgba8(&GRAY16, &mut out).unwrap();
    for (pixel, sample) in out.chunks(4).zip(samples.chunks(2)) {
        let v = (u16::from_ne_bytes([sample[0], sample[1]]) as u32 * 255 + 32_767) / 65_535;
        assert_eq![pixel, [v as u8, v as u8, v as u8, 255]];
    }
    // a palette with a transparent color
    let (colors, mut work, mut png) = ([[7, 200, 9], [0, 0, 9]], [0; 16], [0; 100]);
    let len = Png::encode_indexed8(&[0, 1], 2, 1, &colors, &[0], &mut work, &mut png).unwrap();
    let mut out = [0; 8];
    let _ = Png::decode_rgba8(&png[..len], &mut out).unwrap();
    assert_eq![out, [7, 200, 9, 0, 0, 0, 9, 255]];
}
