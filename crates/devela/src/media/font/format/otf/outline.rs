//
//! Defines [`OtfOutline`] and [`OtfOutlineKind`], and decodes the outlines.
//

use super::{
    charstring::{Charstring, Fault},
    define::{Glyf, Glyphs, u16_at},
    glyf::{Component, ComponentError, ON_CURVE, Simple},
};
use crate::{AffineMap2, FontGlyphId, IteratorFused, Otf, OtfError, PathCommand, Point2};
use crate::{is, whilst};

/// The most components that one glyph can draw, however they're nested.
const MAX_COMPONENTS: u16 = 1024;
/// The most points that one glyph can have, the same for a compound one.
const MAX_POINTS: u32 = 1 << 16;

/// What's left to draw of a compound glyph.
#[derive(Clone, Copy, Debug)]
struct Frame<'a> {
    /// The records of its components.
    records: &'a [u8],
    /// Where the glyph goes within the outline.
    map: AffineMap2<f32>,
}

impl<'a> Otf<'a> {
    /// Returns the outline of a glyph, as a stream of path commands.
    ///
    /// Positions are in font units, with `y` growing upwards: map them with an
    /// [`AffineMap2`][crate::AffineMap2] to place the glyph on a raster.
    /// A blank glyph, like a space, gives no commands. A compound one, made out
    /// of others as accented letters often are, gives the paths of its parts.
    ///
    /// The whole glyph gets checked here, so that the stream can't fail.
    ///
    /// The numbers of `CFF ` outlines are taken to be font units, as fonts
    /// state them in `head`: its `FontMatrix` is not read.
    ///
    /// # Errors
    /// - [`OtfError::BadGlyph`] if there's no such glyph, or it's damaged.
    ///   That includes a compound glyph nested deeper than
    ///   [`OtfOutline::MAX_DEPTH`], like one that contains itself.
    /// - [`OtfError::Unsupported`] for what very few fonts do: a compound glyph
    ///   that places a part by making two points meet, or a `CFF ` one that
    ///   computes its numbers or composes an accented letter.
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
        is! { glyph.get() >= self.count, return Err(OtfError::BadGlyph(glyph)) }
        match self.glyphs {
            Glyphs::Glyf(glyf) => OtfOutline::from_glyf(glyf, glyph),
            Glyphs::Cff(cff) => {
                let bad = OtfError::BadGlyph(glyph);
                let (Some(code), Some(local)) = (cff.charstring(glyph), cff.subrs(glyph)) else {
                    return Err(bad);
                };
                OtfOutline::from_cff(Charstring::new(code, cff.global_subrs, local), glyph)
            }
        }
    }
}

#[doc = crate::_tags!(font codec)]
/// How the glyphs of a font are described.
#[doc = crate::_doc_meta!{
    location("media/font", enum OtfOutlineKind),
    test_size_of(OtfOutlineKind = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OtfOutlineKind {
    /// TrueType outlines, in the `glyf` table, with quadratic curves.
    Glyf,
    /// Compact Font Format outlines, in the `CFF ` table, with cubic curves.
    Cff,
}

#[doc = crate::_tags!(font codec iterator)]
/// The path of a glyph, decoded as it's read.
#[doc = crate::_doc_meta!{
    location("media/font", struct OtfOutline),
    test_size_of(OtfOutline<'_> = {
        64: 536 align 8, 32: 412 align 4, 16a1: 339 align 1, 16a2: 344 align 2,
    }; niche Option),
}]
/// It yields a [`PathCommand`] at a time, in font units, without storing the
/// points. Curves are quadratic or cubic, as the [`OtfOutlineKind`] says, and
/// every contour ends with [`Close`][PathCommand::Close].
///
/// Get one from [`Otf::outline`].
#[must_use]
#[derive(Clone, Debug)]
pub struct OtfOutline<'a> {
    decoder: Decoder<'a>,
    /// `x_min, y_min, x_max, y_max`.
    bounds: [i16; 4],
}

