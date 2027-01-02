//
//! Defines [`KittyImage`].
//
// DOCS
// - https://sw.kovidgoyal.net/kitty/graphics-protocol/

use crate::{Cmp, Digits, Extent2, NotEnoughSpace, Position2, Radix, RasterIndexed8, RgbaBytes};
use crate::{is, slice, unwrap, write_at};

#[doc = crate::_tags!(image term)]
/// An image shown in a terminal with the [Kitty graphics protocol].
#[doc = crate::_doc_meta!{
    location("media/visual/image/term", struct KittyImage),
    test_size_of2(KittyImage = 4 align 4; niche !Option),
}]
/// It's just the number that identifies the image in the terminal. The methods write
/// the escape sequences to work with it, returning how many bytes they take.
///
/// Unlike with sixels, the terminal remembers the image: it's sent once, and can be then
/// placed over any cells, moved and removed without affecting the text, and without
/// sending it again.
///
/// The terminal is always asked to not reply. To know whether it supports the protocol
/// see [`Ansi::QUERY_KITTY_IMAGE`][crate::Ansi::QUERY_KITTY_IMAGE].
///
/// # Example
/// ```
/// # use devela::{Extent2, KittyImage, Palette, RasterIndexed8};
/// let colors = [[255, 0, 0, 255]];
/// let raster = RasterIndexed8::dense(
///     Extent2::new([1, 1]), &[0], Palette::new(&colors[..])).unwrap();
/// let (image, mut buf) = (KittyImage::new(7), [0; 128]);
///
/// let len = image.encode_indexed(raster, &mut buf).unwrap();
/// assert_eq!(&buf[..len], b"\x1b_Ga=t,q=2,f=32,i=7,s=1,v=1,m=0;/wAA/w==\x1b\\");
///
/// // Shows it at the cursor, over 2×1 cells, in front of the text.
/// let len = image.place(1, Extent2::new([2, 1]), 1, &mut buf).unwrap();
/// assert_eq!(&buf[..len], b"\x1b_Ga=p,q=2,C=1,i=7,p=1,c=2,r=1,z=1\x1b\\");
/// ```
/// [Kitty graphics protocol]: https://sw.kovidgoyal.net/kitty/graphics-protocol/
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KittyImage {
    id: u32,
}

/// The bytes of the pixels sent in each chunk, which become 4096 in Base64.
const CHUNK: usize = 3072;

#[rustfmt::skip]
impl KittyImage {
    /// Returns the image identified by `id`, which can't be 0.
    ///
    /// The images of all the programs in the same terminal share their numbers.
    pub const fn new(id: u32) -> Self { Self { id } }

    /// Returns the number that identifies the image.
    #[must_use]
    pub const fn id(self) -> u32 { self.id }

    /// Returns the length of an image of the given size in pixels, once encoded.
    ///
    /// It's never less than the bytes it really takes.
    #[must_use]
    pub const fn encoded_len(extent: Extent2<u32>) -> usize {
        Self::encoded_data_len(extent.dim[0] as usize * extent.dim[1] as usize * 4)
    }
    /// Returns the length of `len` bytes of pixel data, compressed or not, once encoded.
    ///
    /// It's never less than the bytes it really takes.
    #[must_use]
    pub const fn encoded_data_len(len: usize) -> usize {
        len.div_ceil(3) * 4 + 80 + len.div_ceil(CHUNK) * 16
    }

