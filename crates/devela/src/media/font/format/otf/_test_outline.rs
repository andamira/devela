use crate::{FontGlyphId, Otf, OtfError, OtfOutline, PathCommand, Point2, whilst};
use PathCommand::{Close, LineTo, MoveTo, QuadTo};

/// The glyph under test comes first.
const ID: FontGlyphId = FontGlyphId::new(0);

/// The room for a test font.
const SIZE: usize = 1024;

const fn p(x: f32, y: f32) -> Point2<f32> {
    Point2::new([x, y])
}
const fn put(font: &mut [u8], at: usize, bytes: &[u8]) {
    let (_, rest) = font.split_at_mut(at);
    let (target, _) = rest.split_at_mut(bytes.len());
    target.copy_from_slice(bytes);
}
const fn put32(font: &mut [u8], at: usize, value: usize) {
    put(font, at, &(value as u32).to_be_bytes());
}
/// Builds a font that holds `glyphs`, with nothing else it can do without.
const fn font_of(glyphs: &[&[u8]]) -> [u8; SIZE] {
    let mut font = [0; SIZE];
    put(&mut font, 0, &[0, 1, 0, 0, 0, 6]);
    let (head, maxp, hhea, hmtx, loca) = (108, 162, 168, 204, 208);
    let glyf = loca + (glyphs.len() + 1) * 4;
    let mut end = 0;
    whilst! { i in 0..glyphs.len(); {
        put(&mut font, glyf + end, glyphs[i]);
        end += glyphs[i].len();
        put32(&mut font, loca + (i + 1) * 4, end);
    }}
    let tables = [
        (b"head", head, 54),
        (b"maxp", maxp, 6),
        (b"hhea", hhea, 36),
        (b"hmtx", hmtx, 4),
        (b"loca", loca, glyf - loca),
        (b"glyf", glyf, end),
    ];
    whilst! { i in 0..6; {
        let (tag, offset, len) = tables[i];
        put(&mut font, 12 + i * 16, tag);
        put32(&mut font, 12 + i * 16 + 8, offset);
        put32(&mut font, 12 + i * 16 + 12, len);
    }}
    put(&mut font, hhea + 34, &[0, 1]); // one entry in `hmtx`
    put(&mut font, head + 12, &[0x5F, 0x0F, 0x3C, 0xF5]);
    put(&mut font, head + 18, &[3, 232]); // units per em
    put(&mut font, head + 50, &[0, 1]); // long offsets
    put(&mut font, maxp + 4, &[0, glyphs.len() as u8]);
    font
}
/// Decodes the first of `glyphs` into `out`, returning how many commands it has.
const fn decode(glyphs: &[&[u8]], out: &mut [PathCommand<f32>]) -> usize {
    let font = font_of(glyphs);
    let Ok(font) = Otf::parse(&font) else { panic!("bad font") };
    let Ok(mut outline) = font.outline(ID) else { panic!("bad glyph") };
    let mut len = 0;
    while let Some(command) = outline.next() {
        out[len] = command;
        len += 1;
    }
    len
}
fn check(glyphs: &[&[u8]], expected: &[PathCommand<f32>]) {
    let mut out = [Close; 64];
    let len = decode(glyphs, &mut out);
    assert_eq!(&out[..len], expected);
}
fn error(glyphs: &[&[u8]]) -> OtfError {
    let font = font_of(glyphs);
    let font = Otf::parse(&font).unwrap();
    font.outline(ID).unwrap_err()
}

/// A figure of four points, with every kind of coordinate:
/// unchanged, long, and short.
#[rustfmt::skip]
const SQUARE: &[u8] = &[
    0, 1,  0, 0,  0, 0,  1, 44,  1, 44, // one contour, and its bounds
    0, 3,  0, 2, 0xAA, 0xAA,            // last point, two bytes of instructions
    0x31, 0x21, 0x11, 0x07,             // flags
    1, 44,  200,                        // x: same, +300, same, -200
    1, 44,  200,                        // y: same, same, +300, -200
];

