use super::{ImageCodecError::*, ImageJpeg};
use devela::{RasterByteSlice, RasterFormat as F, ext};

#[test]
fn jpeg_round_trip() {
    for (format, pixel) in [(F::GRAY8, &[87u8][..]), (F::RGB8, &[180, 90, 30][..])] {
        let input = pixel.repeat(13 * 9);
        let raster = RasterByteSlice::dense(format, ext![13, 9], &input).unwrap();
        let mut bytes = Vec::new();
        ImageJpeg::encode_with_quality(raster, 95, &mut bytes).unwrap();
        assert!(bytes.starts_with(&[0xff, 0xd8]));
        assert_eq!(ImageJpeg::decoded_info_u8(&bytes).unwrap().format, format);
        assert_eq!(ImageJpeg::decoded_len_u8(&bytes).unwrap(), input.len());
        let mut out = vec![42; input.len() + 1];
        let view = ImageJpeg::decode_into(&bytes, &mut out).unwrap();
        assert_eq!(view.extent(), raster.extent());
        assert_eq!(view.bytes().len(), input.len());
        assert!(view.bytes().iter().zip(&input).all(|(a, b)| a.abs_diff(*b) <= 3));
        assert_eq!(out[input.len()], 42);
    }
}

#[test]
fn jpeg_rejects_alpha_and_short_buffers() {
    let rgba = RasterByteSlice::dense(F::RGBA8, ext![1, 1], &[0; 4]).unwrap();
    let mut bytes = Vec::new();
    assert!(matches!(ImageJpeg::encode(rgba, &mut bytes), Err(UnsupportedFormat)));
    assert!(bytes.is_empty());
    let rgb = RasterByteSlice::dense(F::RGB8, ext![1, 1], &[0; 3]).unwrap();
    ImageJpeg::encode(rgb, &mut bytes).unwrap();
    let mut short = [42; 2];
    assert!(matches!(
        ImageJpeg::decode_into(&bytes, &mut short),
        Err(InsufficientBuffer { needed: 3, available: 2 })
    ));
    assert_eq!(short, [42; 2]);
    assert!(ImageJpeg::decoded_info_u8(b"bad").is_err());
}
