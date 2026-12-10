#[cfg(feature = "__std")]
use super::{super::GraphemeMachineState, trie::UNICODE_GRAPHEME_CLUSTER_TESTS};
use crate::{GraphemePropCb, GraphemeProps, charu};

#[test]
fn code_point_categories() {
    // This is a very non-exhaustive and mostly arbitrary set of code points
    // to test just as a signal that the property lookup code is generally
    // working. `unicode_test_table` is a more thorough test that covers
    // both individual code point categorization and the segmentation
    // state machine.

    use GraphemePropCb::*;
    fn prop(c: char) -> GraphemePropCb {
        GraphemeProps::for_charu(charu::from_char(c)).gcb_property()
    }

    // Control code points
    assert_eq!(prop(' '), None);
    assert_eq!(prop('\r'), CR);
    assert_eq!(prop('\n'), LF);
    assert_eq!(prop('\t'), Control);
    assert_eq!(prop('\u{0001}'), Control); // SOH
    assert_eq!(prop('\u{0085}'), Control); // NEL
    assert_eq!(prop('\u{00AD}'), Control); // Soft hyphen

    // Combining marks
    assert_eq!(prop('\u{0301}'), Extend); // Combining acute
    assert_eq!(prop('\u{0308}'), Extend); // Combining diaeresis
    assert_eq!(prop('\u{0C41}'), SpacingMark);
    assert_eq!(prop('\u{0C42}'), SpacingMark);

    // Special joiners
    assert_eq!(prop('\u{200D}'), Zwj);
    assert_eq!(prop('\u{200C}'), Extend); // ZWNJ

    // Regional indicators
    assert_eq!(prop('\u{1F1E6}'), RegionalIndicator); // A
    assert_eq!(prop('\u{1F1FA}'), RegionalIndicator); // U
    assert_eq!(prop('\u{1F1FF}'), RegionalIndicator); // Z

    // Extended Pictographic (emoji)
    assert_eq!(prop('\u{1F9D1}'), ExtendedPictographic); // Person
    assert_eq!(prop('\u{1F33E}'), ExtendedPictographic); // Herb
    assert_eq!(prop('\u{1F600}'), ExtendedPictographic); // Grinning face
    assert_eq!(prop('\u{1F469}'), ExtendedPictographic); // Woman
    assert_eq!(prop('\u{1F3FB}'), Extend); // Emoji modifier Fitzpatrick type-1-2
    assert_eq!(prop('\u{1F3FF}'), Extend); // Emoji modifier Fitzpatrick type-6

    // Hangul syllables
    assert_eq!(prop('\u{1100}'), L); // Hangul Choseong Kiyeok
    assert_eq!(prop('\u{1160}'), V); // Hangul Jungseong Filler
    assert_eq!(prop('\u{11A8}'), T); // Hangul Jongseong Kiyeok
    assert_eq!(prop('\u{AC00}'), LV); // Hangul syllable "ga"
    assert_eq!(prop('\u{AC01}'), LVT); // Hangul syllable "gag"

    // Other categories
    assert_eq!(prop('a'), None); // Regular Latin
    assert_eq!(prop('あ'), None); // Hiragana
    assert_eq!(prop('क'), None); // Devanagari consonant
    assert_eq!(prop('\u{0903}'), SpacingMark); // Devanagari sign visarga

    // Prepend code points
    assert_eq!(prop('\u{0600}'), Prepend); // Arabic number sign

    // Extended categories for complex scripts
    assert_eq!(prop('\u{0C4A}'), Extend); // Kannada vowel sign O
    assert_eq!(prop('\u{05B0}'), Extend); // Hebrew point Sheva
    assert_eq!(prop('\u{05B8}'), Extend); // Hebrew point Qamats

    // Variation selectors
    assert_eq!(prop('\u{FE0F}'), Extend); // Variation selector-16
}

#[test]
#[cfg(feature = "__std")]
fn crlf() {
    use GraphemeMachineState as S;
    let got: Vec<_> = transitions(&[
        GraphemeProps::None,
        GraphemeProps::CR,
        GraphemeProps::LF,
        GraphemeProps::None,
    ])
    .collect();
    assert_eq!(
        got,
        &[
            (true, GraphemeProps::None, S::BASE),
            (true, GraphemeProps::CR, S::BASE),
            (false, GraphemeProps::LF, S::BASE),
            (true, GraphemeProps::None, S::BASE)
        ]
    );
}

