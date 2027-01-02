//
//! Defines [`OtfOutline`], decoding the `glyf` table.
//

use super::define::u16_at;
use crate::{FontGlyphId, IteratorFused, Otf, OtfError, PathCommand, Point2, is, whilst};

/* flags of each point */

const ON_CURVE: u8 = 0x01;
const X_SHORT: u8 = 0x02;
const Y_SHORT: u8 = 0x04;
const REPEAT: u8 = 0x08;
/// For a short `x`, that it's positive; else, that it doesn't change.
const X_SAME: u8 = 0x10;
/// For a short `y`, that it's positive; else, that it doesn't change.
const Y_SAME: u8 = 0x20;

impl<'a> Otf<'a> {
    /// Returns the outline of a glyph, as a stream of path commands.
    ///
    /// Positions are in font units, with `y` growing upwards: map them with an
    /// [`AffineMap2`][crate::AffineMap2] to place the glyph on a raster.
    /// A blank glyph, like a space, gives no commands.
    ///
    /// The whole glyph gets checked here, so that the stream can't fail.
    ///
    /// # Errors
    /// - [`OtfError::BadGlyph`] if there's no such glyph, or it's damaged.
    /// - [`OtfError::Unsupported`] for a compound glyph, made out of others,
    ///   as accented letters often are.
    ///
    /// # Examples
    /// ```
    /// use devela::{AffineMap2, FontGlyphId, Otf, OtfError, PathSink};
    ///
    /// /// Draws `c` at `size` pixels per em, its baseline starting at `[x, y]`.
    /// fn draw(
    ///     font: &Otf,
    ///     c: char,
    ///     size: f32,
    ///     [x, y]: [f32; 2],
    ///     sink: &mut impl PathSink<f32>,
    /// ) -> Result<(), OtfError> {
    ///     let scale = size / f32::from(font.units_per_em());
    ///     // font units grow upwards, raster cells downwards
    ///     let map = AffineMap2::scaling(scale, -scale).then(&AffineMap2::translating(x, y));
    ///     let glyph = font.glyph_id(c).unwrap_or(FontGlyphId::NOTDEF);
    ///     for command in font.outline(glyph)? {
    ///         sink.command(command.mapped(&map));
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub const fn outline(&self, glyph: FontGlyphId) -> Result<OtfOutline<'a>, OtfError> {
        match self.glyph_data(glyph) {
            Some(data) => OtfOutline::new(data, glyph),
            None => Err(OtfError::BadGlyph(glyph)),
        }
    }
}

#[doc = crate::_tags!(font codec iterator)]
/// The path of a TrueType glyph, decoded as it's read.
#[doc = crate::_doc_meta!{
    location("media/font/format/otf", struct OtfOutline),
    test_size_of2(OtfOutline<'_> = {
        64: 128 align 8, 32: 96 align 4, 16a1: 70 align 1, 16a2: 74 align 2,
    }; niche Option),
}]
/// It yields a [`PathCommand`] at a time, in font units, without storing the
/// points. Curves are quadratic, and every contour ends with
/// [`Close`][PathCommand::Close].
///
/// Get one from [`Otf::outline`].
#[must_use]
#[derive(Clone, Debug)]
pub struct OtfOutline<'a> {
    /* what's left of each array in the glyph */
    ends: &'a [u8],
    flags: &'a [u8],
    xs: &'a [u8],
    ys: &'a [u8],
    /* decoding the points */
    index: u32,
    points: u32,
    flag: u8,
    repeat: u8,
    x: i32,
    y: i32,
    /* the current contour */
    /// Where the path starts.
    first_on: Option<Point2<f32>>,
    /// A control point that came before the start, needed at the end.
    first_off: Option<Point2<f32>>,
    /// A control point waiting for the next point.
    last_off: Option<Point2<f32>>,
    closing: bool,
    /// `x_min, y_min, x_max, y_max`.
    bounds: [i16; 4],
}

