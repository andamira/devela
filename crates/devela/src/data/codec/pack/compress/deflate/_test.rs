use crate::{Deflate, NotEnoughSpace};

#[test]
fn stored_blocks() {
    let mut out = [0; 8];
    assert_eq![Deflate::STORED.encode_to_slice(b"", &mut out), Ok(5)];
    assert_eq![out[..5], [1, 0, 0, 0xFF, 0xFF]];
    assert_eq![Deflate::STORED.encode_to_slice(b"abc", &mut out), Ok(8)];
    assert_eq![out, *b"\x01\x03\x00\xFC\xFFabc"];
    assert_eq![
        Deflate::STORED.encode_to_slice(b"abc", &mut out[..7]),
        Err(NotEnoughSpace(Some(8)))
    ];
}

#[test]
fn max_len() {
    assert_eq![Deflate::max_encoded_len(0), 5];
    assert_eq![Deflate::max_encoded_len(1), 6];
    #[cfg(not(target_pointer_width = "16"))]
    {
        assert_eq![Deflate::max_encoded_len(65_535), 65_540];
        assert_eq![Deflate::max_encoded_len(65_536), 65_546];
    }
}

#[test]
fn fixed_codes() {
    let mut out = [0; 16];
    assert_eq![Deflate::RUNS.encode_to_slice(b"", &mut out), Ok(2)];
    assert_eq![out[..2], [0x03, 0x00]];
    // a literal, then a repetition of 9 bytes at distance 1
    assert_eq![Deflate::RUNS.encode_to_slice(b"aaaaaaaaaa", &mut out), Ok(4)];
    assert_eq![out[..4], [0x4B, 0x84, 0x03, 0x00]];
}

#[test]
fn ignores_useless_distances() {
    let (mut a, mut b) = ([0; 16], [0; 16]);
    let n = Deflate::new(&[0, 40_000, 9_000, 1]).encode_to_slice(b"aaaaaaaaaa", &mut a);
    assert_eq![n, Deflate::RUNS.encode_to_slice(b"aaaaaaaaaa", &mut b)];
    assert_eq![a, b];
}

#[test]
fn falls_back_to_stored() {
    // bytes from 144 take 9 bits each with the fixed codes
    let data: [u8; 40] = core::array::from_fn(|i| 200 + i as u8);
    let mut out = [0; 45];
    assert_eq![Deflate::RUNS.encode_to_slice(&data, &mut out), Ok(45)];
    assert_eq![out[..5], [1, 40, 0, !40, 0xFF]];
    assert_eq![out[5..], data];
    assert_eq![Deflate::RUNS.encode_to_slice(&data, &mut out[..44]), Err(NotEnoughSpace(None))];
}

#[test]
fn every_short_buffer_fails() {
    let data = b"abcabcabcabcabcabc";
    let mut out = [0; 32];
    let len = Deflate::new(&[3]).encode_to_slice(data, &mut out).unwrap();
    assert![len < data.len()];
    for short in 0..len {
        assert![Deflate::new(&[3]).encode_to_slice(data, &mut out[..short]).is_err()];
    }
    assert_eq![Deflate::new(&[3]).encode_to_slice(data, &mut out[..len]), Ok(len)];
}

#[test]
fn encode_at_compile_time() {
    const OUT: ([u8; 8], usize) = {
        let mut out = [0; 8];
        let Ok(len) = Deflate::RUNS.encode_to_slice(b"aaaaaaaaaa", &mut out) else {
            panic!()
        };
        (out, len)
    };
    assert_eq![OUT.0[..OUT.1], [0x4B, 0x84, 0x03, 0x00]];
}
