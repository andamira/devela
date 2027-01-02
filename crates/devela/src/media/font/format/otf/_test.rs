use crate::{FontGlyphId, Otf, OtfCollection, OtfError, OtfTag, whilst};

/// The length of the test font.
const LEN: usize = 308;
/// Where each of its tables starts.
const HEAD: usize = 124;
const MAXP: usize = 178;
const LOCA: usize = 184;
const CMAP: usize = 192;
const HHEA: usize = 250;
const HMTX: usize = 286;
const GLYF: usize = 296;
/// Where the format 4 subtable starts.
const SEGMENTS: usize = CMAP + 12;

/// A tiny font made for these tests: three glyphs, the second one blank.
/// The glyph data is filler: outlines get tested on their own.
///
/// It maps `A` and `B` by a delta, and `a`, `b` and `c` through the glyph array,
/// `b` to nothing and `c` to a glyph it doesn't have.
const FONT: [u8; LEN] = {
    let mut font = [0; LEN];
    put(&mut font, 0, &[0, 1, 0, 0, 0, 7]);
    record(&mut font, 0, *b"cmap", CMAP, 58);
    record(&mut font, 1, *b"glyf", GLYF, 12);
    record(&mut font, 2, *b"head", HEAD, 54);
    record(&mut font, 3, *b"hhea", HHEA, 36);
    record(&mut font, 4, *b"hmtx", HMTX, 10);
    record(&mut font, 5, *b"loca", LOCA, 8);
    record(&mut font, 6, *b"maxp", MAXP, 6);

    // ascender, descender, line gap, and two glyphs with a full entry
    put16s(&mut font, HHEA + 4, &[800, (-200_i16).cast_unsigned(), 90]);
    put16(&mut font, HHEA + 34, 2);
    // two advances with their bearings, and the bearing of the third glyph
    put16s(&mut font, HMTX, &[500, 10, 600, (-20_i16).cast_unsigned(), 30]);

    // one subtable, for Windows Unicode, in format 4 with 3 segments
    put16s(&mut font, CMAP, &[0, 1, 3, 1, 0, 12]);
    put16s(&mut font, SEGMENTS, &[4, 46, 0, 6, 4, 1, 2]);
    put16s(&mut font, SEGMENTS + 14, &[0x42, 0x63, 0xFFFF, 0]); // ends, padding
    put16s(&mut font, SEGMENTS + 22, &[0x41, 0x61, 0xFFFF]); // starts
    put16s(&mut font, SEGMENTS + 28, &[1_u16.wrapping_sub(0x41), 0, 1]); // deltas
    put16s(&mut font, SEGMENTS + 34, &[0, 4, 0]); // range offsets
    put16s(&mut font, SEGMENTS + 40, &[2, 0, 9]); // glyph array

    put(&mut font, HEAD + 12, &[0x5F, 0x0F, 0x3C, 0xF5]);
    put16(&mut font, HEAD + 18, 1000); // units per em
    put16(&mut font, HEAD + 36, (-50_i16).cast_unsigned());
    put16(&mut font, HEAD + 38, (-200_i16).cast_unsigned());
    put16(&mut font, HEAD + 40, 900);
    put16(&mut font, HEAD + 42, 800);

    put(&mut font, MAXP, &[0, 1, 0, 0, 0, 3]);
    put(&mut font, LOCA, &[0, 0, 0, 4, 0, 4, 0, 6]); // halved offsets
    put(&mut font, GLYF, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
    font
};

const fn put(font: &mut [u8], at: usize, bytes: &[u8]) {
    let (_, rest) = font.split_at_mut(at);
    let (target, _) = rest.split_at_mut(bytes.len());
    target.copy_from_slice(bytes);
}
const fn put16(font: &mut [u8], at: usize, value: u16) {
    put(font, at, &value.to_be_bytes());
}
const fn put16s(font: &mut [u8], at: usize, values: &[u16]) {
    whilst! { i in 0..values.len(); { put16(font, at + i * 2, values[i]); }}
}
const fn record(font: &mut [u8], index: usize, tag: [u8; 4], offset: usize, len: usize) {
    let at = 12 + index * 16;
    put(font, at, &tag);
    put(font, at + 8, &(offset as u32).to_be_bytes());
    put(font, at + 12, &(len as u32).to_be_bytes());
}
/// The error from parsing the test font with `bytes` written at `at`.
fn broken(at: usize, bytes: &[u8]) -> OtfError {
    let mut font = FONT;
    put(&mut font, at, bytes);
    Otf::parse(&font).unwrap_err()
}
const fn glyph(index: u16) -> FontGlyphId {
    FontGlyphId::new(index)
}

#[test]
fn reads_at_compile_time() {
    const UNITS: u16 = match Otf::parse(&FONT) {
        Ok(font) => font.units_per_em(),
        Err(_) => 0,
    };
    assert_eq!(UNITS, 1000);
}
#[test]
fn header_values() {
    let font = Otf::parse(&FONT).unwrap();
    assert_eq!(font.glyph_count(), 3);
    assert_eq!(font.units_per_em(), 1000);
    let [low, high] = font.bounds();
    assert_eq!((low.coords, high.coords), ([-50, -200], [900, 800]));
}
#[test]
fn tables() {
    let font = Otf::parse(&FONT).unwrap();
    assert_eq!(font.table_count(), 7);
    assert_eq!(font.table_tag(0), Some(OtfTag::CMAP));
    assert_eq!(font.table_tag(7), None);
    assert_eq!(font.table(OtfTag::MAXP), Some(&FONT[MAXP..MAXP + 6]));
    assert_eq!(font.table(OtfTag::new(*b"name")), None);
}
#[test]
fn glyph_data() {
    let font = Otf::parse(&FONT).unwrap();
    assert_eq!(font.glyph_data(glyph(0)), Some(&FONT[GLYF..GLYF + 8]));
    assert_eq!(font.glyph_data(glyph(1)), Some(&[][..]));
    assert_eq!(font.glyph_data(glyph(2)), Some(&FONT[GLYF + 8..GLYF + 12]));
    assert_eq!(font.glyph_data(glyph(3)), None);
}
#[test]
fn long_offsets() {
    let mut font = FONT;
    put16(&mut font, HEAD + 50, 1);
    // one glyph, from byte 2 to byte 9
    put16(&mut font, MAXP + 4, 1);
    put(&mut font, LOCA, &[0, 0, 0, 2, 0, 0, 0, 9]);
    let font = Otf::parse(&font).unwrap();
    assert_eq!(font.glyph_data(glyph(0)), Some(&[3, 4, 5, 6, 7, 8, 9][..]));
}
#[test]
fn senseless_offsets() {
    let mut font = FONT;
    put(&mut font, LOCA, &[0, 4, 0, 0, 0, 7, 0xFF, 0xFF]);
    let font = Otf::parse(&font).unwrap();
    assert_eq!(font.glyph_data(glyph(0)), None); // ends before it starts
    assert_eq!(font.glyph_data(glyph(1)), None); // ends past `glyf`
    assert_eq!(font.glyph_data(glyph(2)), None); // starts past `glyf`
}
#[test]
fn what_is_not_a_font() {
    assert_eq!(Otf::parse(b"").unwrap_err(), OtfError::NotSfnt);
    assert_eq!(broken(0, b"wOF2"), OtfError::NotSfnt);
    assert_eq!(broken(0, b"OTTO"), OtfError::MissingTable(OtfTag::CFF));
    assert_eq!(broken(0, b"ttcf"), OtfError::Collection);
    assert_eq!(broken(4, &[0xFF, 0xFF]), OtfError::Truncated);
}
/// Two fonts sharing their tables, the second one without a `cmap`.
fn collection() -> [u8; 452] {
    const FIRST: usize = 20;
    const SECOND: usize = FIRST + LEN;
    let mut file = [0; 452];
    put(&mut file, 0, b"ttcf\0\x01\0\0\0\0\0\x02");
    put(&mut file, 12, &(FIRST as u32).to_be_bytes());
    put(&mut file, 16, &(SECOND as u32).to_be_bytes());
    put(&mut file, FIRST, &FONT);
    put(&mut file, SECOND, &[0, 1, 0, 0, 0, 6]);
    // table offsets count from the start of the file
    for i in 0..7 {
        let record = FIRST + 12 + i * 16;
        let offset = u32::from_be_bytes(file[record + 8..record + 12].try_into().unwrap());
        put(&mut file, record + 8, &(offset + FIRST as u32).to_be_bytes());
        // all the records but the first one, which is that of `cmap`
        if i > 0 {
            file.copy_within(record..record + 16, SECOND + 12 + (i - 1) * 16);
        }
    }
    file
}
#[test]
fn fonts_of_a_collection() {
    let file = collection();
    let collection = OtfCollection::parse(&file).unwrap();
    assert_eq!(collection.font_count(), 2);
    let [first, second] = [0, 1].map(|i| collection.font(i).unwrap());
    assert_eq!([first.table_count(), second.table_count()], [7, 6]);
    assert_eq!(first.glyph_id('A').map(FontGlyphId::get), Some(1));
    assert_eq!(second.glyph_id('A'), None);
    assert_eq!(first.glyph_data(glyph(0)), Some(&FONT[GLYF..GLYF + 8]));
    assert_eq!(second.glyph_data(glyph(0)), first.glyph_data(glyph(0)));
    assert_eq!(collection.font(2).unwrap_err(), OtfError::MissingFont);
    assert_eq!(Otf::parse(&file).unwrap_err(), OtfError::Collection);
}
#[test]
fn damaged_collections() {
    assert_eq!(OtfCollection::parse(&FONT).unwrap_err(), OtfError::NotCollection);
    assert_eq!(OtfCollection::parse(b"tt").unwrap_err(), OtfError::NotCollection);
    assert_eq!(OtfCollection::parse(b"ttcf\0\x01").unwrap_err(), OtfError::Truncated);

    let broken = |at: usize, bytes: &[u8]| {
        let mut file = collection();
        put(&mut file, at, bytes);
        OtfCollection::parse(&file).and_then(|c| c.font(0).map(|_| ())).unwrap_err()
    };
    assert_eq!(broken(4, &[0, 3]), OtfError::Unsupported); // version
    assert_eq!(broken(8, &[0xFF; 4]), OtfError::Truncated); // too many fonts
    assert_eq!(broken(12, &[0xFF; 4]), OtfError::Truncated); // past the end
    assert_eq!(broken(12, &[0, 0, 1, 0xC4]), OtfError::NotSfnt); // at the end
    assert_eq!(broken(12, &[0, 0, 0, 0]), OtfError::NotSfnt); // a collection in itself
}
#[test]
fn damaged_tables() {
    use OtfError::{BadTable, MissingTable};
    // the record of `head` is the third one
    assert_eq!(broken(44, b"hexd"), MissingTable(OtfTag::HEAD));
    assert_eq!(broken(52, &[0, 1, 0, 0]), BadTable(OtfTag::HEAD)); // past the end
    assert_eq!(broken(56, &[0xFF; 4]), BadTable(OtfTag::HEAD)); // overflowing
    assert_eq!(broken(56, &[0, 0, 0, 53]), BadTable(OtfTag::HEAD)); // too short
    assert_eq!(broken(HEAD + 12, &[0]), BadTable(OtfTag::HEAD)); // magic number
    assert_eq!(broken(HEAD + 18, &[0, 15]), BadTable(OtfTag::HEAD)); // units per em
    assert_eq!(broken(HEAD + 50, &[0, 2]), BadTable(OtfTag::HEAD)); // `loca` format
    assert_eq!(broken(MAXP + 4, &[0, 0]), BadTable(OtfTag::MAXP)); // no glyphs
    assert_eq!(broken(MAXP + 4, &[0, 4]), BadTable(OtfTag::LOCA)); // one glyph more
}
#[test]
fn characters() {
    let font = Otf::parse(&FONT).unwrap();
    let id = |c| font.glyph_id(c).map(FontGlyphId::get);
    assert_eq!([id('A'), id('B'), id('a')], [Some(1), Some(2), Some(2)]);
    // between and around segments
    assert_eq!([id('@'), id('C'), id('d'), id('z')], [None; 4]);
    // mapped to no glyph, to one past the last, and the closing segment
    assert_eq!([id('b'), id('c'), id('\u{FFFF}')], [None; 3]);
    assert_eq!(id('\u{1F600}'), None);
}
#[test]
fn without_characters() {
    // an absent `cmap`, and one without a Unicode subtable in format 4
    let mut renamed = FONT;
    put(&mut renamed, 12, b"cmaq");
    let mut format_6 = FONT;
    put16(&mut format_6, SEGMENTS, 6);
    let mut symbols = FONT;
    put16(&mut symbols, CMAP + 6, 0);
    for font in [renamed, format_6, symbols] {
        assert_eq!(Otf::parse(&font).unwrap().glyph_id('A'), None);
    }
}
#[test]
fn damaged_character_map() {
    let bad = OtfError::BadTable(OtfTag::CMAP);
    assert_eq!(broken(CMAP + 2, &[0xFF, 0xFF]), bad); // records past the end
    assert_eq!(broken(CMAP + 10, &[0, 59]), bad); // subtable past the end
    assert_eq!(broken(SEGMENTS + 6, &[0, 0]), bad); // no segments
    assert_eq!(broken(SEGMENTS + 6, &[0, 7]), bad); // odd
    assert_eq!(broken(SEGMENTS + 6, &[0, 10]), bad); // arrays past the end
    // a range offset that reaches past the table
    let mut font = FONT;
    put16(&mut font, SEGMENTS + 36, 0xFFFE);
    assert_eq!(Otf::parse(&font).unwrap().glyph_id('a'), None);
}
#[test]
fn outline_of_a_blank_or_missing_glyph() {
    let font = Otf::parse(&FONT).unwrap();
    assert_eq!(font.outline(glyph(1)).unwrap().next(), None);
    assert_eq!(font.outline(glyph(3)).unwrap_err(), OtfError::BadGlyph(glyph(3)));
}
#[test]
fn metrics() {
    let font = Otf::parse(&FONT).unwrap();
    assert_eq!((font.ascent(), font.descent(), font.line_advance()), (800, 200, 1090));
    let advance = |i| font.advance_x(glyph(i));
    let bearing = |i| font.side_bearing_x(glyph(i));
    // the last glyph takes the advance of the one before
    assert_eq!(
        [advance(0), advance(1), advance(2), advance(3)],
        [Some(500), Some(600), Some(600), None]
    );
    assert_eq!(
        [bearing(0), bearing(1), bearing(2), bearing(3)],
        [Some(10), Some(-20), Some(30), None]
    );
}
#[test]
fn damaged_metrics() {
    use OtfError::{BadTable, MissingTable};
    // the records of `hhea` and `hmtx` are the fourth and fifth
    assert_eq!(broken(60, b"hhex"), MissingTable(OtfTag::HHEA));
    assert_eq!(broken(76, b"hmtz"), MissingTable(OtfTag::HMTX));
    assert_eq!(broken(HHEA + 34, &[0, 0]), BadTable(OtfTag::HHEA)); // no metrics
    assert_eq!(broken(HHEA + 34, &[0, 3]), BadTable(OtfTag::HMTX)); // too few of them
}
#[test]
fn every_truncation_fails() {
    // `glyf` comes last, so any cut leaves it incomplete
    for len in 0..LEN {
        assert!(Otf::parse(&FONT[..len]).is_err(), "{len}");
    }
}
#[test]
#[cfg(feature = "alloc")]
fn messages() {
    use crate::format;
    let error = OtfError::MissingTable(OtfTag::HEAD);
    assert_eq!(format!("{error}"), "missing font table `head`");
    assert_eq!(format!("{:?}", OtfTag::new([b'a', 0, b' ', 0xFF])), "OtfTag(\"a\\x00 \\xff\")");
}