#[test]
#[cfg(feature = "__std")]
fn emoji_flags() {
    use GraphemeMachineState as S;
    let got: Vec<_> = transitions(&[
        GraphemeProps::None,
        GraphemeProps::RegionalIndicator,
        GraphemeProps::None,
        GraphemeProps::RegionalIndicator,
        GraphemeProps::RegionalIndicator,
        GraphemeProps::None,
        GraphemeProps::RegionalIndicator,
        GraphemeProps::RegionalIndicator,
        GraphemeProps::RegionalIndicator,
        GraphemeProps::None,
        GraphemeProps::RegionalIndicator,
        GraphemeProps::RegionalIndicator,
        GraphemeProps::RegionalIndicator,
        GraphemeProps::RegionalIndicator,
        GraphemeProps::None,
    ])
    .collect();
    assert_eq!(
        got,
        &[
            (true, GraphemeProps::None, S::BASE),
            (true, GraphemeProps::RegionalIndicator, S::RI_ODD),
            (true, GraphemeProps::None, S::BASE),
            (true, GraphemeProps::RegionalIndicator, S::RI_ODD),
            (false, GraphemeProps::RegionalIndicator, S::BASE),
            (true, GraphemeProps::None, S::BASE),
            (true, GraphemeProps::RegionalIndicator, S::RI_ODD),
            (false, GraphemeProps::RegionalIndicator, S::BASE),
            (true, GraphemeProps::RegionalIndicator, S::RI_ODD),
            (true, GraphemeProps::None, S::BASE),
            (true, GraphemeProps::RegionalIndicator, S::RI_ODD),
            (false, GraphemeProps::RegionalIndicator, S::BASE),
            (true, GraphemeProps::RegionalIndicator, S::RI_ODD),
            (false, GraphemeProps::RegionalIndicator, S::BASE),
            (true, GraphemeProps::None, S::BASE),
        ]
    );
}

#[test]
#[cfg(feature = "__std")]
fn unicode_test_table() {
    let mut failures = 0;
    let mut buf = [0u8; 4];

    for test in UNICODE_GRAPHEME_CLUSTER_TESTS {
        let input = str::from_utf8(test.input).expect("invalid UTF-8 in test input");
        let mut remain = input;
        let mut state = GraphemeMachineState::BASE;
        let mut prev: Option<GraphemeProps> = None;
        let mut got: Vec<Box<[u8]>> = Vec::new();
        let mut current: Vec<u8> = Vec::new();
        loop {
            let Some((next, len)) = charu::from_str_with_len(remain) else {
                break;
            };
            let next_props = GraphemeProps::for_charu(next);
            let (boundary, next_state) = state.transition(prev, next_props);
            if boundary {
                if !current.is_empty() {
                    let boxed = current.clone().into_boxed_slice();
                    got.push(boxed);
                    current.clear();
                }
            }
            // current.extend_from_slice(next.as_bytes());
            // current.extend_from_slice(&next.to_utf8_bytes());
            current.extend_from_slice(next.as_bytes_into(&mut buf));
            // remain = rest;
            remain = &remain[len as usize..];
            prev = Some(next_props);
            state = next_state;
        }
        if !current.is_empty() {
            let boxed = current.clone().into_boxed_slice();
            got.push(boxed);
            current.clear();
        }
        if !result_matches(&got, test.expected) {
            println!("- test failed: {}", test.desc);
            println!("  input: {:x?}", test.input);
            println!("  got:   {:x?}", got);
            println!("  want:  {:x?}", test.expected);
            failures += 1;
        }
    }
    if failures != 0 {
        panic!("{failures} tests failed");
    }

    fn result_matches(got: &Vec<Box<[u8]>>, want: &[&[u8]]) -> bool {
        if got.len() != want.len() {
            return false;
        }
        for (got, want) in got.iter().zip(want.iter().copied()) {
            if got.len() != want.len() {
                return false;
            }
            for (got, want) in got.iter().zip(want) {
                if got != want {
                    return false;
                }
            }
        }
        true
    }
}

