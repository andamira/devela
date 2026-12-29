use crate::{Crc, DeflateError, Gzip, GzipError, NotEnoughSpace};

/// The member for `aaaaaaaaaa`, as written by [`Gzip::RUNS`].
const TEN_A: [u8; 22] = [
    0x1F, 0x8B, 8, 0, 0, 0, 0, 0, 0, 255, // header
    0x4B, 0x84, 0x03, 0x00, // deflate
    0xF0, 0xCD, 0x11, 0x4C, 10, 0, 0, 0, // checksum and length
];

#[test]
fn encode() {
    let mut out = [0; Gzip::max_encoded_len(10)];
    assert_eq![Gzip::RUNS.encode_to_slice(b"aaaaaaaaaa", &mut out), Ok(22)];
    assert_eq![out[..22], TEN_A];
}

#[test]
fn short_buffers() {
    let data = b"abcdefgh";
    let mut out = [0; Gzip::max_encoded_len(8)];
    let len = Gzip::STORED.encode_to_slice(data, &mut out).unwrap();
    assert_eq![len, Gzip::max_encoded_len(8)];
    for short in 0..len {
        assert_eq![
            Gzip::STORED.encode_to_slice(data, &mut out[..short]),
            Err(NotEnoughSpace(Some(len)))
        ];
    }
    // eight literals in a fixed block take ten bytes
    for short in 0..28 {
        assert![Gzip::RUNS.encode_to_slice(data, &mut out[..short]).is_err()];
    }
    assert_eq![Gzip::RUNS.encode_to_slice(data, &mut out[..28]), Ok(28)];
}

#[test]
fn optional_header_fields() {
    // FEXTRA, FNAME, FCOMMENT and FHCRC, followed by an empty fixed block
    let mut packed = [0; 40];
    let head = b"\x1F\x8B\x08\x1E\0\0\0\0\0\x03\x02\0xya.txt\0hi\0";
    let n = head.len();
    packed[..n].copy_from_slice(head);
    let crc = Crc::<u32>::checksum_bytes(head).to_le_bytes();
    packed[n..n + 2].copy_from_slice(&crc[..2]);
    packed[n + 2] = 0x03;
    let len = n + 2 + 2 + 8;

    let mut out = [0; 1];
    assert_eq![Gzip::decode_from_slice(&packed[..len], &mut out), Ok(0)];
    for short in 0..len {
        assert_eq![
            Gzip::decode_from_slice(&packed[..short], &mut out),
            Err(GzipError::Deflate(DeflateError::UnexpectedEnd))
        ];
    }
    packed[n] ^= 1;
    assert_eq![
        Gzip::decode_from_slice(&packed[..len], &mut out),
        Err(GzipError::HeaderChecksumMismatch)
    ];
}

#[test]
fn decode_errors() {
    let mut out = [0; 10];
    let mut decode = |at: usize, value: u8| {
        let mut packed = TEN_A;
        packed[at] = value;
        Gzip::decode_from_slice(&packed, &mut out)
    };
    assert_eq![decode(0, 0), Err(GzipError::InvalidHeader)];
    assert_eq![decode(1, 0), Err(GzipError::InvalidHeader)];
    assert_eq![decode(2, 7), Err(GzipError::InvalidHeader)];
    assert_eq![decode(3, 0x20), Err(GzipError::InvalidHeader)];
    assert_eq![decode(14, 0), Err(GzipError::ChecksumMismatch)];
    assert_eq![decode(18, 9), Err(GzipError::LengthMismatch)];
    assert_eq![
        Gzip::decode_from_slice(&TEN_A, &mut out[..9]),
        Err(GzipError::Deflate(DeflateError::NotEnoughSpace))
    ];
}

#[test]
fn several_members() {
    let mut packed = [0; 45];
    packed[..22].copy_from_slice(&TEN_A);
    packed[22..44].copy_from_slice(&TEN_A);
    let mut out = [0; 20];
    assert_eq![Gzip::decode_from_slice(&packed[..44], &mut out), Ok(20)];
    assert_eq![out, [b'a'; 20]];
    assert_eq![Gzip::decode_prefix(&packed, &mut out), Ok((22, 10))];
    // the byte after the last member doesn't start another one
    assert_eq![
        Gzip::decode_from_slice(&packed, &mut out),
        Err(GzipError::Deflate(DeflateError::TrailingData))
    ];
}

#[test]
fn at_compile_time() {
    const OUT: [u8; 10] = {
        let mut out = [0; 10];
        let Ok(10) = Gzip::decode_from_slice(&TEN_A, &mut out) else { panic!() };
        out
    };
    assert_eq![&OUT, b"aaaaaaaaaa"];
}

#[test]
fn accel() {
    let data: [u8; 1000] = core::array::from_fn(|i| (i / 7) as u8);
    let (mut plain, mut accel) = ([0; 2400], [0; 2400]);
    let len = Gzip::RUNS.encode_to_slice(&data, &mut plain).unwrap();
    assert_eq![Gzip::RUNS.encode_to_slice_accel(&data, &mut accel), Ok(len)];
    assert_eq![accel, plain];
    let mut out = [0; 2000];
    assert_eq![Gzip::decode_from_slice_accel(&accel[..len], &mut out), Ok(1000)];
    assert_eq![out[..1000], data];
    // two members, and then something else
    accel.copy_within(..len, len);
    assert_eq![Gzip::decode_from_slice_accel(&accel[..2 * len], &mut out), Ok(2000)];
    assert_eq![out[1000..], data];
    assert_eq![Gzip::decode_prefix_accel(&accel, &mut out), Ok((len, 1000))];
    assert_eq![
        Gzip::decode_from_slice_accel(&accel[..2 * len + 1], &mut out),
        Err(GzipError::Deflate(DeflateError::TrailingData))
    ];
    accel[len - 8] ^= 1;
    assert_eq![
        Gzip::decode_from_slice_accel(&accel[..len], &mut out),
        Err(GzipError::ChecksumMismatch)
    ];
}