#[test]
fn every_kind_of_coordinate() {
    check(
        &[SQUARE],
        &[
            MoveTo(p(0.0, 0.0)),
            LineTo(p(300.0, 0.0)),
            LineTo(p(300.0, 300.0)),
            LineTo(p(100.0, 100.0)),
            Close,
        ],
    );
}
#[test]
fn bounds_and_instructions() {
    let font = font_of(&[SQUARE]);
    let outline = Otf::parse(&font).unwrap().outline(ID).unwrap();
    let [low, high] = outline.bounds();
    assert_eq!((low.coords, high.coords), ([0, 0], [300, 300]));
    assert_eq!(outline.count(), 5);
}
/// Builds a one-contour glyph from points with long coordinates.
fn contour<const N: usize>(points: [(i16, i16, bool); N], out: &mut [u8; 128]) -> &[u8] {
    *out = [0; 128];
    out[1] = 1;
    out[11] = N as u8 - 1;
    let mut at = 14;
    for (_, _, on) in points {
        out[at] = on as u8;
        at += 1;
    }
    let (mut x, mut y) = (0, 0);
    for (next, _, _) in points {
        out[at..at + 2].copy_from_slice(&(next - x).to_be_bytes());
        (x, at) = (next, at + 2);
    }
    for (_, next, _) in points {
        out[at..at + 2].copy_from_slice(&(next - y).to_be_bytes());
        (y, at) = (next, at + 2);
    }
    &out[..at]
}
const ON: bool = true;
const OFF: bool = false;

#[test]
fn curves_and_implied_points() {
    let mut buf = [0; 128];
    // two control points in a row, and a curve back to the start
    check(
        &[contour([(0, 0, ON), (2, 4, OFF), (6, 4, OFF), (8, 0, ON), (4, -2, OFF)], &mut buf)],
        &[
            MoveTo(p(0.0, 0.0)),
            QuadTo(p(2.0, 4.0), p(4.0, 4.0)),
            QuadTo(p(6.0, 4.0), p(8.0, 0.0)),
            QuadTo(p(4.0, -2.0), p(0.0, 0.0)),
            Close,
        ],
    );
}
#[test]
fn starting_with_a_control_point() {
    let mut buf = [0; 128];
    check(
        &[contour([(0, 4, OFF), (4, 0, ON), (8, 4, ON)], &mut buf)],
        &[MoveTo(p(4.0, 0.0)), LineTo(p(8.0, 4.0)), QuadTo(p(0.0, 4.0), p(4.0, 0.0)), Close],
    );
    // the last point is a control point too
    check(
        &[contour([(0, 4, OFF), (4, 0, ON), (8, 4, OFF)], &mut buf)],
        &[
            MoveTo(p(4.0, 0.0)),
            QuadTo(p(8.0, 4.0), p(4.0, 4.0)),
            QuadTo(p(0.0, 4.0), p(4.0, 0.0)),
            Close,
        ],
    );
}
#[test]
fn only_control_points() {
    let mut buf = [0; 128];
    check(
        &[contour([(0, 0, OFF), (8, 0, OFF), (8, 8, OFF), (0, 8, OFF)], &mut buf)],
        &[
            MoveTo(p(4.0, 0.0)),
            QuadTo(p(8.0, 0.0), p(8.0, 4.0)),
            QuadTo(p(8.0, 8.0), p(4.0, 8.0)),
            QuadTo(p(0.0, 8.0), p(0.0, 4.0)),
            QuadTo(p(0.0, 0.0), p(4.0, 0.0)),
            Close,
        ],
    );
}
#[test]
fn single_points() {
    let mut buf = [0; 128];
    check(&[contour([(5, 5, ON)], &mut buf)], &[MoveTo(p(5.0, 5.0)), Close]);
    check(&[contour([(5, 5, OFF)], &mut buf)], &[]);
}
#[test]
fn several_contours_and_repeated_flags() {
    #[rustfmt::skip]
    let data = [
        0, 3,  0, 0,  0, 0,  0, 9,  0, 9,
        0, 0,  0, 1,  0, 3,  0, 0,     // contours of 1, 1 and 2 points
        0x3F, 3,                       // 4 points: short, positive x and y
        1, 2, 3, 4,  1, 1, 1, 1,
    ];
    check(
        &[&data],
        &[
            MoveTo(p(1.0, 1.0)),
            Close,
            MoveTo(p(3.0, 2.0)),
            Close,
            MoveTo(p(6.0, 3.0)),
            LineTo(p(10.0, 4.0)),
            Close,
        ],
    );
}
#[test]
fn blank_glyphs() {
    check(&[&[]], &[]);
    check(&[&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0]], &[]);
}
#[test]
fn damaged_glyphs() {
    let bad = OtfError::BadGlyph(ID);
    // any cut of a glyph leaves something missing
    for len in 1..SQUARE.len() {
        assert_eq!(error(&[&SQUARE[..len]]), bad, "{len}");
    }
    let broken = |at: usize, value: u8| {
        let mut data = [0; 26];
        data.copy_from_slice(SQUARE);
        data[at] = value;
        error(&[&data])
    };
    assert_eq!(broken(13, 255), bad); // instructions past the end
    assert_eq!(broken(16, 0x31 | 0x08), bad); // repeats past the last point
    // contour ends must grow
    assert_eq!(error(&[&[0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0x31, 0x31]]), bad);
}
#[test]
fn decodes_at_compile_time() {
    const LEN: usize = decode(&[SQUARE], &mut [Close; 8]);
    assert_eq!(LEN, 5);
}

