use super::{CharMap, WIDTH_AMBIGUOUS, WIDTHS};
use crate::Char;

fn w(c: char) -> usize {
    Char(c).width()
}

#[test]
fn char_map() {
    assert!(WIDTHS.is_valid());
    assert!(!CharMap(&[('b', 'c', 0), ('a', 'a', 0)]).is_valid());
    assert!(!CharMap(&[('a', 'c', 0), ('c', 'd', 0)]).is_valid());
    let map = CharMap(&[('b', 'd', 9), ('x', 'x', 7)]);
    assert_eq!([map.get('a'), map.get('b'), map.get('d')], [None, Some(9), Some(9)]);
    assert_eq!([map.get('e'), map.get('x'), map.get('y')], [None, Some(7), None]);
}

#[test]
fn ascii_fast_path_agrees_with_the_table() {
    for c in (0..0x80_u8).map(char::from) {
        let cells = WIDTHS.get(c).unwrap_or(1) & 0xF;
        assert_eq!(w(c), cells as usize, "{c:?}");
    }
}

#[test]
fn hand_written_ranges_fixed() {
    // halfwidth forms are narrow
    assert_eq!([w('ｶ'), w('\u{FF61}'), w('\u{FFE8}'), w('\u{FFEE}')], [1, 1, 1, 1]);
    // emoji are wide
    assert_eq!([w('😀'), w('🚀'), w('⌚'), w('🇪')], [2, 2, 2, 1]);
    // leading Hangul jamo and CJK radicals are wide; vowels and finals join them
    assert_eq!([w('\u{1100}'), w('\u{115F}'), w('\u{2E80}'), w('\u{2F00}')], [2, 2, 2, 2]);
    assert_eq!([w('\u{1160}'), w('\u{1161}'), w('\u{11A8}')], [0, 0, 0]);
    // the marks of every script take no cell
    assert_eq!([w('\u{0301}'), w('\u{05B4}'), w('\u{064E}'), w('\u{0947}')], [0, 0, 0, 0]);
    // musical symbols and Siyaq numbers are not marks
    assert_eq!([w('\u{1D1A0}'), w('\u{1D200}'), w('\u{1EC71}')], [1, 1, 1]);
}

#[test]
fn widths_follow_wcwidth() {
    // the soft hyphen and prepended concatenation marks print; other format characters don't
    assert_eq!([w('\u{AD}'), w('\u{0600}'), w('\u{070F}')], [1, 1, 1]);
    assert_eq!([w('\u{200B}'), w('\u{200D}'), w('\u{FEFF}')], [0, 0, 0]);
    // controls and separators are 0, where wcwidth says -1
    assert_eq!([w('\0'), w('\t'), w('\u{7F}'), w('\u{85}'), w('\u{2028}')], [0, 0, 0, 0, 0]);
    // wide combining marks take no cell
    assert_eq!([w('\u{302A}'), w('\u{3099}')], [0, 0]);
    // unassigned code points of wide blocks are wide
    assert_eq!([w('\u{3FFFD}'), w('\u{3FFFE}')], [2, 1]);
}

#[test]
fn ambiguous_scalars_are_narrow_and_flagged() {
    assert_eq!([w('§'), w('─'), w('Ω'), w('\u{E000}')], [1, 1, 1, 1]);
    assert_eq!([WIDTHS.get('─'), WIDTHS.get('a')], [Some(1 | WIDTH_AMBIGUOUS), None]);
}

#[test]
#[cfg(feature = "grapheme")]
fn widths_and_graphemes_share_a_unicode_version() {
    assert_eq!(Char::<u32>::WIDTH_UNICODE_VERSION, crate::GraphemeMachine::UNICODE_VERSION);
}
