use crate::{Gif, GifDisposal, GifError, GifFrame, GifWriter, ImageError};

/// Returns indices that make long strings, repeated and random-like.
fn indices<const N: usize>() -> [u8; N] {
    let noise =
        |i: usize| (((i as u32).wrapping_mul(0x9E37_79B1) ^ 0x5851).wrapping_pow(3) >> 24) as u8;
    core::array::from_fn(|i| if i % 1_000 < 200 { (i / 90) as u8 } else { noise(i) })
}
const PALETTE: [[u8; 3]; 256] = {
    let mut palette = [[0; 3]; 256];
    crate::whilst! { i in 0..256; { palette[i] = [i as u8, 255 - i as u8, 7]; }}
    palette
};

#[test]
fn round_trip_with_a_full_table() {
    // enough different strings to clear the table twice
    const N: usize = 100 * 100;
    let pixels = indices::<N>();
    let mut image = [0; 18_000];
    assert![image.len() >= Gif::max_encoded_len(100, 100, 1).unwrap()];
    let len = Gif::encode_indexed8(&pixels, 100, 100, &PALETTE, None, &mut image).unwrap();
    let mut out = [0; N * 4];
    let _ = Gif::decode_rgba8(&image[..len], &mut out).unwrap();
    for (rgba, &index) in out.chunks(4).zip(&pixels) {
        let [r, g, b] = PALETTE[index as usize];
        assert_eq![rgba, [r, g, b, 255]];
    }
}

#[test]
fn disposal_and_transparency() {
    let palette = [[1, 1, 1], [2, 2, 2], [3, 3, 3]];
    let mut image = [0; 200];
    let mut writer = GifWriter::new(&mut image, 2, 1, &palette, None).unwrap();
    let dot = GifFrame::new(1, 1);
    writer.write_frame(GifFrame::new(2, 1), &[0, 0]).unwrap();
    writer.write_frame(GifFrame { disposal: GifDisposal::Previous, ..dot }, &[1]).unwrap();
    let cleared = GifFrame { left: 1, disposal: GifDisposal::Background, ..dot };
    writer.write_frame(cleared, &[2]).unwrap();
    writer.write_frame(GifFrame { transparent: Some(1), ..dot }, &[1]).unwrap();
    let len = writer.finish().unwrap();

    let mut frames = Gif::frames(&image[..len]).unwrap();
    assert_eq![(frames.len(), frames.loop_count(), frames.buffer_len()), (4, None, 16)];
    let mut canvas = [9; 16];
    let shown: [[u8; 8]; 4] = [
        [1, 1, 1, 255, 1, 1, 1, 255],
        [2, 2, 2, 255, 1, 1, 1, 255],
        [1, 1, 1, 255, 3, 3, 3, 255],
        [1, 1, 1, 255, 0, 0, 0, 0],
    ];
    for _ in 0..2 {
        for expected in shown {
            assert![frames.decode_next(&mut canvas).unwrap().is_some()];
            assert_eq![canvas[..8], expected];
        }
        assert_eq![frames.decode_next(&mut canvas), Ok(None)];
        frames.rewind();
    }
}

#[test]
fn errors() {
    let mut image = [0; 100];
    let len = Gif::encode_indexed8(&[0, 1, 1, 0], 2, 2, &PALETTE[..2], None, &mut image).unwrap();
    let mut out = [0; 16];
    for short in 0..len {
        assert![Gif::frames(&image[..short]).is_err()];
    }
    for short in 0..len {
        assert![
            Gif::encode_indexed8(&[0, 1, 1, 0], 2, 2, &PALETTE[..2], None, &mut [0; 100][..short])
                .is_err()
        ];
    }
    assert![Gif::decode_rgba8(&image[..len], &mut out[..15]).is_err()];
    assert_eq![
        Gif::encode_indexed8(&[2], 1, 1, &PALETTE[..2], None, &mut image),
        Err(ImageError::InvalidPixel)
    ];
    let empty = *b"GIF89a\x01\0\x01\0\0\0\0;";
    assert_eq![Gif::frames(&empty).err(), Some(ImageError::Gif(GifError::MissingImage))];
}

#[test]
fn at_compile_time() {
    const OUT: [u8; 8] = {
        let mut image = [0; 64];
        let palette = [[5, 6, 7], [8, 9, 10]];
        let Ok(len) = Gif::encode_indexed8(&[1, 0], 2, 1, &palette, None, &mut image) else {
            panic!()
        };
        let mut out = [0; 8];
        assert!(Gif::decode_rgba8(image.split_at(len).0, &mut out).is_ok());
        out
    };
    assert_eq![OUT, [8, 9, 10, 255, 5, 6, 7, 255]];
}