impl<'a> OtfOutline<'a> {
    /// Returns the lower left and upper right corners of the box that holds
    /// the glyph, as the font states it. A blank glyph has both at the origin.
    pub const fn bounds(&self) -> [Point2<i16>; 2] {
        let [x_min, y_min, x_max, y_max] = self.bounds;
        [Point2::new([x_min, y_min]), Point2::new([x_max, y_max])]
    }

    /// Advances the outline and returns its next command.
    #[must_use]
    pub const fn next(&mut self) -> Option<PathCommand<f32>> {
        loop {
            if self.closing {
                match self.close_step() {
                    Some(command) => return Some(command),
                    None => continue,
                }
            }
            is! { self.index == self.points, return None }
            let (point, on_curve) = self.read_point();
            if let [high, low, rest @ ..] = self.ends {
                if u16::from_be_bytes([*high, *low]) as u32 + 1 == self.index {
                    self.closing = true;
                    self.ends = rest;
                }
            }
            if let Some(command) = self.point_step(point, on_curve) {
                return Some(command);
            }
        }
    }

    /* private */

    /// Reads the glyph in `data`, checking that its points can all be decoded.
    pub(super) const fn new(data: &'a [u8], glyph: FontGlyphId) -> Result<Self, OtfError> {
        let bad = OtfError::BadGlyph(glyph);
        let mut outline = Self {
            ends: &[],
            flags: &[],
            xs: &[],
            ys: &[],
            index: 0,
            points: 0,
            flag: 0,
            repeat: 0,
            x: 0,
            y: 0,
            first_on: None,
            first_off: None,
            last_off: None,
            closing: false,
            bounds: [0; 4],
        };
        is! { data.is_empty(), return Ok(outline) }

        let Some(contours) = u16_at(data, 0) else { return Err(bad) };
        whilst! { i in 0..4; {
            let Some(bound) = u16_at(data, 2 + i * 2) else { return Err(bad) };
            outline.bounds[i] = bound.cast_signed();
        }}
        let contours = contours.cast_signed();
        is! { contours < 0, return Err(OtfError::Unsupported) }
        is! { contours == 0, return Ok(outline) }

        // the header, the last point of each contour, and the instructions
        let ends_len = contours as u32 * 2;
        is! { 12 + ends_len as u64 > data.len() as u64, return Err(bad) }
        let (_, rest) = data.split_at(10);
        let (ends, _) = rest.split_at(ends_len as usize);
        let mut previous: i32 = -1;
        whilst! { i in 0..contours as usize; {
            let Some(end) = u16_at(ends, i * 2) else { return Err(bad) };
            is! { end as i32 <= previous, return Err(bad) }
            previous = end as i32;
        }}
        let points = previous as u32 + 1;
        let Some(instructions) = u16_at(data, 10 + ends_len as usize) else {
            return Err(bad);
        };
        let flags_at = 12 + ends_len as u64 + instructions as u64;
        is! { flags_at > data.len() as u64, return Err(bad) }
        let (_, flags) = data.split_at(flags_at as usize);

        // walk the flags to find where the coordinates start and end
        let (mut at, mut counted) = (0, 0_u32);
        let (mut x_len, mut y_len) = (0_u32, 0_u32);
        while counted < points {
            is! { at >= flags.len(), return Err(bad) }
            let flag = flags[at];
            at += 1;
            let mut run = 1;
            if flag & REPEAT != 0 {
                is! { at >= flags.len(), return Err(bad) }
                run += flags[at] as u32;
                at += 1;
            }
            is! { run > points - counted, return Err(bad) }
            x_len += run * delta_len(flag, X_SHORT, X_SAME);
            y_len += run * delta_len(flag, Y_SHORT, Y_SAME);
            counted += run;
        }
        let (flags, rest) = flags.split_at(at);
        is! { x_len as u64 + y_len as u64 > rest.len() as u64, return Err(bad) }
        let (xs, rest) = rest.split_at(x_len as usize);
        let (ys, _) = rest.split_at(y_len as usize);

        outline.ends = ends;
        outline.flags = flags;
        outline.xs = xs;
        outline.ys = ys;
        outline.points = points;
        Ok(outline)
    }

