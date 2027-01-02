use crate::{ImageError, Qoi, QoiError, RasterFormat};

/// A 3×3 RGBA image that uses every kind of chunk, as the reference encoder writes it.
#[rustfmt::skip]
const PIXELS: [[u8; 4]; 9] = [
    [0, 0, 0, 255], [0, 0, 0, 255], [0, 0, 0, 255],
    [1, 0, 255, 255], [21, 20, 19, 255], [200, 100, 50, 255],
    [200, 100, 50, 128], [1, 0, 255, 255], [1, 0, 255, 255],
];
#[rustfmt::skip]
const IMAGE: [u8; 37] = [
    b'q', b'o', b'i', b'f', 0, 0, 0, 3, 0, 0, 0, 3, 4, 0,
    0xC2, // run of 3
    0x79, // small difference
    0xB4, 0x88, // difference based on green
    0xFE, 200, 100, 50, // RGB
    0xFF, 200, 100, 50, 128, // RGBA
    0x31, // index
    0xC0, // run of 1
    0, 0, 0, 0, 0, 0, 0, 1,
];

#[test]
fn every_chunk() {
    let mut out = [0; 64];
    let len = Qoi::encode_rgba8(PIXELS.as_flattened(), 3, 3, &mut out).unwrap();
    assert_eq![out[..len], IMAGE];
    let mut pixels = [0; 36];
    let (extent, channels) = Qoi::decode_u8(&IMAGE, &mut pixels).unwrap();
    assert_eq![(extent.dim, channels), ([3, 3], 4)];
    assert_eq![pixels, PIXELS.as_flattened()];
}

#[test]
fn long_runs() {
    let pixels = [0; 200 * 3];
    let mut out = [0; 64];
    let len = Qoi::encode_rgb8(&pixels, 200, 1, &mut out).unwrap();
    // runs of at most 62 pixels
    assert_eq![out[14..len - 8], [0xFD, 0xFD, 0xFD, 0xCD]];
    let mut decoded = [1; 200 * 3];
    Qoi::decode_u8(&out[..len], &mut decoded).map(|_| ()).unwrap();
    assert_eq![decoded, pixels];
}

#[test]
fn formats() {
    use RasterFormat as F;
    let pixels: [u8; 4 * 5 * 4] = core::array::from_fn(|i| (i * i / 3) as u8);
    for (format, channels) in [(F::RGB8, 3), (F::RGBA8, 4), (F::RGB_LIN8, 3), (F::RGBA_LIN8, 4)] {
        let pixels = &pixels[..4 * 5 * channels];
        let (mut out, mut decoded) = ([0; 128], [0; 80]);
        let len = Qoi::encode(pixels, 4, 5, format, &mut out).unwrap();
        assert![len <= Qoi::max_encoded_len(4, 5, format).unwrap()];
        assert_eq![Qoi::info(&out[..len]).unwrap().format, format];
        assert_eq![Qoi::decoded_len_u8(&out[..len]), Ok(pixels.len())];
        Qoi::decode_u8(&out[..len], &mut decoded).map(|_| ()).unwrap();
        assert_eq![&decoded[..pixels.len()], pixels];
    }
}

#[test]
fn decode_errors() {
    let mut pixels = [0; 36];
    let mut decode = |image: &[u8]| Qoi::decode_u8(image, &mut pixels).map(|_| ());
    let qoi = |error| Err(ImageError::Qoi(error));
    for short in 0..IMAGE.len() {
        assert_eq![decode(&IMAGE[..short]), qoi(QoiError::UnexpectedEnd)];
    }
    let mut changed = |at: usize, byte| {
        let mut image = IMAGE;
        image[at] = byte;
        decode(&image)
    };
    assert_eq![changed(0, b'x'), Err(ImageError::InvalidMagicNumber)];
    assert_eq![changed(7, 0), qoi(QoiError::InvalidHeader)]; // width
    assert_eq![changed(12, 5), qoi(QoiError::InvalidHeader)]; // channels
    assert_eq![changed(13, 2), qoi(QoiError::InvalidHeader)]; // color space
    assert_eq![changed(28, 0xC1), qoi(QoiError::InvalidDataLength)];
    assert_eq![changed(36, 2), qoi(QoiError::InvalidEndMarker)];
    assert_eq![Qoi::info(b"qo"), Err(ImageError::Qoi(QoiError::UnexpectedEnd))];
    assert_eq![Qoi::info(b"PNG"), Err(ImageError::InvalidMagicNumber)];
    assert_eq![
        Qoi::decode_u8(&IMAGE, &mut pixels[..35]),
        Err(ImageError::InsufficientBuffer { needed: 36, available: 35 })
    ];
}

#[test]
fn encode_errors() {
    let mut out = [0; 64];
    let pixels = PIXELS.as_flattened();
    assert![Qoi::encode_rgba8(&[], 0, 3, &mut out).is_err()];
    assert![Qoi::encode_rgba8(pixels, 3, 2, &mut out).is_err()];
    assert![Qoi::encode(pixels, 3, 3, RasterFormat::BGRA8, &mut out).is_err()];
    for short in 0..IMAGE.len() {
        assert_eq![
            Qoi::encode_rgba8(pixels, 3, 3, &mut out[..short]),
            Err(ImageError::InsufficientBuffer { needed: 67, available: short })
        ];
    }
    assert_eq![Qoi::encode_rgba8(pixels, 3, 3, &mut out[..37]), Ok(37)];
}

#[test]
fn at_compile_time() {
    const ENCODED: ([u8; 37], usize) = {
        let mut out = [0; 37];
        let len = match Qoi::encode_rgba8(PIXELS.as_flattened(), 3, 3, &mut out) {
            Ok(len) => len,
            Err(_) => 0,
        };
        (out, len)
    };
    const DECODED: [u8; 36] = {
        let mut pixels = [0; 36];
        assert![Qoi::decode_u8(&ENCODED.0, &mut pixels).is_ok()];
        pixels
    };
    assert_eq![ENCODED, (IMAGE, 37)];
    assert_eq![DECODED, PIXELS.as_flattened()];
}

#[test]
fn decode_to_rgba8() {
    let (mut image, mut out) = ([0; 64], [0; 8]);
    let len = Qoi::encode_rgb8(&[1, 2, 3, 4, 5, 6], 2, 1, &mut image).unwrap();
    assert_eq![Qoi::decode_rgba8_buffer_len(&image[..len]), Ok(8)];
    let _ = Qoi::decode_rgba8(&image[..len], &mut out).unwrap();
    assert_eq![out, [1, 2, 3, 255, 4, 5, 6, 255]];
}