#[derive(Clone, Debug)]
enum Decoder<'a> {
    Glyf(GlyfOutline<'a>),
    Cff(Charstring<'a>),
}

/// The state of decoding a glyph from `glyf`.
#[derive(Clone, Debug)]
struct GlyfOutline<'a> {
    /// Where to find the parts of a compound glyph.
    glyphs: Glyf<'a>,
    /// The glyph that was asked for.
    glyph: FontGlyphId,

    /* the simple glyph being decoded */
    simple: Simple<'a>,
    /// Where it goes within the outline.
    map: AffineMap2<f32>,

    /* the compound glyphs that contain it, from the outermost in */
    frames: [Frame<'a>; OtfOutline::MAX_DEPTH],
    depth: usize,
    /// The components and points met so far, to limit them.
    components: u16,
    points: u32,

    /* the current contour */
    /// Where the path starts.
    first_on: Option<Point2<f32>>,
    /// A control point that came before the start, needed at the end.
    first_off: Option<Point2<f32>>,
    /// A control point waiting for the next point.
    last_off: Option<Point2<f32>>,
    closing: bool,
}

impl<'a> OtfOutline<'a> {
    /// How deep compound glyphs can nest.
    pub const MAX_DEPTH: usize = 8;

    /// Returns the lower left and upper right corners of the box that holds
    /// the glyph. A blank glyph has both at the origin.
    ///
    /// `glyf` states it for each glyph. `CFF ` doesn't, so it's the box of all
    /// the points of the path, control points included.
    pub const fn bounds(&self) -> [Point2<i16>; 2] {
        let [x_min, y_min, x_max, y_max] = self.bounds;
        [Point2::new([x_min, y_min]), Point2::new([x_max, y_max])]
    }

    /// Advances the outline and returns its next command.
    #[must_use]
    pub const fn next(&mut self) -> Option<PathCommand<f32>> {
        match &mut self.decoder {
            Decoder::Glyf(glyf) => glyf.next(),
            Decoder::Cff(charstring) => match charstring.next() {
                Ok(command) => command,
                // `outline` already went through all this, so it can't fail
                Err(_) => None,
            },
        }
    }

    /* private */

    /// Reads a `glyf` record, checking that it can be decoded to its end.
    const fn from_glyf(glyphs: Glyf<'a>, glyph: FontGlyphId) -> Result<Self, OtfError> {
        let bad = OtfError::BadGlyph(glyph);
        let Some(data) = glyphs.data(glyph) else { return Err(bad) };
        let mut bounds = [0; 4];
        if !data.is_empty() {
            whilst! { i in 0..4; {
                let Some(bound) = u16_at(data, 2 + i * 2) else { return Err(bad) };
                bounds[i] = bound.cast_signed();
            }}
        }

        // go through all of it once, so that reading it later can't fail
        let mut check = GlyfOutline::empty(glyphs, glyph);
        if let Err(e) = check.enter(data, AffineMap2::IDENTITY) {
            return Err(e);
        }
        loop {
            match check.advance() {
                Ok(true) => {}
                Ok(false) => break,
                Err(e) => return Err(e),
            }
        }

        let mut outline = GlyfOutline::empty(glyphs, glyph);
        match outline.enter(data, AffineMap2::IDENTITY) {
            Ok(_) => Ok(Self { decoder: Decoder::Glyf(outline), bounds }),
            Err(e) => Err(e),
        }
    }

    /// Runs a charstring to its end, to check it and to measure what it draws.
    const fn from_cff(charstring: Charstring<'a>, glyph: FontGlyphId) -> Result<Self, OtfError> {
        let mut check = charstring;
        // `x_min, y_min, x_max, y_max`, once there's a point
        let mut measured: Option<[f32; 4]> = None;
        loop {
            let command = match check.next() {
                Ok(Some(command)) => command,
                Ok(None) => break,
                Err(Fault::Damaged) => return Err(OtfError::BadGlyph(glyph)),
                Err(Fault::Unsupported) => return Err(OtfError::Unsupported),
            };
            let (points, count) = match command {
                PathCommand::MoveTo(p) | PathCommand::LineTo(p) => ([p, p, p], 1),
                PathCommand::QuadTo(a, p) => ([a, p, p], 2),
                PathCommand::CubicTo(a, b, p) => ([a, b, p], 3),
                PathCommand::Close => continue,
            };
            whilst! { i in 0..count; {
                let [x, y] = points[i].coords;
                measured = Some(match measured {
                    None => [x, y, x, y],
                    Some([a, b, c, d]) => [a.min(x), b.min(y), c.max(x), d.max(y)],
                });
            }}
        }
        let bounds = match measured {
            None => [0; 4],
            Some([a, b, c, d]) => [floor_i16(a), floor_i16(b), -floor_i16(-c), -floor_i16(-d)],
        };
        Ok(Self { decoder: Decoder::Cff(charstring), bounds })
    }
}

impl Iterator for OtfOutline<'_> {
    type Item = PathCommand<f32>;

    fn next(&mut self) -> Option<Self::Item> {
        Self::next(self)
    }
}
impl IteratorFused for OtfOutline<'_> {}

