use crate::{NotEnoughSpace, Zlib};

#[test]
fn empty() {
    let mut out = [0; Zlib::max_encoded_len(0)];
    assert_eq![Zlib::STORED.encode_to_slice(b"", &mut out), Ok(11)];
    assert_eq![out, [0x78, 0x01, 1, 0, 0, 0xFF, 0xFF, 0, 0, 0, 1]];
    assert_eq![Zlib::RUNS.encode_to_slice(b"", &mut out), Ok(8)];
    assert_eq![out[..8], [0x78, 0x01, 0x03, 0x00, 0, 0, 0, 1]];
}

#[test]
fn short_buffers() {
    let mut out = [0; 32];
    for short in 0..14 {
        assert_eq![
            Zlib::STORED.encode_to_slice(b"abc", &mut out[..short]),
            Err(NotEnoughSpace(Some(14)))
        ];
    }
    assert_eq![Zlib::STORED.encode_to_slice(b"abc", &mut out[..14]), Ok(14)];
    for short in 0..8 {
        assert![Zlib::RUNS.encode_to_slice(b"", &mut out[..short]).is_err()];
    }
}
