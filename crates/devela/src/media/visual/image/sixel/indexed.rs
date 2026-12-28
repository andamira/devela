//
//! Encodes indexed rasters as sixels.
//

use crate::{Cmp, Digits, Extent2, NotEnoughSpace, Position2, RasterIndexed8};
use crate::{SixelChar, SixelColor, SixelEncoder};
use crate::{is, slice, unwrap, whilst, write_at};

/// # Indexed rasters
#[rustfmt::skip]
impl SixelEncoder<0> {
    /// Encodes an indexed raster with its own palette, returning the number of bytes written.
    ///
    /// The indices are used as they are, as the sixel color registers, so there's no color
    /// quantization. The indices without a color in the palette are transparent.
    ///
    /// Terminals draw sixels in bands of 6 pixels. An image whose height isn't a multiple
    /// of 6 can take a row of cells more than expected.
    ///
    /// # Errors
    /// Returns [`NotEnoughSpace`] if `buf` is too short.
    ///
    /// # Example
    /// ```
    /// # use devela::{Extent2, Palette, RasterIndexed8, SixelColor, SixelEncoder};
    /// let colors = [SixelColor::new_rgb(90, 0, 0), SixelColor::new_rgb(0, 0, 90)];
    /// let pixels = [0, 0, 0, 0, 9, 1]; // 9 has no color: it's transparent
    /// let raster = RasterIndexed8::dense(
    ///     Extent2::new([6, 1]), &pixels, Palette::new(&colors[..])).unwrap();
    ///
    /// let mut buf = [0; 64];
    /// let len = SixelEncoder::encode_indexed(raster, &mut buf).unwrap();
    /// assert_eq!(&buf[..len], b"\x1bP;1;q\"1;1;6;1#0;2;90;0;0#1;2;0;0;90#0!4@$#1!5?@\x1b\\");
    /// ```
    pub const fn encode_indexed(raster: RasterIndexed8<'_, SixelColor>, buf: &mut [u8])
        -> Result<usize, NotEnoughSpace> {
        let [width, height] = raster.extent().dim;
        let palette = raster.palette();
        // The registers go from 0 to 255, like the indices.
        let colors = Cmp(palette.len()).min(256) as u16;

        let mut off = unwrap![ok? Self::write_sixel_start(buf, Extent2::new([width, height]))];
        whilst! { index in 0..colors; {
            if let Some(color) = palette.get(index as usize) {
                off = unwrap![ok? write_register(buf, off, index)];
                is! { buf.len() < off + 13, return Err(NotEnoughSpace(Some(off + 13))) }
                write_at![buf, +=off, b';', b'2'];
                let (r, g, b) = color.components();
                let rgb = [r, g, b];
                whilst! { i in 0..3; {
                    write_at![buf, +=off, b';'];
                    off += Digits(rgb[i]).write_digits10(buf, off);
                }}
            }
        }}

        let mut top = 0;
        while top < height {
            let rows = Cmp(height - top).min(6);
            let mut first = true;
            whilst! { index in 0..colors; {
                let columns = band_end(&raster, index as u8, top, rows);
                if columns > 0 {
                    // Each color is drawn over the same band, returning to its start.
                    if !first {
                        is! { off >= buf.len(), return Err(NotEnoughSpace(Some(off + 1))) }
                        write_at![buf, +=off, b'$'];
                    }
                    first = false;
                    off = unwrap![ok? write_register(buf, off, index)];
                    let mut x = 0;
                    while x < columns {
                        let mask = band_mask(&raster, index as u8, x, top, rows);
                        let start = x;
                        x += 1;
                        while x < columns && band_mask(&raster, index as u8, x, top, rows) == mask {
                            x += 1;
                        }
                        off = unwrap![ok? write_run(buf, off, mask, x - start)];
                    }
                }
            }}
            top += rows;
            if top < height {
                is! { off >= buf.len(), return Err(NotEnoughSpace(Some(off + 1))) }
                write_at![buf, +=off, b'-'];
            }
        }
        let end = unwrap![ok? Self::write_sixel_end(slice![mut buf, off, ..])];
        Ok(off + end)
    }
}

/// Returns which of the `rows` pixels from `(x, top)` down have the given index.
const fn band_mask(
    raster: &RasterIndexed8<'_, SixelColor>,
    index: u8,
    x: u32,
    top: u32,
    rows: u32,
) -> u8 {
    let mut mask = 0;
    whilst! { dy in 0..rows; {
        if let Some(i) = raster.index_at(Position2::new([x, top + dy])) {
            is! { i == index, mask |= 1 << dy }
        }
    }}
    mask
}
/// Returns the column after the last one with the given index in a band, or 0 if none has it.
const fn band_end(raster: &RasterIndexed8<'_, SixelColor>, index: u8, top: u32, rows: u32) -> u32 {
    let mut end = raster.extent().dim[0];
    while end > 0 && band_mask(raster, index, end - 1, top, rows) == 0 {
        end -= 1;
    }
    end
}

/// Writes the selection of a color register, returning the new offset.
const fn write_register(buf: &mut [u8], off: usize, index: u16) -> Result<usize, NotEnoughSpace> {
    is! { buf.len() < off + 4, return Err(NotEnoughSpace(Some(off + 4))) }
    buf[off] = b'#';
    Ok(off + 1 + Digits(index).write_digits10(buf, off + 1))
}
/// Writes `count` equal sixels, returning the new offset.
const fn write_run(
    buf: &mut [u8],
    mut off: usize,
    mask: u8,
    count: u32,
) -> Result<usize, NotEnoughSpace> {
    is! { buf.len() < off + 12, return Err(NotEnoughSpace(Some(off + 12))) }
    let sixel = SixelChar::from_bitmask(mask).as_byte();
    if count > 3 {
        write_at![buf, +=off, b'!'];
        off += Digits(count).write_digits10(buf, off);
        write_at![buf, +=off, sixel];
    } else {
        whilst! { i in 0..count; {
            write_at![buf, +=off, sixel];
        }}
    }
    Ok(off)
}

#[cfg(test)]
mod _test {
    use super::*;
    use crate::Palette;

