//
//! Implements superscript and subscript forms for [`Translit`].
//

use crate::Translit;

/// # Superscripts and subscripts
///
/// Unicode has these forms only for some characters, so both methods return
/// an option. How to treat the rest is up to the caller:
/// ```
/// # use devela::Translit;
/// let keep = |c| Translit::superscript(c).unwrap_or(c);
/// assert_eq!("x2 & y3".chars().map(keep).collect::<String>(), "ˣ² & ʸ³");
///
/// let only = "H2O".chars().filter_map(Translit::subscript);
/// assert_eq!(only.collect::<String>(), "₂");
/// ```
impl Translit {
    /// Returns the superscript form of `c`, if Unicode has one.
    ///
    /// Covers the digits, `+`, `-`, `=`, parentheses, the Latin letters
    /// except for `S`, `X`, `Y` and `Z`, and the Greek letters `βγδεθιυφχ`,
    /// of which `ε`, `ι` and `υ` use the forms of their Latin counterparts.
    ///
    /// `C`, `F`, `Q` and `q` date from Unicode 14 and many fonts lack them.
    #[must_use] #[rustfmt::skip]
    pub const fn superscript(c: char) -> Option<char> {
        Some(match c {
            '0' => '⁰', '1' => '¹', '2' => '²', '3' => '³', '4' => '⁴',
            '5' => '⁵', '6' => '⁶', '7' => '⁷', '8' => '⁸', '9' => '⁹',
            '+' => '⁺', '-' | '−' => '⁻', '=' => '⁼', '(' => '⁽', ')' => '⁾',

            'a' => 'ᵃ', 'b' => 'ᵇ', 'c' => 'ᶜ', 'd' => 'ᵈ', 'e' => 'ᵉ', 'f' => 'ᶠ', 'g' => 'ᵍ',
            'h' => 'ʰ', 'i' => 'ⁱ', 'j' => 'ʲ', 'k' => 'ᵏ', 'l' => 'ˡ', 'm' => 'ᵐ', 'n' => 'ⁿ',
            'o' => 'ᵒ', 'p' => 'ᵖ', 'q' => '𐞥', 'r' => 'ʳ', 's' => 'ˢ', 't' => 'ᵗ', 'u' => 'ᵘ',
            'v' => 'ᵛ', 'w' => 'ʷ', 'x' => 'ˣ', 'y' => 'ʸ', 'z' => 'ᶻ',

            'A' => 'ᴬ', 'B' => 'ᴮ', 'C' => 'ꟲ', 'D' => 'ᴰ', 'E' => 'ᴱ', 'F' => 'ꟳ', 'G' => 'ᴳ',
            'H' => 'ᴴ', 'I' => 'ᴵ', 'J' => 'ᴶ', 'K' => 'ᴷ', 'L' => 'ᴸ', 'M' => 'ᴹ', 'N' => 'ᴺ',
            'O' => 'ᴼ', 'P' => 'ᴾ', 'Q' => 'ꟴ', 'R' => 'ᴿ', 'T' => 'ᵀ', 'U' => 'ᵁ', 'V' => 'ⱽ',
            'W' => 'ᵂ',

            'β' => 'ᵝ', 'γ' => 'ᵞ', 'δ' => 'ᵟ', 'ε' => 'ᵋ', 'θ' => 'ᶿ', 'ι' => 'ᶥ', 'υ' => 'ᶷ',
            'φ' => 'ᵠ', 'χ' => 'ᵡ',
            _ => return None,
        })
    }

    /// Returns the subscript form of `c`, if Unicode has one.
    ///
    /// Covers the digits, `+`, `-`, `=`, parentheses, the Latin letters
    /// `aehijklmnoprstuvx`, and the Greek letters `βγρφχ`.
    #[must_use] #[rustfmt::skip]
    pub const fn subscript(c: char) -> Option<char> {
        Some(match c {
            '0' => '₀', '1' => '₁', '2' => '₂', '3' => '₃', '4' => '₄',
            '5' => '₅', '6' => '₆', '7' => '₇', '8' => '₈', '9' => '₉',
            '+' => '₊', '-' | '−' => '₋', '=' => '₌', '(' => '₍', ')' => '₎',

            'a' => 'ₐ', 'e' => 'ₑ', 'h' => 'ₕ', 'i' => 'ᵢ', 'j' => 'ⱼ', 'k' => 'ₖ', 'l' => 'ₗ',
            'm' => 'ₘ', 'n' => 'ₙ', 'o' => 'ₒ', 'p' => 'ₚ', 'r' => 'ᵣ', 's' => 'ₛ', 't' => 'ₜ',
            'u' => 'ᵤ', 'v' => 'ᵥ', 'x' => 'ₓ',

            'β' => 'ᵦ', 'γ' => 'ᵧ', 'ρ' => 'ᵨ', 'φ' => 'ᵩ', 'χ' => 'ᵪ',
            _ => return None,
        })
    }
}

#[cfg(test)]
mod _test {
    use super::Translit;

    #[test]
    fn covers_what_it_documents() {
        let count = |f: fn(char) -> Option<char>, set: &str| set.chars().filter_map(f).count();
        let (sup, sub) = (Translit::superscript, Translit::subscript);
        for set in ["0123456789", "+-=()", "abcdefghijklmnopqrstuvwxyz", "βγδεθιυφχ"] {
            assert_eq![count(sup, set), set.chars().count()];
        }
        assert_eq![count(sup, "ABCDEFGHIJKLMNOPQRTUVW"), 22];
        assert_eq![count(sup, "SXYZ"), 0];
        for set in ["0123456789", "+-=()", "aehijklmnoprstuvx", "βγρφχ"] {
            assert_eq![count(sub, set), set.chars().count()];
        }
        assert_eq![count(sub, "bcdfgqwyzABCXYZ"), 0];
    }
    #[test]
    fn forms_are_distinct_and_not_mapped_again() {
        for f in [Translit::superscript, Translit::subscript] {
            // Both minus signs share a form. Count it once.
            assert_eq![f('−'), f('-')];
            #[cfg(not(miri))]
            let inputs = ('\0'..='\u{FFFF}').filter(|&c| c != '−');
            // All current inputs except the minus alias are ASCII or Greek.
            #[cfg(miri)]
            let inputs = ('\0'..='\x7f').chain('α'..='ω');

            let mut seen = ['\0'; 128];
            for (i, form) in inputs.filter_map(f).enumerate() {
                assert_eq![f(form), None];
                assert![!seen[..i].contains(&form), "{form}"];
                seen[i] = form;
            }
        }
    }
    #[test]
    fn is_const() {
        const THREE: Option<char> = Translit::superscript('3');
        assert_eq![THREE, Some('³')];
    }
    #[test]
    #[cfg(feature = "translit")]
    fn digits_agree_with_the_ascii_table() {
        for d in '0'..='9' {
            for c in [Translit::superscript(d), Translit::subscript(d)] {
                assert_eq![Translit::ascii_byte(c.unwrap()), Some(d as u8)];
            }
        }
    }
}
