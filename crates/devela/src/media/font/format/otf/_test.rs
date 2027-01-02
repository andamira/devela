use crate::{FontGlyphId, Otf, OtfError, OtfTag};

/// The length of the test font.
const LEN: usize = 158;
/// Where each of its tables starts.
const HEAD: usize = 76;
const MAXP: usize = 132;
const LOCA: usize = 138;
const GLYF: usize = 146;

/// A tiny font made for these tests: three glyphs, the second one blank.
/// The glyph data is filler, not yet outlines.
const FONT: [u8; LEN] = {
    let mut font = [0; LEN];
    put(&mut font, 0, &[0, 1, 0, 0, 0, 4]);
    record(&mut font, 0, *b"glyf", GLYF, 12);
    record(&mut font, 1, *b"head", HEAD, 54);
    record(&mut font, 2, *b"loca", LOCA, 8);
    record(&mut font, 3, *b"maxp", MAXP, 6);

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
    assert_eq!(font.table_count(), 4);
    assert_eq!(font.table_tag(0), Some(OtfTag::GLYF));
    assert_eq!(font.table_tag(4), None);
    assert_eq!(font.table(OtfTag::MAXP), Some(&FONT[MAXP..MAXP + 6]));
    assert_eq!(font.table(OtfTag::new(*b"cmap")), None);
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
    assert_eq!(broken(0, b"OTTO"), OtfError::Unsupported);
    assert_eq!(broken(0, b"ttcf"), OtfError::Unsupported);
    assert_eq!(broken(4, &[0xFF, 0xFF]), OtfError::Truncated);
}
#[test]
fn damaged_tables() {
    use OtfError::{BadTable, MissingTable};
    // the record of `head` is the second one
    assert_eq!(broken(28, b"hexd"), MissingTable(OtfTag::HEAD));
    assert_eq!(broken(36, &[0, 1, 0, 0]), BadTable(OtfTag::HEAD)); // past the end
    assert_eq!(broken(40, &[0xFF; 4]), BadTable(OtfTag::HEAD)); // overflowing
    assert_eq!(broken(40, &[0, 0, 0, 53]), BadTable(OtfTag::HEAD)); // too short
    assert_eq!(broken(HEAD + 12, &[0]), BadTable(OtfTag::HEAD)); // magic number
    assert_eq!(broken(HEAD + 18, &[0, 15]), BadTable(OtfTag::HEAD)); // units per em
    assert_eq!(broken(HEAD + 50, &[0, 2]), BadTable(OtfTag::HEAD)); // `loca` format
    assert_eq!(broken(MAXP + 4, &[0, 0]), BadTable(OtfTag::MAXP)); // no glyphs
    assert_eq!(broken(MAXP + 4, &[0, 4]), BadTable(OtfTag::LOCA)); // one glyph more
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
