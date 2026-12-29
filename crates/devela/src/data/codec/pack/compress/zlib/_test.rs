use crate::{DeflateError, NotEnoughSpace, Zlib, ZlibError};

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

#[test]
fn decode_checks() {
    let mut out = [0; 8];
    let mut decode = |input: &[u8]| Zlib::decode_from_slice(input, &mut out);
    let good = [0x78, 0x01, 0x03, 0x00, 0, 0, 0, 1];
    assert_eq![decode(&good), Ok(0)];
    assert_eq![decode(&[0x78, 0x02, 0x03, 0x00, 0, 0, 0, 1]), Err(ZlibError::InvalidHeader)];
    assert_eq![decode(&[0x79, 0x18]), Err(ZlibError::InvalidHeader)];
    assert_eq![decode(&[0x88, 0x1C]), Err(ZlibError::InvalidHeader)];
    assert_eq![decode(&[0x78, 0x20]), Err(ZlibError::PresetDictionary)];
    assert_eq![decode(&[0x78, 0x01, 0x03, 0x00, 0, 0, 0, 2]), Err(ZlibError::ChecksumMismatch)];
    for short in 0..good.len() {
        assert_eq![decode(&good[..short]), Err(ZlibError::Deflate(DeflateError::UnexpectedEnd))];
    }
    let mut long = [0; 9];
    long[..8].copy_from_slice(&good);
    assert_eq![decode(&long), Err(ZlibError::Deflate(DeflateError::TrailingData))];
    assert_eq![Zlib::decode_prefix(&long, &mut out), Ok((8, 0))];
}

#[test]
fn accel() {
    let data: [u8; 1000] = core::array::from_fn(|i| (i / 7) as u8);
    let (mut plain, mut accel) = ([0; 1200], [0; 1200]);
    let len = Zlib::RUNS.encode_to_slice(&data, &mut plain).unwrap();
    assert_eq![Zlib::RUNS.encode_to_slice_accel(&data, &mut accel), Ok(len)];
    assert_eq![accel, plain];
    let mut out = [0; 1000];
    assert_eq![Zlib::decode_from_slice_accel(&accel[..len], &mut out), Ok(1000)];
    assert_eq![out, data];
    assert_eq![Zlib::decode_prefix_accel(&accel, &mut out), Ok((len, 1000))];
    assert_eq![
        Zlib::decode_from_slice_accel(&accel[..len + 1], &mut out),
        Err(ZlibError::Deflate(DeflateError::TrailingData))
    ];
    accel[len - 1] ^= 1;
    assert_eq![
        Zlib::decode_from_slice_accel(&accel[..len], &mut out),
        Err(ZlibError::ChecksumMismatch)
    ];
}

/// A stream split in chunks of every small size, with empty ones in between.
#[test]
#[cfg(feature = "png")]
fn chunked_streams() {
    let data: [u8; 300] = core::array::from_fn(|i| b"abracadabra, a cadabra! "[i * i % 23]);
    let mut stream = [0; 400];
    let n = Zlib::RUNS.encode_to_slice(&data, &mut stream).unwrap();
    for size in 1..9 {
        // after the first one, each chunk is its length, tag, data and checksum
        let (first, others) = stream[..n].split_at(size);
        let mut rest = [0; 400 * 25];
        let mut at = 0;
        for part in others.chunks(size).flat_map(|part| [&[][..], part]) {
            rest[at..at + 4].copy_from_slice(&(part.len() as u32).to_be_bytes());
            rest[at + 4..at + 8].copy_from_slice(b"IDAT");
            rest[at + 8..at + 8 + part.len()].copy_from_slice(part);
            at += 12 + part.len();
        }
        let mut out = [0; 300];
        assert_eq![Zlib::decode_chunks(first, &rest[..at], *b"IDAT", &mut out), Ok(300)];
        assert_eq![out, data];
    }
}