    /// Sends the pixels of an image to the terminal, without showing it yet.
    ///
    /// It replaces any image with the same number, along with its placements.
    /// The indices without a color in the palette are transparent.
    ///
    /// # Errors
    /// Returns [`NotEnoughSpace`] if `buf` is too short.
    pub const fn encode_indexed(self, raster: RasterIndexed8<'_, RgbaBytes>, buf: &mut [u8])
        -> Result<usize, NotEnoughSpace> {
        let [width, height] = raster.extent().dim;
        let total = width as usize * height as usize;
        let mut off = unwrap![ok? self.push_header(raster.extent(), b"", buf)];

        let (mut chunk, mut pixel) = ([0; CHUNK], 0);
        loop {
            let count = Cmp(total - pixel).min(CHUNK / 4);
            let mut i = 0;
            while i < count {
                let (x, y) = ((pixel % width as usize) as u32, (pixel / width as usize) as u32);
                let color = match raster.color_at(Position2::new([x, y])) {
                    Some(color) => *color,
                    None => [0; 4],
                };
                write_at![chunk, i * 4, color[0], color[1], color[2], color[3]];
                i += 1;
                pixel += 1;
            }
            let more = pixel < total;
            off = unwrap![ok? push_chunk(buf, off, more, slice![&chunk, ..count * 4])];
            is! { !more, return Ok(off) }
        }
    }

    /// Like [`encode_indexed`][Self::encode_indexed], for RGBA pixels already compressed.
    ///
    /// `data` must be a zlib stream (RFC 1950) of the `extent.x * extent.y * 4` bytes
    /// of the image, such as the one made by [`Zlib`][crate::Zlib]. It isn't checked here,
    /// and the terminal shows nothing if it's wrong.
    ///
    /// Pictures with flat areas or repeated rows usually take a small part
    /// of their size, which matters in slow terminals.
    ///
    /// # Errors
    /// Returns [`NotEnoughSpace`] if `buf` is too short. A length of
    /// [`encoded_data_len`][Self::encoded_data_len] of the data always suffices.
    pub const fn encode_zlib(self, extent: Extent2<u32>, data: &[u8], buf: &mut [u8])
        -> Result<usize, NotEnoughSpace> {
        let mut off = unwrap![ok? self.push_header(extent, b",o=z", buf)];
        let mut start = 0;
        loop {
            let end = start + Cmp(data.len() - start).min(CHUNK);
            let more = end < data.len();
            off = unwrap![ok? push_chunk(buf, off, more, slice![data, start, ..end])];
            is! { !more, return Ok(off) }
            start = end;
        }
    }

    /// Writes the start of the command that sends the pixels, returning its length.
    const fn push_header(self, extent: Extent2<u32>, keys: &[u8], buf: &mut [u8])
        -> Result<usize, NotEnoughSpace> {
        let mut off = unwrap![ok? push(buf, 0, b"\x1b_Ga=t,q=2,f=32")];
        off = unwrap![ok? push(buf, off, keys)];
        off = unwrap![ok? push_key(buf, off, b",i=", self.id)];
        off = unwrap![ok? push_key(buf, off, b",s=", extent.dim[0])];
        push_key(buf, off, b",v=", extent.dim[1])
    }

    /// Shows the image from the cursor, scaled to the given columns and rows of cells.
    ///
    /// An image can be shown several times, with different `placement` numbers. Using
    /// one again moves it. The cursor stays where it is.
    ///
    /// The image is in front of the text with a `layer` of 0 or more, and behind it if negative.
    /// But `tmux` 3.9 only accepts the layer 0, and shows nothing with any other.
    ///
    /// # Errors
    /// Returns [`NotEnoughSpace`] if `buf` is too short.
    pub const fn place(self, placement: u32, cells: Extent2<u16>, layer: i32, buf: &mut [u8])
        -> Result<usize, NotEnoughSpace> {
        let mut off = unwrap![ok? push(buf, 0, b"\x1b_Ga=p,q=2,C=1")];
        off = unwrap![ok? push_key(buf, off, b",i=", self.id)];
        off = unwrap![ok? push_key(buf, off, b",p=", placement)];
        off = unwrap![ok? push_key(buf, off, b",c=", cells.dim[0] as u32)];
        off = unwrap![ok? push_key(buf, off, b",r=", cells.dim[1] as u32)];
        let sign: &[u8] = is! { layer < 0, b",z=-", b",z=" };
        off = unwrap![ok? push_key(buf, off, sign, layer.unsigned_abs())];
        push(buf, off, b"\x1b\\")
    }
    /// Stops showing the image in one of its placements. The terminal still remembers it.
    ///
    /// # Errors
    /// Returns [`NotEnoughSpace`] if `buf` is too short.
    pub const fn unplace(self, placement: u32, buf: &mut [u8]) -> Result<usize, NotEnoughSpace> {
        let mut off = unwrap![ok? push(buf, 0, b"\x1b_Ga=d,d=i,q=2")];
        off = unwrap![ok? push_key(buf, off, b",i=", self.id)];
        off = unwrap![ok? push_key(buf, off, b",p=", placement)];
        push(buf, off, b"\x1b\\")
    }
    /// Makes the terminal forget the image, along with all its placements.
    ///
    /// # Errors
    /// Returns [`NotEnoughSpace`] if `buf` is too short.
    pub const fn delete(self, buf: &mut [u8]) -> Result<usize, NotEnoughSpace> {
        let mut off = unwrap![ok? push(buf, 0, b"\x1b_Ga=d,d=I,q=2")];
        off = unwrap![ok? push_key(buf, off, b",i=", self.id)];
        push(buf, off, b"\x1b\\")
    }
}

/// Writes the data of a chunk and ends it, opening the next one if there are `more`.
const fn push_chunk(
    buf: &mut [u8],
    off: usize,
    more: bool,
    bytes: &[u8],
) -> Result<usize, NotEnoughSpace> {
    let off = unwrap![ok? push(buf, off, is! { more, b",m=1;", b",m=0;" })];
    let needed = off + Radix::<64>::STD.encoded_len(bytes.len());
    is! { buf.len() < needed, return Err(NotEnoughSpace(Some(needed))) }
    let _ = Radix::<64>::STD.encode_to_slice(bytes, slice![mut buf, off, ..]);
    let off = unwrap![ok? push(buf, needed, b"\x1b\\")];
    is! { !more, Ok(off), push(buf, off, b"\x1b_Gq=2") }
}

/// Writes some bytes, returning the new offset.
const fn push(buf: &mut [u8], off: usize, bytes: &[u8]) -> Result<usize, NotEnoughSpace> {
    let end = off + bytes.len();
    is! { buf.len() < end, return Err(NotEnoughSpace(Some(end))) }
    slice![mut buf, off, ..end].copy_from_slice(bytes);
    Ok(end)
}
/// Writes a key with a number, returning the new offset.
const fn push_key(buf: &mut [u8], off: usize, key: &[u8], n: u32) -> Result<usize, NotEnoughSpace> {
    let off = unwrap![ok? push(buf, off, key)];
    let end = off + Digits(n).count_digits10() as usize;
    is! { buf.len() < end, return Err(NotEnoughSpace(Some(end))) }
    Ok(off + Digits(n).write_digits10(buf, off))
}

#[cfg(test)]
mod _test {
    use super::*;
    use crate::Palette;