/* compound glyphs */

const WORDS: u16 = 0x0001;
const OFFSETS: u16 = 0x0002;
const SCALE: u16 = 0x0008;
const MORE: u16 = 0x0020;
const XY_SCALE: u16 = 0x0040;
const MATRIX: u16 = 0x0080;
const SCALED_OFFSET: u16 = 0x0800;

/// The values `1`, `0.5` and `-1`, with 14 fractional bits.
const ONE: i16 = 0x4000;
const HALF: i16 = 0x2000;
const MINUS_ONE: i16 = -0x4000;

/// A segment from `(0, 0)` to `(8, 4)`.
#[rustfmt::skip]
const LINE: &[u8] = &[
    0, 1,  0, 0,  0, 0,  0, 8,  0, 4,
    0, 1,  0, 0,
    0x31, 0x37,  8,  4,
];

/// A component: its flags, glyph, offset and scale values.
type Part<'a> = (u16, u16, [i16; 2], &'a [i16]);

/// Builds a compound glyph from `parts`.
fn compound<'a>(parts: &[Part], out: &'a mut [u8; 512]) -> &'a [u8] {
    *out = [0; 512];
    put(out, 0, &[0xFF, 0xFF]);
    let mut at = 10;
    for (i, &(flags, glyph, offset, scale)) in parts.iter().enumerate() {
        let flags = flags | if i + 1 < parts.len() { MORE } else { 0 };
        put(out, at, &flags.to_be_bytes());
        put(out, at + 2, &glyph.to_be_bytes());
        at += 4;
        for value in offset {
            if flags & WORDS != 0 {
                put(out, at, &value.to_be_bytes());
                at += 2;
            } else {
                out[at] = (value as i8).cast_unsigned();
                at += 1;
            }
        }
        for value in scale {
            put(out, at, &value.to_be_bytes());
            at += 2;
        }
    }
    &out[..at]
}
/// The commands of a segment between two points.
const fn segment(from: Point2<f32>, to: Point2<f32>) -> [PathCommand<f32>; 3] {
    [MoveTo(from), LineTo(to), Close]
}