impl<'a> GlyfOutline<'a> {
    const fn next(&mut self) -> Option<PathCommand<f32>> {
        loop {
            if self.closing {
                match self.close_step() {
                    Some(command) => return Some(command),
                    None => continue,
                }
            }
            if self.simple.index == self.simple.points {
                match self.advance() {
                    Ok(true) => continue,
                    // `from_glyf` already went through all this, so it can't fail
                    Ok(false) | Err(_) => return None,
                }
            }
            let (point, flag, last) = self.simple.read_point();
            let (point, on_curve) = (self.map.apply(point), flag & ON_CURVE != 0);
            is! { last, self.closing = true }
            if let Some(command) = self.point_step(point, on_curve) {
                return Some(command);
            }
        }
    }

    /* private */

    const fn empty(glyphs: Glyf<'a>, glyph: FontGlyphId) -> Self {
        let frame = Frame { records: &[], map: AffineMap2::IDENTITY };
        Self {
            glyphs,
            glyph,
            simple: Simple::EMPTY,
            map: AffineMap2::IDENTITY,
            frames: [frame; OtfOutline::MAX_DEPTH],
            depth: 0,
            components: 0,
            points: 0,
            first_on: None,
            first_off: None,
            last_off: None,
            closing: false,
        }
    }

    /// Starts on the glyph in `data`, which goes under `map`.
    ///
    /// A simple glyph gets ready to give its points, returning `true`.
    /// A compound one gets stacked, and a blank one gets skipped.
    const fn enter(&mut self, data: &'a [u8], map: AffineMap2<f32>) -> Result<bool, OtfError> {
        let bad = OtfError::BadGlyph(self.glyph);
        is! { data.is_empty(), return Ok(false) }
        let Some(contours) = u16_at(data, 0) else { return Err(bad) };

        // a negative count marks a compound glyph
        if contours.cast_signed() < 0 {
            is! { self.depth == OtfOutline::MAX_DEPTH || data.len() <= 10, return Err(bad) }
            let (_, records) = data.split_at(10);
            self.frames[self.depth] = Frame { records, map };
            self.depth += 1;
            Ok(false)
        } else {
            let Some(simple) = Simple::new(data, contours) else { return Err(bad) };
            self.points = self.points.saturating_add(simple.points);
            is! { self.points > MAX_POINTS, return Err(bad) }
            (self.simple, self.map) = (simple, map);
            Ok(true)
        }
    }

    /// Moves on to the next simple glyph among the components,
    /// returning `false` when there are none left.
    const fn advance(&mut self) -> Result<bool, OtfError> {
        let bad = OtfError::BadGlyph(self.glyph);
        while self.depth > 0 {
            let top = self.depth - 1;
            let Frame { records, map } = self.frames[top];
            if records.is_empty() {
                self.depth = top;
                continue;
            }
            let component = match Component::read(records) {
                Ok(component) => component,
                Err(ComponentError::Damaged) => return Err(bad),
                Err(ComponentError::PointMatching) => return Err(OtfError::Unsupported),
            };
            self.frames[top].records = component.rest;
            self.components += 1;
            is! { self.components > MAX_COMPONENTS, return Err(bad) }
            let Some(data) = self.glyphs.data(component.glyph) else { return Err(bad) };
            match self.enter(data, component.map.then(&map)) {
                Ok(true) => return Ok(true),
                Ok(false) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(false)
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

/* helpers */

const fn midpoint(a: Point2<f32>, b: Point2<f32>) -> Point2<f32> {
    let ([ax, ay], [bx, by]) = (a.coords, b.coords);
    Point2::new([(ax + bx) * 0.5, (ay + by) * 0.5])
}

/// Returns `value` rounded down, within the range of an `i16`.
const fn floor_i16(value: f32) -> i16 {
    let value = value.clamp(-32_767.0, 32_767.0);
    let truncated = value as i16;
    is![truncated as f32 > value, truncated - 1, truncated]
}
