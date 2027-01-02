use crate::{FontGlyphId, Otf, OtfError, OtfOutlineKind, OtfTag, PathCommand, Point2, whilst};
use PathCommand::{Close, CubicTo, LineTo, MoveTo};

/// The room for a test font.
const SIZE: usize = 1024;

/* charstring operators */

const VMOVETO: u8 = 4;
const RLINETO: u8 = 5;
const HLINETO: u8 = 6;
const VLINETO: u8 = 7;
const RRCURVETO: u8 = 8;
const CALLSUBR: u8 = 10;
const RETURN: u8 = 11;
const TWO_BYTES: u8 = 12;
const ENDCHAR: u8 = 14;
const HSTEMHM: u8 = 18;
const HINTMASK: u8 = 19;
const CNTRMASK: u8 = 20;
const RMOVETO: u8 = 21;
const HMOVETO: u8 = 22;
const RCURVELINE: u8 = 24;
const RLINECURVE: u8 = 25;
const VVCURVETO: u8 = 26;
const HHCURVETO: u8 = 27;
const CALLGSUBR: u8 = 29;
const VHCURVETO: u8 = 30;
const HVCURVETO: u8 = 31;

/// A small number, which takes one byte. Also the subroutine `value + 107`.
const fn n(value: i32) -> u8 {
    assert!(-107 <= value && value <= 107);
    (value + 139) as u8
}
const fn p(x: f32, y: f32) -> Point2<f32> {
    Point2::new([x, y])
}
const fn c(a: (f32, f32), b: (f32, f32), end: (f32, f32)) -> PathCommand<f32> {
    CubicTo(p(a.0, a.1), p(b.0, b.1), p(end.0, end.1))
}