#[test]
fn placed_components() {
    let mut buf = [0; 512];
    let parts = [
        (OFFSETS | WORDS, 1, [300, -200], &[][..]), // offsets of two bytes
        (OFFSETS, 1, [-1, 2], &[]),                 // and of one
    ];
    let expected =
        [segment(p(300.0, -200.0), p(308.0, -196.0)), segment(p(-1.0, 2.0), p(7.0, 6.0))];
    check(&[compound(&parts, &mut buf), LINE], expected.as_flattened());
}
#[test]
fn scaled_components() {
    let mut buf = [0; 512];
    let parts = [
        (OFFSETS | SCALE, 1, [10, 20], &[HALF][..]),
        (OFFSETS | XY_SCALE, 1, [10, 20], &[MINUS_ONE, HALF]),
        // a quarter turn, stored as the images of each axis
        (OFFSETS | MATRIX, 1, [10, 20], &[0, ONE, MINUS_ONE, 0]),
        (OFFSETS | SCALE | SCALED_OFFSET, 1, [10, 20], &[HALF]),
    ];
    let expected = [
        segment(p(10.0, 20.0), p(14.0, 22.0)),
        segment(p(10.0, 20.0), p(2.0, 22.0)),
        segment(p(10.0, 20.0), p(6.0, 28.0)),
        segment(p(5.0, 10.0), p(9.0, 12.0)),
    ];
    check(&[compound(&parts, &mut buf), LINE], expected.as_flattened());
}
#[test]
fn nested_components() {
    let (mut outer, mut inner) = ([0; 512], [0; 512]);
    let outer = compound(&[(OFFSETS | SCALE, 1, [100, 0], &[HALF])], &mut outer);
    let parts = [(OFFSETS, 3, [0, 0], &[][..]), (OFFSETS, 2, [10, 20], &[])];
    let inner = compound(&parts, &mut inner);
    // the last glyph is blank, so its place gets skipped
    check(&[outer, inner, LINE, &[]], &segment(p(105.0, 10.0), p(109.0, 12.0)));
}
/// Whether a glyph can be read through `links` compound ones, down to a segment.
const fn nests(links: usize) -> bool {
    let mut data = [[0; 16]; 10];
    whilst! { i in 0..links; {
        // each glyph draws the next one
        put(&mut data[i], 0, &[0xFF, 0xFF]);
        put(&mut data[i], 10, &[0, OFFSETS as u8, 0, i as u8 + 1, 0, 0]);
    }}
    let mut glyphs: [&[u8]; 10] = [LINE; 10];
    whilst! { i in 0..links; { glyphs[i] = &data[i]; }}
    let font = font_of(&glyphs);
    let Ok(font) = Otf::parse(&font) else { panic!("bad font") };
    font.outline(ID).is_ok()
}
#[test]
fn nesting_limit() {
    assert!(nests(OtfOutline::MAX_DEPTH));
    assert!(!nests(OtfOutline::MAX_DEPTH + 1));
}
#[test]
fn damaged_compound_glyphs() {
    let bad = OtfError::BadGlyph(ID);
    let mut buf = [0; 512];
    // one that contains itself, and one with a part that the font lacks
    assert_eq!(error(&[compound(&[(OFFSETS, 0, [0, 0], &[])], &mut buf)]), bad);
    assert_eq!(error(&[compound(&[(OFFSETS, 9, [0, 0], &[])], &mut buf)]), bad);
    // a damaged part
    assert_eq!(error(&[compound(&[(OFFSETS, 1, [0, 0], &[])], &mut buf), &[0, 1]]), bad);
    // any cut of the records, and a promised one that doesn't come
    let parts = [(OFFSETS | MATRIX | WORDS, 1, [0, 0], &[ONE, 0, 0, ONE][..])];
    let glyph = compound(&parts, &mut buf);
    for len in 1..glyph.len() {
        assert_eq!(error(&[&glyph[..len], LINE]), bad, "{len}");
    }
    assert_eq!(error(&[compound(&[(OFFSETS | MORE, 1, [0, 0], &[])], &mut buf), LINE]), bad);
    // too many parts, even if they draw nothing: 33 times 33
    let (mut outer, mut inner) = ([0; 512], [0; 512]);
    let outer = compound(&[(OFFSETS, 1, [0, 0], &[][..]); 33], &mut outer);
    let inner = compound(&[(OFFSETS, 2, [0, 0], &[][..]); 33], &mut inner);
    assert_eq!(error(&[outer, inner, &[]]), bad);
}
#[test]
fn matched_points_are_not_read() {
    let mut buf = [0; 512];
    let glyph = compound(&[(0, 1, [0, 0], &[])], &mut buf);
    assert_eq!(error(&[glyph, LINE]), OtfError::Unsupported);
}
#[test]
fn compound_glyphs_at_compile_time() {
    const LEN: usize = {
        let glyph = [0xFF, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0, 0, OFFSETS as u8, 0, 1, 5, 5];
        decode(&[&glyph, LINE], &mut [Close; 8])
    };
    assert_eq!(LEN, 3);
}