#[test]
#[cfg(feature = "__std")]
fn emoji_extend() {
    use GraphemeMachineState as S;
    let got: Vec<_> = transitions(&[
        GraphemeProps::None,
        //
        GraphemeProps::ExtendedPictographic,
        GraphemeProps::None,
        //
        GraphemeProps::ExtendedPictographic,
        GraphemeProps::ExtendedPictographic,
        GraphemeProps::None,
        //
        GraphemeProps::ExtendedPictographic,
        GraphemeProps::Zwj,
        GraphemeProps::ExtendedPictographic,
        GraphemeProps::None,
        //
        GraphemeProps::ExtendedPictographic,
        GraphemeProps::Extend,
        GraphemeProps::ExtendedPictographic,
        GraphemeProps::None,
        //
        GraphemeProps::ExtendedPictographic,
        GraphemeProps::Extend,
        GraphemeProps::Zwj,
        GraphemeProps::ExtendedPictographic,
        GraphemeProps::None,
        //
        GraphemeProps::ExtendedPictographic,
        GraphemeProps::Extend,
        GraphemeProps::Extend,
        GraphemeProps::Zwj,
        GraphemeProps::ExtendedPictographic,
        GraphemeProps::None,
        //
        GraphemeProps::ExtendedPictographic,
        GraphemeProps::Extend,
        GraphemeProps::Extend,
        GraphemeProps::Zwj,
        GraphemeProps::Extend,
        GraphemeProps::ExtendedPictographic,
        GraphemeProps::None,
    ])
    .collect();
    assert_eq!(
        got,
        &[
            (true, GraphemeProps::None, S::BASE),
            //
            (true, GraphemeProps::ExtendedPictographic, S::PICT),
            (true, GraphemeProps::None, S::BASE),
            //
            (true, GraphemeProps::ExtendedPictographic, S::PICT),
            (true, GraphemeProps::ExtendedPictographic, S::PICT),
            (true, GraphemeProps::None, S::BASE),
            //
            (true, GraphemeProps::ExtendedPictographic, S::PICT),
            (false, GraphemeProps::Zwj, S::PICT_ZWJ),
            (false, GraphemeProps::ExtendedPictographic, S::PICT),
            (true, GraphemeProps::None, S::BASE),
            //
            (true, GraphemeProps::ExtendedPictographic, S::PICT),
            (false, GraphemeProps::Extend, S::PICT),
            (true, GraphemeProps::ExtendedPictographic, S::PICT),
            (true, GraphemeProps::None, S::BASE),
            //
            (true, GraphemeProps::ExtendedPictographic, S::PICT),
            (false, GraphemeProps::Extend, S::PICT),
            (false, GraphemeProps::Zwj, S::PICT_ZWJ),
            (false, GraphemeProps::ExtendedPictographic, S::PICT),
            (true, GraphemeProps::None, S::BASE),
            //
            (true, GraphemeProps::ExtendedPictographic, S::PICT),
            (false, GraphemeProps::Extend, S::PICT),
            (false, GraphemeProps::Extend, S::PICT),
            (false, GraphemeProps::Zwj, S::PICT_ZWJ),
            (false, GraphemeProps::ExtendedPictographic, S::PICT),
            (true, GraphemeProps::None, S::BASE),
            //
            (true, GraphemeProps::ExtendedPictographic, S::PICT),
            (false, GraphemeProps::Extend, S::PICT),
            (false, GraphemeProps::Extend, S::PICT),
            (false, GraphemeProps::Zwj, S::PICT_ZWJ),
            (false, GraphemeProps::Extend, S::BASE),
            (true, GraphemeProps::ExtendedPictographic, S::PICT),
            (true, GraphemeProps::None, S::BASE),
        ]
    );
}

#[test]
#[cfg(feature = "__std")]
fn tracks_are_independent() {
    use {crate::GraphemePropInCb as In, GraphemeMachineState as S, GraphemePropCb as Cb};
    const CONSONANT: GraphemeProps = GraphemeProps::new(Cb::None, In::Consonant);
    const LINKER: GraphemeProps = GraphemeProps::new(Cb::Extend, In::Linker); // a virama
    const ZWJ: GraphemeProps = GraphemeProps::new(Cb::Zwj, In::Extend);
    let (pict, ri) = (GraphemeProps::ExtendedPictographic, GraphemeProps::RegionalIndicator);

    // a flag right after an emoji, and right after a consonant
    let got: Vec<_> = transitions(&[pict, ri, ri, CONSONANT, ri, ri]).collect();
    assert_eq!(
        got,
        &[
            (true, pict, S::PICT),
            (true, ri, S::RI_ODD),
            (false, ri, S::BASE),
            (true, CONSONANT, S::BASE),
            (true, ri, S::RI_ODD),
            (false, ri, S::BASE),
        ]
    );
    // a virama in an emoji sequence is both an Extend and a conjunct linker
    let got: Vec<_> = transitions(&[pict, LINKER, ZWJ, pict, LINKER, CONSONANT]).collect();
    assert_eq!(
        got,
        &[
            (true, pict, S::PICT),
            (false, LINKER, S::PICT.with(S::LINKER)),
            (false, ZWJ, S::PICT_ZWJ.with(S::LINKER)),
            (false, pict, S::PICT),
            (false, LINKER, S::PICT.with(S::LINKER)),
            (false, CONSONANT, S::BASE),
        ]
    );
    // since Unicode 18.0, GB9c needs no consonant before the linker
    let got: Vec<_> = transitions(&[LINKER, CONSONANT]).collect();
    assert_eq!(got, &[(true, LINKER, S::LINKER), (false, CONSONANT, S::BASE)]);
}

#[cfg(feature = "__std")]
fn transitions(
    cats: &[GraphemeProps],
) -> impl Iterator<Item = (bool, GraphemeProps, GraphemeMachineState)> + use<'_> {
    struct Iter<'a> {
        remain: &'a [GraphemeProps],
        state: GraphemeMachineState,
        prev: Option<GraphemeProps>,
    }
    impl<'a> Iterator for Iter<'a> {
        type Item = (bool, GraphemeProps, GraphemeMachineState);

        fn next(&mut self) -> Option<Self::Item> {
            let Some((next, remain)) = self.remain.split_first() else {
                return None;
            };
            let prev = self.prev;
            let next = *next;
            let (split, next_state) = self.state.transition(prev, next);
            self.remain = remain;
            self.state = next_state;
            self.prev = Some(next);
            Some((split, next, next_state))
        }
    }

    Iter {
        remain: cats,
        state: GraphemeMachineState::BASE,
        prev: None,
    }
}