/// A font being written.
struct Font {
    bytes: [u8; SIZE],
    len: usize,
}
impl Font {
    fn put(&mut self, bytes: &[u8]) {
        self.bytes[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
    }
    /// Writes an INDEX with two-byte offsets.
    fn index(&mut self, items: &[&[u8]]) {
        self.put(&(items.len() as u16).to_be_bytes());
        if items.is_empty() {
            return;
        }
        self.put(&[2]);
        let mut offset = 1_u16;
        self.put(&offset.to_be_bytes());
        for item in items {
            offset += item.len() as u16;
            self.put(&offset.to_be_bytes());
        }
        for item in items {
            self.put(item);
        }
    }
}

/// A number of a dictionary, always five bytes long.
fn long(value: usize) -> [u8; 5] {
    let [a, b, c, d] = (value as u32).to_be_bytes();
    [29, a, b, c, d]
}

/// Writes a private dictionary and its subroutines,
/// returning the size and offset of the former.
fn private(cff: &mut Font, subrs: &[&[u8]]) -> (usize, usize) {
    let at = cff.len;
    cff.put(&long(6)); // the subroutines come right after
    cff.put(&[19]);
    cff.index(subrs);
    (6, at)
}

/// Builds a `CFF ` table. With `select` it's CID-keyed, with two sets of subroutines.
fn table(glyphs: &[&[u8]], global: &[&[u8]], locals: [&[&[u8]]; 2], select: Option<&[u8]>) -> Font {
    let mut cff = Font { bytes: [0; SIZE], len: 0 };
    cff.put(&[1, 0, 4, 4]); // version, header size, offset size
    cff.index(&[b"T"]);
    // the top dictionary gets its offsets at the end
    let top = [0; 32];
    let top_len = if select.is_some() { 25 } else { 17 };
    cff.index(&[&top[..top_len]]);
    let top_at = cff.len - top_len;
    cff.index(&[]); // strings
    cff.index(global);
    let charstrings = cff.len;
    cff.index(glyphs);

    let mut dict = Font { bytes: [0; SIZE], len: 0 };
    if let Some(select) = select {
        let privates = [private(&mut cff, locals[0]), private(&mut cff, locals[1])];
        let mut fonts = [[0; 11]; 2];
        for (font, (size, offset)) in fonts.iter_mut().zip(privates) {
            font[..5].copy_from_slice(&long(size));
            font[5..10].copy_from_slice(&long(offset));
            font[10] = 18;
        }
        let array = cff.len;
        cff.index(&[&fonts[0], &fonts[1]]);
        let select_at = cff.len;
        cff.put(select);

        dict.put(&[n(0), n(0), n(0), 12, 30]); // registry, ordering, supplement
        dict.put(&long(charstrings));
        dict.put(&[17]);
        dict.put(&long(array));
        dict.put(&[12, 36]);
        dict.put(&long(select_at));
        dict.put(&[12, 37]);
    } else {
        let (size, offset) = private(&mut cff, locals[0]);
        dict.put(&long(charstrings));
        dict.put(&[17]);
        dict.put(&long(size));
        dict.put(&long(offset));
        dict.put(&[18]);
    }
    assert_eq!(dict.len, top_len);
    cff.bytes[top_at..top_at + top_len].copy_from_slice(&dict.bytes[..top_len]);
    cff
}

/// Builds a font around a `CFF ` table, for `glyphs` of them.
fn font_with(cff: &Font, glyphs: usize) -> [u8; SIZE * 2] {
    let mut font = [0; SIZE * 2];
    put(&mut font, 0, b"OTTO\0\x05");
    let (head, maxp, hhea, hmtx, table) = (92, 146, 152, 188, 192);
    let tables = [
        (b"CFF ", table, cff.len),
        (b"head", head, 54),
        (b"hhea", hhea, 36),
        (b"hmtx", hmtx, 4),
        (b"maxp", maxp, 6),
    ];
    whilst! { i in 0..5; {
        let (tag, offset, len) = tables[i];
        put(&mut font, 12 + i * 16, tag);
        put(&mut font, 12 + i * 16 + 8, &(offset as u32).to_be_bytes());
        put(&mut font, 12 + i * 16 + 12, &(len as u32).to_be_bytes());
    }}
    put(&mut font, hhea + 34, &[0, 1]); // one entry in `hmtx`
    put(&mut font, head + 12, &[0x5F, 0x0F, 0x3C, 0xF5]);
    put(&mut font, head + 18, &[3, 232]); // units per em
    put(&mut font, maxp + 4, &(glyphs as u16).to_be_bytes());
    put(&mut font, table, &cff.bytes[..cff.len]);
    font
}
fn put(font: &mut [u8], at: usize, bytes: &[u8]) {
    font[at..at + bytes.len()].copy_from_slice(bytes);
}

fn font_of(glyphs: &[&[u8]], global: &[&[u8]], local: &[&[u8]]) -> [u8; SIZE * 2] {
    font_with(&table(glyphs, global, [local, &[]], None), glyphs.len())
}

/// Checks the commands of a glyph.
#[track_caller]
fn check_glyph(font: &Otf, glyph: u16, expected: &[PathCommand<f32>]) {
    let mut outline = font.outline(FontGlyphId::new(glyph)).unwrap();
    for (i, expected) in expected.iter().enumerate() {
        assert_eq!(outline.next().as_ref(), Some(expected), "command {i}");
    }
    assert_eq!(outline.next(), None);
}
/// Checks the commands of a lone glyph.
#[track_caller]
fn check(glyph: &[u8], expected: &[PathCommand<f32>]) {
    let font = font_of(&[glyph], &[], &[]);
    check_glyph(&Otf::parse(&font).unwrap(), 0, expected);
}
/// Returns the error of a lone glyph, with its subroutines.
fn error(glyph: &[u8], local: &[&[u8]]) -> OtfError {
    let font = font_of(&[glyph], &[], local);
    Otf::parse(&font).unwrap().outline(FontGlyphId::new(0)).unwrap_err()
}

#[test]
fn lines() {
    #[rustfmt::skip]
    let glyph = [
        n(10), n(20), RMOVETO,
        n(30), n(40), n(-5), n(0), RLINETO,
        n(1), n(2), n(3), HLINETO,  // along x, y, x
        n(5), VMOVETO,
        n(5), VLINETO,
        ENDCHAR,
    ];
    let font = font_of(&[&glyph], &[], &[]);
    let font = Otf::parse(&font).unwrap();
    assert_eq!(font.outline_kind(), OtfOutlineKind::Cff);
    assert_eq!(font.glyph_data(FontGlyphId::new(0)), Some(&glyph[..]));
    #[rustfmt::skip]
    check_glyph(&font, 0, &[
        MoveTo(p(10.0, 20.0)),
        LineTo(p(40.0, 60.0)), LineTo(p(35.0, 60.0)),
        LineTo(p(36.0, 60.0)), LineTo(p(36.0, 62.0)), LineTo(p(39.0, 62.0)),
        Close,
        MoveTo(p(39.0, 67.0)), LineTo(p(39.0, 72.0)),
        Close,
    ]);
    let [low, high] = font.outline(FontGlyphId::new(0)).unwrap().bounds();
    assert_eq!((low.coords, high.coords), ([10, 20], [40, 72]));
}
#[test]
fn curves() {
    #[rustfmt::skip]
    check(
        &[
            n(0), HMOVETO,
            n(1), n(2), n(3), n(4), n(5), n(6), RRCURVETO,
            n(1), n(2), n(3), n(4), n(5), VVCURVETO,  // the first one also moves along x
            n(2), n(3), n(4), n(5), HHCURVETO,
            n(1), n(2), n(3), n(4), n(5), HVCURVETO,  // the last one also moves along x
            n(1), n(2), n(3), n(4), VHCURVETO,
            ENDCHAR,
        ],
        &[
            MoveTo(p(0.0, 0.0)),
            c((1.0, 2.0), (4.0, 6.0), (9.0, 12.0)),
            c((10.0, 14.0), (13.0, 18.0), (13.0, 23.0)),
            c((15.0, 23.0), (18.0, 27.0), (23.0, 27.0)),
            c((24.0, 27.0), (26.0, 30.0), (31.0, 34.0)),
            c((31.0, 35.0), (33.0, 38.0), (37.0, 38.0)),
            Close,
        ],
    );
    // they take turns
    #[rustfmt::skip]
    check(
        &[n(0), HMOVETO, n(1), n(2), n(3), n(4), n(5), n(6), n(7), n(8), HVCURVETO, ENDCHAR],
        &[
            MoveTo(p(0.0, 0.0)),
            c((1.0, 0.0), (3.0, 3.0), (3.0, 7.0)),
            c((3.0, 12.0), (9.0, 19.0), (17.0, 19.0)),
            Close,
        ],
    );
}
#[test]
fn curves_with_lines() {
    #[rustfmt::skip]
    check(
        &[
            n(0), HMOVETO,
            n(1), n(2), n(3), n(4), n(5), n(6), n(7), n(8), RCURVELINE,
            n(7), n(8), n(1), n(2), n(3), n(4), n(5), n(6), RLINECURVE,
            ENDCHAR,
        ],
        &[
            MoveTo(p(0.0, 0.0)),
            c((1.0, 2.0), (4.0, 6.0), (9.0, 12.0)),
            LineTo(p(16.0, 20.0)),
            LineTo(p(23.0, 28.0)),
            c((24.0, 30.0), (27.0, 34.0), (32.0, 40.0)),
            Close,
        ],
    );
}
#[test]
fn flex() {
    const FLEX: u8 = 35;
    const HFLEX: u8 = 34;
    const HFLEX1: u8 = 36;
    const FLEX1: u8 = 37;
    #[rustfmt::skip]
    check(
        &[
            n(0), HMOVETO,
            n(1), n(1), n(1), n(1), n(1), n(0), n(1), n(0), n(1), n(-1), n(1), n(-1), n(50),
            TWO_BYTES, FLEX,
            n(1), n(2), n(3), n(4), n(5), n(6), n(7), TWO_BYTES, HFLEX,
            ENDCHAR,
        ],
        &[
            MoveTo(p(0.0, 0.0)),
            c((1.0, 1.0), (2.0, 2.0), (3.0, 2.0)),
            c((4.0, 2.0), (5.0, 1.0), (6.0, 0.0)),
            c((7.0, 0.0), (9.0, 3.0), (13.0, 3.0)),
            c((18.0, 3.0), (24.0, 0.0), (31.0, 0.0)),
            Close,
        ],
    );
    #[rustfmt::skip]
    check(
        &[
            n(0), HMOVETO,
            n(1), n(2), n(3), n(4), n(5), n(6), n(7), n(8), n(9), TWO_BYTES, HFLEX1,
            // mostly horizontal, so the last operand is along x
            n(10), n(1), n(10), n(1), n(10), n(0), n(10), n(-1), n(10), n(1), n(7),
            TWO_BYTES, FLEX1,
            // and mostly vertical, so it's along y
            n(1), n(10), n(1), n(10), n(0), n(10), n(-1), n(10), n(1), n(10), n(7),
            TWO_BYTES, FLEX1,
            ENDCHAR,
        ],
        &[
            MoveTo(p(0.0, 0.0)),
            c((1.0, 2.0), (4.0, 6.0), (9.0, 6.0)),
            c((15.0, 6.0), (22.0, 14.0), (31.0, 0.0)),
            c((41.0, 1.0), (51.0, 2.0), (61.0, 2.0)),
            c((71.0, 1.0), (81.0, 2.0), (88.0, 0.0)),
            c((89.0, 10.0), (90.0, 20.0), (90.0, 30.0)),
            c((89.0, 40.0), (90.0, 50.0), (88.0, 57.0)),
            Close,
        ],
    );
}
#[test]
fn every_kind_of_number() {
    #[rustfmt::skip]
    let glyph = [
        247, 0, 251, 0, RMOVETO,                   // 108, -108
        28, 0x03, 0xE8, 255, 0, 1, 0x80, 0, RLINETO, // 1000, 1.5
        250, 255, 254, 255, RLINETO,               // 1131, -1131
        ENDCHAR,
    ];
    let font = font_of(&[&glyph], &[], &[]);
    let font = Otf::parse(&font).unwrap();
    #[rustfmt::skip]
    check_glyph(&font, 0, &[
        MoveTo(p(108.0, -108.0)),
        LineTo(p(1108.0, -106.5)), LineTo(p(2239.0, -1237.5)),
        Close,
    ]);
    // rounded outwards
    let [low, high] = font.outline(FontGlyphId::new(0)).unwrap().bounds();
    assert_eq!((low.coords, high.coords), ([108, -1238], [2239, -106]));
}
#[test]
fn widths_and_hints() {
    // one stem after the width, and two more before the first mask
    #[rustfmt::skip]
    check(
        &[
            n(50), n(1), n(2), HSTEMHM,
            n(3), n(4), n(5), n(6), HINTMASK, 0xFF,
            n(1), n(1), RMOVETO,
            CNTRMASK, 0xFF,
            n(9), n(0), RLINETO,
            ENDCHAR,
        ],
        &[MoveTo(p(1.0, 1.0)), LineTo(p(10.0, 1.0)), Close],
    );
    // nine stems take two bytes
    let mut glyph = [n(1); 26];
    glyph[18..].copy_from_slice(&[HINTMASK, 0xFF, 0x80, n(2), n(3), RMOVETO, ENDCHAR, 0]);
    check(&glyph[..25], &[MoveTo(p(2.0, 3.0)), Close]);
    // blank ones, without and with a width
    check(&[ENDCHAR], &[]);
    check(&[n(50), ENDCHAR], &[]);
    // a width before the first move
    check(&[n(50), n(2), n(3), RMOVETO, ENDCHAR], &[MoveTo(p(2.0, 3.0)), Close]);
}
#[test]
fn subroutines() {
    let global: &[&[u8]] = &[&[n(5), n(0), RLINETO, RETURN]];
    #[rustfmt::skip]
    let local: &[&[u8]] = &[
        &[n(-107), CALLGSUBR, n(0), n(5), RLINETO, RETURN],
        // takes its operands from the caller, and ends the glyph
        &[RLINETO, ENDCHAR],
    ];
    let glyph = [n(0), n(0), RMOVETO, n(-107), CALLSUBR, n(1), n(1), n(-106), CALLSUBR];
    let font = font_of(&[&glyph], global, local);
    let font = Otf::parse(&font).unwrap();
    #[rustfmt::skip]
    check_glyph(&font, 0, &[
        MoveTo(p(0.0, 0.0)),
        LineTo(p(5.0, 0.0)), LineTo(p(5.0, 5.0)), LineTo(p(6.0, 6.0)),
        Close,
    ]);
}
#[test]
fn cid_keyed() {
    let glyph: &[u8] = &[n(0), n(0), RMOVETO, n(-107), CALLSUBR, ENDCHAR];
    let first: &[&[u8]] = &[&[n(1), n(0), RLINETO, RETURN]];
    let second: &[&[u8]] = &[&[n(0), n(1), RLINETO, RETURN]];
    // one byte for each glyph, or ranges of them
    let by_glyph: &[u8] = &[0, 0, 1];
    let by_range: &[u8] = &[3, 0, 2, 0, 0, 0, 0, 1, 1, 0, 2];
    for select in [by_glyph, by_range] {
        let cff = table(&[glyph, glyph], &[], [first, second], Some(select));
        let font = font_with(&cff, 2);
        let font = Otf::parse(&font).unwrap();
        check_glyph(&font, 0, &[MoveTo(p(0.0, 0.0)), LineTo(p(1.0, 0.0)), Close]);
        check_glyph(&font, 1, &[MoveTo(p(0.0, 0.0)), LineTo(p(0.0, 1.0)), Close]);
    }
    // a glyph without a font dictionary, or with one that's not there
    for select in [&[3, 0, 1, 0, 1, 0, 0, 2][..], &[0, 2, 0]] {
        let cff = table(&[glyph], &[], [first, second], Some(select));
        let font = font_with(&cff, 1);
        let font = Otf::parse(&font).unwrap();
        let id = FontGlyphId::new(0);
        assert_eq!(font.outline(id).unwrap_err(), OtfError::BadGlyph(id));
    }
}
#[test]
fn damaged_glyphs() {
    let bad = OtfError::BadGlyph(FontGlyphId::new(0));
    #[rustfmt::skip]
    let glyphs: [&[u8]; 9] = [
        &[],
        &[n(0), n(0), RMOVETO],                          // never ends
        &[28, 0],                                        // half a number
        &[n(1), n(1), RLINETO, ENDCHAR],                 // a line from nowhere
        &[n(0), HMOVETO, n(1), n(1), RRCURVETO, ENDCHAR], // too few operands
        &[RMOVETO, ENDCHAR],
        &[RETURN],                                       // there's nowhere to go back
        &[2, ENDCHAR],                                   // reserved
        &[n(0); 49],                                     // too many operands
    ];
    for glyph in glyphs {
        assert_eq!(error(glyph, &[]), bad, "{glyph:?}");
    }
    let call = &[n(-107), CALLSUBR, ENDCHAR];
    assert_eq!(error(call, &[]), bad); // there's no such subroutine
    assert_eq!(error(call, &[&[n(-107), CALLSUBR]]), bad); // it calls itself
}
#[test]
fn multiplying_calls() {
    // each subroutine calls the next one five times: almost ten million calls
    let mut bodies = [[RETURN; 16]; 10];
    for (i, body) in bodies.iter_mut().take(9).enumerate() {
        for call in body.as_chunks_mut::<2>().0.iter_mut().take(5) {
            call.copy_from_slice(&[n(i as i32 + 1 - 107), CALLSUBR]);
        }
    }
    let local = bodies.each_ref().map(|body| &body[..]);
    let bad = OtfError::BadGlyph(FontGlyphId::new(0));
    assert_eq!(error(&[n(-107), CALLSUBR, ENDCHAR], &local), bad);
}
#[test]
fn unsupported_glyphs() {
    // an addition, and an accented letter composed out of two others
    assert_eq!(error(&[n(1), n(2), TWO_BYTES, 10, ENDCHAR], &[]), OtfError::Unsupported);
    assert_eq!(error(&[n(0), n(0), n(65), n(96), ENDCHAR], &[]), OtfError::Unsupported);
}
#[test]
fn damaged_tables() {
    let cff = table(&[&[ENDCHAR]], &[], [&[], &[]], None);
    let bad = OtfError::BadTable(OtfTag::CFF);
    // one glyph more than there are charstrings
    assert_eq!(Otf::parse(&font_with(&cff, 2)).unwrap_err(), bad);

    let broken = |at: usize, bytes: &[u8]| {
        let mut font = font_with(&cff, 1);
        put(&mut font, 192 + at, bytes);
        Otf::parse(&font).unwrap_err()
    };
    assert_eq!(broken(0, &[2]), OtfError::Unsupported); // version
    assert_eq!(broken(4, &[0xFF, 0xFF]), bad); // names
    assert_eq!(broken(6, &[5]), bad); // offset size

    // `CFF2` outlines are another matter
    let mut font = font_with(&cff, 1);
    put(&mut font, 12, b"CFF2");
    assert_eq!(Otf::parse(&font).unwrap_err(), OtfError::Unsupported);
}
