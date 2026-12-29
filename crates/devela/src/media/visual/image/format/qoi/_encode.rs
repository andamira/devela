//
//! Writing of the header and of the chunks.
//

use super::_decode::{END, HEADER_LEN, Header, MAX_RUN, SIGNATURE, START, hash};
use super::_decode::{OP_DIFF, OP_INDEX, OP_LUMA, OP_RGB, OP_RGBA, OP_RUN};
use crate::ImageError::{InsufficientBuffer, InvalidImageSize};
use crate::{ImageResult, is, unwrap};

/// Returns the header of an image to encode.
pub(super) const fn new_header(
    width: usize,
    height: usize,
    channels: u8,
    linear: bool,
) -> ImageResult<Header> {
    let max = u32::MAX as u64;
    if width == 0 || height == 0 || width as u64 > max || height as u64 > max {
        return Err(InvalidImageSize(Some((width, height))));
    }
    Ok(Header {
        width: width as u32,
        height: height as u32,
        channels,
        linear,
    })
}

/// Returns the longest possible image: every pixel with its tag and all its samples.
pub(super) const fn max_len(header: Header) -> ImageResult<usize> {
    let pixels = header.width as u64 * header.height as u64;
    let data = pixels.checked_mul(header.channels as u64 + 1);
    let fixed = (HEADER_LEN + END.len()) as u64;
    match data {
        Some(data) if data <= isize::MAX as u64 - fixed => Ok((data + fixed) as usize),
        _ => Err(InvalidImageSize(None)),
    }
}

/// Encodes interleaved `pixels` with the channels of the header.
pub(super) const fn encode(header: Header, pixels: &[u8], out: &mut [u8]) -> ImageResult<usize> {
    // compiled apart for each number of channels, which is faster
    match header.channels {
        3 => encode_chunks::<3>(header, pixels, out),
        _ => encode_chunks::<4>(header, pixels, out),
    }
}

/// Encodes pixels of `N` channels.
const fn encode_chunks<const N: usize>(
    header: Header,
    pixels: &[u8],
    out: &mut [u8],
) -> ImageResult<usize> {
    let (width, height) = (header.width as usize, header.height as usize);
    let len = unwrap![ok? header.decoded_len()];
    is! { pixels.len() != len, return Err(InvalidImageSize(Some((width, height)))) }
    let too_short = InsufficientBuffer {
        needed: unwrap![ok? max_len(header)],
        available: out.len(),
    };
    let mut at = 0;
    /// Appends an array of bytes.
    macro_rules! push {
        ($bytes:expr) => {{
            let bytes = $bytes;
            let Some(slot) = out.split_at_mut(at).1.first_chunk_mut() else {
                return Err(too_short);
            };
            *slot = bytes;
            at += bytes.len();
        }};
    }
    push!(SIGNATURE);
    push!(header.width.to_be_bytes());
    push!(header.height.to_be_bytes());
    push!([header.channels, header.linear as u8]);

    let mut seen = [[0; 4]; 64];
    let mut previous = START;
    let mut run = 0;
    let mut rest = pixels;
    while let Some((pixel, next)) = rest.split_first_chunk::<N>() {
        rest = next;
        let alpha = is![N == 4, pixel[3], 255];
        let color = [pixel[0], pixel[1], pixel[2], alpha];

        if u32::from_ne_bytes(color) == u32::from_ne_bytes(previous) {
            run += 1;
            if run == MAX_RUN || rest.is_empty() {
                push!([OP_RUN | (run - 1)]);
                run = 0;
            }
            continue;
        }
        if run > 0 {
            push!([OP_RUN | (run - 1)]);
            run = 0;
        }
        let slot = hash(color);
        if u32::from_ne_bytes(color) == u32::from_ne_bytes(seen[slot]) {
            push!([OP_INDEX | slot as u8]);
        } else {
            seen[slot] = color;
            if color[3] != previous[3] {
                push!([OP_RGBA, color[0], color[1], color[2], color[3]]);
            } else {
                let red = color[0].wrapping_sub(previous[0]);
                let green = color[1].wrapping_sub(previous[1]);
                let blue = color[2].wrapping_sub(previous[2]);
                // the differences, biased to be stored as unsigned
                let (r, g, b) = (red.wrapping_add(2), green.wrapping_add(2), blue.wrapping_add(2));
                let luma = green.wrapping_add(32);
                let from_red = red.wrapping_sub(green).wrapping_add(8);
                let from_blue = blue.wrapping_sub(green).wrapping_add(8);
                if r | g | b < 4 {
                    push!([OP_DIFF | r << 4 | g << 2 | b]);
                } else if luma < 64 && from_red | from_blue < 16 {
                    push!([OP_LUMA | luma, from_red << 4 | from_blue]);
                } else {
                    push!([OP_RGB, color[0], color[1], color[2]]);
                }
            }
        }
        previous = color;
    }
    push!(END);
    Ok(at)
}