    #[test]
    fn chunks() {
        // 40×40 pixels take 6400 bytes: two full chunks and a last one of 256.
        const N: usize = 40 * 40;
        let mut pixels = [9; N];
        pixels[N - 1] = 0;
        let colors = [[1, 2, 3, 255]];
        let extent = Extent2::new([40, 40]);
        let raster = RasterIndexed8::dense(extent, &pixels, Palette::new(&colors[..])).unwrap();
        let mut buf = [0; 9000];
        let len = KittyImage::new(12).encode_indexed(raster, &mut buf).unwrap();
        assert!(len <= KittyImage::encoded_len(extent));

        let mut decoded = [0; N * 4];
        let (mut n, mut chunks) = (0, 0);
        let mut rest = &buf[..len];
        while !rest.is_empty() {
            let end = rest.iter().position(|b| *b == b'\\').unwrap();
            let data = rest.iter().position(|b| *b == b';').unwrap();
            let keys: &[u8] = match chunks {
                0 => b"\x1b_Ga=t,q=2,f=32,i=12,s=40,v=40,m=1",
                1 => b"\x1b_Gq=2,m=1",
                _ => b"\x1b_Gq=2,m=0",
            };
            assert_eq!(&rest[..data], keys);
            let text = &rest[data + 1..end - 1];
            assert!(text.len() <= 4096);
            n += Radix::<64>::STD.decode_from_slice(text, &mut decoded[n..]).unwrap();
            chunks += 1;
            rest = &rest[end + 1..];
        }
        assert_eq!((chunks, n), (3, N * 4));
        assert!(decoded[..n - 4].iter().all(|b| *b == 0));
        assert_eq!(decoded[n - 4..], [1, 2, 3, 255]);

        let mut too_short = |short| {
            assert!(KittyImage::new(12).encode_indexed(raster, &mut buf[..short]).is_err());
        };
        if cfg!(miri) {
            // Each try encodes up to the cut: only the header, the middle and the end.
            [0, 20, 30, len / 2, len - 1].into_iter().for_each(too_short);
        } else {
            (0..len).step_by(7).for_each(&mut too_short);
            too_short(len - 1);
        }
    }
    #[test]
    fn compressed() {
        let (image, mut buf) = (KittyImage::new(7), [0; 8192]);
        // It doesn't check the data, which only has to be split in chunks.
        let len = image.encode_zlib(Extent2::new([2, 1]), &[0; 3], &mut buf).unwrap();
        assert_eq!(&buf[..len], b"\x1b_Ga=t,q=2,f=32,o=z,i=7,s=2,v=1,m=0;AAAA\x1b\\");
        let data = [0; CHUNK + 1];
        let len = image.encode_zlib(Extent2::new([64, 64]), &data, &mut buf).unwrap();
        assert!(len <= KittyImage::encoded_data_len(data.len()));
        assert!(buf[..len].ends_with(b"\x1b\\\x1b_Gq=2,m=0;AA==\x1b\\"));
        assert!(image.encode_zlib(Extent2::new([64, 64]), &data, &mut [0; 100]).is_err());
    }

    #[test]
    fn commands() {
        let (image, mut buf) = (KittyImage::new(5), [0; 64]);
        let n = image.place(2, Extent2::new([12, 4]), -1, &mut buf).unwrap();
        assert_eq!(&buf[..n], b"\x1b_Ga=p,q=2,C=1,i=5,p=2,c=12,r=4,z=-1\x1b\\");
        let n = image.unplace(2, &mut buf).unwrap();
        assert_eq!(&buf[..n], b"\x1b_Ga=d,d=i,q=2,i=5,p=2\x1b\\");
        let n = image.delete(&mut buf).unwrap();
        assert_eq!(&buf[..n], b"\x1b_Ga=d,d=I,q=2,i=5\x1b\\");
        assert!(image.delete(&mut buf[..n - 1]).is_err());
    }
}
