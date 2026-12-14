use super::FontCosmic;
use devela::{Boundary1d, RasterByteSlice, RasterFormat, RasterLayout, ext};

#[test]
fn rejects_invalid_font() {
    assert!(FontCosmic::from_bytes(vec![0; 32]).is_none());
}

#[test]
fn clipped_text_respects_opacity_and_padding() {
    let mut fonts = FontCosmic::system();
    assert!(fonts.layout(0., 20.).is_none());
    if fonts.fonts.db().faces().next().is_none() {
        return;
    }
    let mut text = fonts.layout(18., 24.).unwrap();
    text.set_text("office", None, None);
    let mut bytes = [0; 100 * 32];
    let layout = RasterLayout::interleaved(ext![32, 32], 3, 100, Boundary1d::Lower);
    let mut dst = RasterByteSlice::new_mut(RasterFormat::RGB8, layout, &mut bytes).unwrap();
    text.draw_rgb8(&mut dst, [-2, 0], [255, 0, 0, 0]).unwrap();
    assert!(dst.bytes().iter().all(|&b| b == 0));
    text.draw_rgb8(&mut dst, [-2, 0], [255, 0, 0, 128]).unwrap();
    for row in bytes.chunks_exact(100) {
        assert_eq!(&row[96..], &[0; 4]);
        assert!(row[..96].chunks_exact(3).all(|p| p[1..] == [0, 0]));
    }
}

#[test]
fn glyph_coverage_scales_opacity() {
    let mut pixel = [0, 0, 255];
    super::TextCosmic::blend(&mut pixel, [255, 0, 0, 128], 128);
    assert_eq!(pixel, [64, 0, 191]);
}
