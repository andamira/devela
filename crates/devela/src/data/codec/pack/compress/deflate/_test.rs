use crate::{Deflate, DeflateError, NotEnoughSpace};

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

#[test]
fn round_trip() {
    let data = b"abcabcabcabcabcabc";
    for codec in [Deflate::STORED, Deflate::RUNS, Deflate::new(&[3])] {
        let (mut packed, mut out) = ([0; 32], [0; 18]);
        let n = codec.encode_to_slice(data, &mut packed).unwrap();
        assert_eq![Deflate::decode_from_slice(&packed[..n], &mut out), Ok(18)];
        assert_eq![&out, data];
        // the stream followed by other bytes
        assert_eq![Deflate::decode_prefix(&packed, &mut out), Ok((n, 18))];
        assert_eq![
            Deflate::decode_from_slice(&packed[..n + 1], &mut out),
            Err(DeflateError::TrailingData)
        ];
        for short in 0..n {
            assert_eq![
                Deflate::decode_from_slice(&packed[..short], &mut out),
                Err(DeflateError::UnexpectedEnd)
            ];
        }
        assert_eq![
            Deflate::decode_from_slice(&packed[..n], &mut out[..17]),
            Err(DeflateError::NotEnoughSpace)
        ];
    }
}

#[test]
fn decode_dynamic_block() {
    // made with zlib, level 9, from the data below
    let packed: &[u8] = &[
        0x35, 0x8A, 0x81, 0x0D, 0x00, 0x30, 0x08, 0x83, 0x6E, 0x85, 0xFE, 0xFF, 0xC3, 0x9C, 0xEB,
        0x4C, 0x6A, 0x09, 0x0A, 0x18, 0x12, 0x19, 0x70, 0xF0, 0x4E, 0x1A, 0xA9, 0x19, 0x58, 0xA5,
        0xBB, 0xFC, 0xF7, 0xF7, 0xDE, 0x3A,
    ];
    let data = b"aaabcaccbaaabbbcaaaaacaaacaaababbcaaaababaaacabbacabbbaaacaaabcaaaaabcaaaaa";
    let mut out = [0; 75];
    assert_eq![packed[0] >> 1 & 3, 2];
    assert_eq![Deflate::decode_from_slice(packed, &mut out), Ok(75)];
    assert_eq![&out, data];
}

#[test]
fn decode_errors() {
    let mut out = [0; 16];
    let mut decode = |input: &[u8]| Deflate::decode_from_slice(input, &mut out);
    assert_eq![decode(&[0x07]), Err(DeflateError::InvalidBlockType)];
    assert_eq![decode(&[0x01, 1, 0, 1, 0]), Err(DeflateError::InvalidStoredLength)];
    // a fixed block starting with a repetition of 3 bytes at distance 1
    assert_eq![decode(&[0x03, 0x02, 0x00]), Err(DeflateError::InvalidDistance)];
    // a fixed block with the reserved symbol 286
    assert_eq![decode(&[0x1B, 0x03]), Err(DeflateError::InvalidSymbol)];
    // a dynamic block with 288 literal codes
    assert_eq![decode(&[0xFD, 0x00, 0x00]), Err(DeflateError::InvalidCodeLengths)];
}

#[test]
fn decode_at_compile_time() {
    const OUT: [u8; 10] = {
        let mut out = [0; 10];
        let Ok(10) = Deflate::decode_from_slice(&[0x4B, 0x84, 0x03, 0x00], &mut out) else {
            panic!()
        };
        out
    };
    assert_eq![&OUT, b"aaaaaaaaaa"];
}

#[test]
fn every_period_and_length() {
    // repetitions that overlap or not, ending at every position within a word
    // (under miri, the ones around the sizes of a word and of its multiples)
    for distance in (1..=20).filter(|n| !cfg!(miri) || matches!(n, 1..=3 | 7..=9 | 16 | 20)) {
        for len in (0..80).filter(|n| !cfg!(miri) || matches!(n, 0..=17 | 31..=33 | 79)) {
            let mut data = [0; 100];
            let data = &mut data[..distance + len + 1];
            for (i, byte) in data.iter_mut().enumerate() {
                *byte = (i % distance) as u8;
            }
            data[distance + len] = 0xAA;
            let (mut packed, mut out) = ([0; 128], [0; 100]);
            let distances = [distance as u16];
            let n = Deflate::new(&distances).encode_to_slice(data, &mut packed).unwrap();
            let m = Deflate::decode_from_slice(&packed[..n], &mut out).unwrap();
            assert_eq![&out[..m], data];
            // a literal per byte of the period, one repetition, and the last literal
            if len >= 3 {
                assert![n <= distance + 6, "{distance} {len} {n}"];
            }
        }
    }
}

/// Bytes with skewed frequencies, and their dynamic block made by zlib.
const DYNAMIC: [u8; 44] = [
    0x05, 0xC1, 0x01, 0x01, 0x00, 0x30, 0x0C, 0xC3, 0x20, 0xAD, 0xA4, 0xBB, 0x7F, 0x0B, 0x07, 0x00,
    0x80, 0xAA, 0xAA, 0x6D, 0xBB, 0x7B, 0x00, 0x00, 0x55, 0x55, 0xDB, 0x76, 0xF7, 0x00, 0x00, 0xAA,
    0xAA, 0xB6, 0xED, 0xEE, 0x01, 0x00, 0x54, 0x55, 0x6D, 0xDB, 0xDD, 0xFB,
];

/// The input is loaded ahead, and what isn't used must be given back.
#[test]
fn reads_up_to_the_end_of_the_stream() {
    // "a" with fixed codes, and then "bcd" stored
    let mixed = [0x4A, 0x04, 0x04, 3, 0, 0xFC, 0xFF, b'b', b'c', b'd'];
    let dynamic: [u8; 124] = core::array::from_fn(|i| b"aaaaaaaaaaaaaaaabbbbbbbbccccdde"[i % 31]);
    let cases: [(&[u8], &[u8]); 3] =
        [(&mixed, b"abcd"), (&DYNAMIC, &dynamic), (&[0x03, 0x00], b"")];
    for (stream, data) in cases {
        let mut longer = [0xA5; 52];
        let mut out = [0; 124];
        for extra in 0..8 {
            longer[..stream.len()].copy_from_slice(stream);
            let input = &longer[..stream.len() + extra];
            assert_eq![Deflate::decode_prefix(input, &mut out), Ok((stream.len(), data.len()))];
            assert_eq![&out[..data.len()], data];
        }
        for len in 0..stream.len() {
            assert_eq![
                Deflate::decode_from_slice(&stream[..len], &mut out),
                Err(DeflateError::UnexpectedEnd)
            ];
        }
    }
}
