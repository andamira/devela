use super::{ImageCodecError::*, ImagePng};
use devela::{Boundary1d, RasterByteSlice, RasterFormat as F, RasterLayout, ext};

#[test]
fn round_trip_keeps_only_the_pixel_prefix() {
    for (format, channels) in [(F::GRAY8, 1), (F::GRAYA8, 2), (F::RGB8, 3), (F::RGBA8, 4)] {
        let input = [0, 1, 128, 255, 7, 9, 160, 0, 42];
        let raster = RasterByteSlice::dense(format, ext![1, 2], &input).unwrap();
        let mut png = Vec::new();
        ImagePng::encode(raster, &mut png).unwrap();
        let len = 2 * channels;
        assert_eq!(ImagePng::decoded_len_u8(&png).unwrap(), len);
        let mut out = [66; 9];
        let view = ImagePng::decode_into(&png, &mut out).unwrap();
        assert_eq!(view.extent(), ext![1, 2]);
        assert_eq!(view.format(), format);
        assert_eq!(view.bytes(), &input[..len]);
        assert_eq!(&out[len..], &[66; 9][len..]);
    }
}

#[test]
fn short_buffer_reports_required_size_before_writing() {
    let raster = RasterByteSlice::dense(F::RGB8, ext![1, 1], &[0; 3]).unwrap();
    let mut png = Vec::new();
    ImagePng::encode(raster, &mut png).unwrap();
    let mut out = [42; 2];
    assert!(matches!(
        ImagePng::decode_into(&png, &mut out),
        Err(InsufficientBuffer { needed: 3, available: 2 })
    ));
    assert_eq!(out, [42; 2]);
    assert!(ImagePng::decode_into(&png[..8], &mut out).is_err());
    assert!(ImagePng::encode(raster, &mut [0u8; 3][..]).is_err());
}

#[test]
fn incompatible_storage_is_rejected() {
    let mut out = Vec::new();
    let rgba = RasterByteSlice::dense(F::RGBA_PRE8, ext![1, 1], &[0; 4]).unwrap();
    assert!(matches!(ImagePng::encode(rgba, &mut out), Err(UnsupportedFormat)));
    for (stride, start) in [(4, Boundary1d::Upper), (3, Boundary1d::Lower)] {
        let layout = RasterLayout::interleaved(ext![1, 2], 3, stride, start);
        let raster = RasterByteSlice::new(F::RGB8, layout, &[0; 8]).unwrap();
        assert!(matches!(ImagePng::encode(raster, &mut out), Err(InvalidLayout)));
    }
    assert!(out.is_empty());
}