    /// Decodes the next point, and whether it's on the curve.
    const fn read_point(&mut self) -> (Point2<f32>, bool) {
        if self.repeat > 0 {
            self.repeat -= 1;
        } else if let [flag, rest @ ..] = self.flags {
            (self.flag, self.flags) = (*flag, rest);
            if self.flag & REPEAT != 0 {
                if let [repeat, rest @ ..] = self.flags {
                    (self.repeat, self.flags) = (*repeat, rest);
                }
            }
        }
        // At most `65_536` deltas of an `i16` each: it can't overflow.
        self.x += read_delta(&mut self.xs, self.flag, X_SHORT, X_SAME);
        self.y += read_delta(&mut self.ys, self.flag, Y_SHORT, Y_SAME);
        self.index += 1;
        (Point2::new([self.x as f32, self.y as f32]), self.flag & ON_CURVE != 0)
    }

    /// Takes the next point of a contour.
    ///
    /// Two control points in a row imply a point on the curve halfway.
    const fn point_step(&mut self, point: Point2<f32>, on_curve: bool) -> Option<PathCommand<f32>> {
        use PathCommand::{LineTo, MoveTo, QuadTo};
        if self.first_on.is_none() {
            // a contour can start with a control point: wait for where to start
            let start = match (on_curve, self.first_off) {
                (true, _) => point,
                (false, Some(off)) => {
                    self.last_off = Some(point);
                    midpoint(off, point)
                }
                (false, None) => {
                    self.first_off = Some(point);
                    return None;
                }
            };
            self.first_on = Some(start);
            return Some(MoveTo(start));
        }
        match (self.last_off, on_curve) {
            (None, true) => Some(LineTo(point)),
            (None, false) => {
                self.last_off = Some(point);
                None
            }
            (Some(off), true) => {
                self.last_off = None;
                Some(QuadTo(off, point))
            }
            (Some(off), false) => {
                self.last_off = Some(point);
                Some(QuadTo(off, midpoint(off, point)))
            }
        }
    }

    /// Returns what's left to get back to the start of the contour, one command
    /// at a time, and `None` once a contour without a start is discarded.
    const fn close_step(&mut self) -> Option<PathCommand<f32>> {
        use PathCommand::{Close, QuadTo};
        let Some(start) = self.first_on else {
            (self.first_off, self.closing) = (None, false);
            return None;
        };
        match (self.last_off, self.first_off) {
            (Some(last), Some(first)) => {
                self.last_off = None;
                Some(QuadTo(last, midpoint(last, first)))
            }
            (Some(off), None) => {
                self.last_off = None;
                Some(QuadTo(off, start))
            }
            (None, Some(off)) => {
                self.first_off = None;
                Some(QuadTo(off, start))
            }
            (None, None) => {
                (self.first_on, self.closing) = (None, false);
                Some(Close)
            }
        }
    }
}

impl Iterator for OtfOutline<'_> {
    type Item = PathCommand<f32>;

    fn next(&mut self) -> Option<Self::Item> {
        Self::next(self)
    }
}
impl IteratorFused for OtfOutline<'_> {}

/* helpers */

const fn midpoint(a: Point2<f32>, b: Point2<f32>) -> Point2<f32> {
    let ([ax, ay], [bx, by]) = (a.coords, b.coords);
    Point2::new([(ax + bx) * 0.5, (ay + by) * 0.5])
}
/// The bytes that the coordinate of a point takes.
const fn delta_len(flag: u8, short: u8, same: u8) -> u32 {
    is! { flag & short != 0, return 1 }
    is![flag & same != 0, 0, 2]
}
/// Takes the change in a coordinate from the bytes left for it.
const fn read_delta(bytes: &mut &[u8], flag: u8, short: u8, same: u8) -> i32 {
    if flag & short != 0 {
        if let [delta, rest @ ..] = *bytes {
            *bytes = rest;
            return is![flag & same != 0, *delta as i32, -(*delta as i32)];
        }
    } else if flag & same == 0 {
        if let [high, low, rest @ ..] = *bytes {
            *bytes = rest;
            return i16::from_be_bytes([*high, *low]) as i32;
        }
    }
    0
}
