use crate::{FontGlyphId, OtfError, OtfOutline, PathCommand, Point2};
use PathCommand::{Close, LineTo, MoveTo, QuadTo};

const ID: FontGlyphId = FontGlyphId::new(7);

const fn p(x: f32, y: f32) -> Point2<f32> {
    Point2::new([x, y])
}
/// Decodes `data` into `out`, returning how many commands it has.
const fn decode(data: &[u8], out: &mut [PathCommand<f32>]) -> usize {
    let Ok(mut outline) = OtfOutline::new(data, ID) else { panic!("bad glyph") };
    let mut len = 0;
    while let Some(command) = outline.next() {
        out[len] = command;
        len += 1;
    }
    len
}
fn check(data: &[u8], expected: &[PathCommand<f32>]) {
    let mut out = [Close; 32];
    let len = decode(data, &mut out);
    assert_eq!(&out[..len], expected);
}
fn error(data: &[u8]) -> OtfError {
    OtfOutline::new(data, ID).unwrap_err()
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
        SQUARE,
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
    let outline = OtfOutline::new(SQUARE, ID).unwrap();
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
        contour([(0, 0, ON), (2, 4, OFF), (6, 4, OFF), (8, 0, ON), (4, -2, OFF)], &mut buf),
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
        contour([(0, 4, OFF), (4, 0, ON), (8, 4, ON)], &mut buf),
        &[MoveTo(p(4.0, 0.0)), LineTo(p(8.0, 4.0)), QuadTo(p(0.0, 4.0), p(4.0, 0.0)), Close],
    );
    // the last point is a control point too
    check(
        contour([(0, 4, OFF), (4, 0, ON), (8, 4, OFF)], &mut buf),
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
        contour([(0, 0, OFF), (8, 0, OFF), (8, 8, OFF), (0, 8, OFF)], &mut buf),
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
    check(contour([(5, 5, ON)], &mut buf), &[MoveTo(p(5.0, 5.0)), Close]);
    check(contour([(5, 5, OFF)], &mut buf), &[]);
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
        &data,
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
    check(&[], &[]);
    check(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[]);
}
#[test]
fn compound_glyphs_are_not_read_yet() {
    assert_eq!(error(&[0xFF, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0]), OtfError::Unsupported);
}
#[test]
fn damaged_glyphs() {
    let bad = OtfError::BadGlyph(ID);
    // any cut of a glyph leaves something missing
    for len in 1..SQUARE.len() {
        assert_eq!(error(&SQUARE[..len]), bad, "{len}");
    }
    let broken = |at: usize, value: u8| {
        let mut data = [0; 26];
        data.copy_from_slice(SQUARE);
        data[at] = value;
        error(&data)
    };
    assert_eq!(broken(13, 255), bad); // instructions past the end
    assert_eq!(broken(16, 0x31 | 0x08), bad); // repeats past the last point
    // contour ends must grow
    assert_eq!(error(&[0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0x31, 0x31]), bad);
}
#[test]
fn decodes_at_compile_time() {
    const LEN: usize = decode(SQUARE, &mut [Close; 8]);
    assert_eq!(LEN, 5);
}