    const RED: SixelColor = SixelColor::new_rgb(99, 0, 0);
    const BLUE: SixelColor = SixelColor::new_rgb(0, 0, 99);

    #[track_caller]
    fn check(extent: [u32; 2], pixels: &[u8], colors: &[SixelColor], expected: &str) {
        let palette = Palette::new(colors);
        let raster = RasterIndexed8::dense(Extent2::new(extent), pixels, palette).unwrap();
        let mut buf = [0; 256];
        let len = SixelEncoder::encode_indexed(raster, &mut buf).unwrap();
        let [w, h] = extent;
        let mut start = [0; 32];
        let n = SixelEncoder::<0>::write_sixel_start(&mut start, Extent2::new([w, h])).unwrap();
        assert_eq!(&buf[..n], &start[..n]);
        assert_eq!(str::from_utf8(&buf[n..len - 2]).unwrap(), expected);
        assert_eq!(&buf[len - 2..len], b"\x1b\\");
        // Every shorter buffer is an error, and never a panic.
        for short in 0..len {
            assert!(SixelEncoder::encode_indexed(raster, &mut buf[..short]).is_err());
        }
    }
    #[test]
    fn sizes() {
        check([1, 1], &[0], &[RED], "#0;2;99;0;0#0@");
        check([1, 6], &[0; 6], &[RED], "#0;2;99;0;0#0~");
        check([1, 7], &[0; 7], &[RED], "#0;2;99;0;0#0~-#0@");
    }
    #[test]
    fn colors_and_transparency() {
        check([1, 2], &[0, 1], &[RED, BLUE], "#0;2;99;0;0#1;2;0;0;99#0@$#1A");
        check([2, 1], &[7, 1], &[RED, BLUE], "#0;2;99;0;0#1;2;0;0;99#1?@");
        check([2, 1], &[7, 7], &[RED, BLUE], "#0;2;99;0;0#1;2;0;0;99");
        // Bands without a color are skipped.
        check([1, 7], &[1, 1, 1, 1, 1, 1, 0], &[RED, BLUE], "#0;2;99;0;0#1;2;0;0;99#1~-#0@");
    }
    #[test]
    fn runs() {
        check([3, 1], &[0; 3], &[RED], "#0;2;99;0;0#0@@@");
        check([4, 1], &[0; 4], &[RED], "#0;2;99;0;0#0!4@");
        check([256, 1], &[0; 256], &[RED], "#0;2;99;0;0#0!256@");
    }
}
