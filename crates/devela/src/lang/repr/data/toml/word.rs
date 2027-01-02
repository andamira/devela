//
//! The values without quotes: booleans, numbers and date-times.
//

use crate::{TomlErrorKind as Kind, TomlScalar, is, whilst};

/// Returns the value that `text` is.
pub(super) const fn classify(text: &str) -> Result<TomlScalar<'_>, Kind> {
    let bytes = text.as_bytes();
    match bytes {
        b"true" => Ok(TomlScalar::Bool(true)),
        b"false" => Ok(TomlScalar::Bool(false)),
        [b'0'..=b'9', b'0'..=b'9', b':', ..] => {
            is![time(bytes), Ok(TomlScalar::Datetime(text)), Err(Kind::InvalidDatetime)]
        }
        [b'0'..=b'9', b'0'..=b'9', b'0'..=b'9', b'0'..=b'9', b'-', ..] => {
            is![datetime(bytes), Ok(TomlScalar::Datetime(text)), Err(Kind::InvalidDatetime)]
        }
        [b'+' | b'-', rest @ ..] => match rest {
            b"inf" | b"nan" => Ok(TomlScalar::Float(text)),
            _ => decimal(text, rest),
        },
        b"inf" | b"nan" => Ok(TomlScalar::Float(text)),
        [b'0', b'x', rest @ ..] => radix(text, rest, 16),
        [b'0', b'o', rest @ ..] => radix(text, rest, 8),
        [b'0', b'b', rest @ ..] => radix(text, rest, 2),
        [b'0'..=b'9', ..] => decimal(text, bytes),
        _ => Err(Kind::ExpectedValue),
    }
}

/// An integer in another base, after its prefix.
const fn radix<'a>(text: &'a str, bytes: &[u8], radix: u32) -> Result<TomlScalar<'a>, Kind> {
    match digits(bytes, radix) {
        Some((_, [])) => Ok(TomlScalar::Integer(text)),
        _ => Err(Kind::InvalidNumber),
    }
}

/// A decimal integer or a float, after its sign.
const fn decimal<'a>(text: &'a str, bytes: &[u8]) -> Result<TomlScalar<'a>, Kind> {
    let Some((len, mut rest)) = digits(bytes, 10) else {
        return Err(Kind::InvalidNumber);
    };
    is! { len > 1 && bytes[0] == b'0', return Err(Kind::InvalidNumber) }
    let mut float = false;
    if let [b'.', fraction @ ..] = rest {
        let Some((_, after)) = digits(fraction, 10) else {
            return Err(Kind::InvalidNumber);
        };
        (float, rest) = (true, after);
    }
    if let [b'e' | b'E', exponent @ ..] = rest {
        let exponent = match exponent {
            [b'+' | b'-', unsigned @ ..] => unsigned,
            _ => exponent,
        };
        let Some((_, after)) = digits(exponent, 10) else {
            return Err(Kind::InvalidNumber);
        };
        (float, rest) = (true, after);
    }
    match (rest, float) {
        ([], true) => Ok(TomlScalar::Float(text)),
        ([], false) => Ok(TomlScalar::Integer(text)),
        _ => Err(Kind::InvalidNumber),
    }
}

/// Reads digits, which can have single underscores between them.
///
/// Returns how many bytes they take and what follows, or `None` if there aren't any.
const fn digits(bytes: &[u8], radix: u32) -> Option<(usize, &[u8])> {
    let mut len = 0;
    while len < bytes.len() {
        if is_digit(bytes[len], radix) {
            len += 1;
        } else if len > 0 && bytes[len] == b'_' {
            is! { len + 1 == bytes.len() || !is_digit(bytes[len + 1], radix), return None }
            len += 1;
        } else {
            break;
        }
    }
    is![len == 0, None, Some((len, bytes.split_at(len).1))]
}

const fn is_digit(byte: u8, radix: u32) -> bool {
    (byte as char).is_digit(radix)
}

/// Whether `bytes` are a date that exists, like `1979-05-27`.
pub(super) const fn is_date(bytes: &[u8]) -> bool {
    let [y0, y1, y2, y3, b'-', m0, m1, b'-', d0, d1] = *bytes else { return false };
    let (Some(century), Some(year)) = (two(y0, y1), two(y2, y3)) else {
        return false;
    };
    let (Some(month), Some(day)) = (two(m0, m1), two(d0, d1)) else { return false };
    let year = century as u16 * 100 + year as u16;
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 28 + leap as u8,
        _ => return false,
    };
    day >= 1 && day <= days
}

/// A date, alone or with a time and maybe its offset.
const fn datetime(bytes: &[u8]) -> bool {
    is! { bytes.len() <= 10, return is_date(bytes) }
    let (date, rest) = bytes.split_at(10);
    let [b'T' | b't' | b' ', rest @ ..] = rest else { return false };
    is! { !is_date(date), return false }
    // the offset is what follows the time
    let mut end = 0;
    while end < rest.len() && !matches!(rest[end], b'Z' | b'z' | b'+' | b'-') {
        end += 1;
    }
    let (clock, offset) = rest.split_at(end);
    time(clock)
        && match *offset {
            [] | [b'Z' | b'z'] => true,
            [b'+' | b'-', h0, h1, b':', m0, m1] => hour_minute(h0, h1, m0, m1),
            _ => false,
        }
}

/// A time, like `07:32`, `07:32:00` or `07:32:00.5`.
const fn time(bytes: &[u8]) -> bool {
    let [h0, h1, b':', m0, m1, ref rest @ ..] = *bytes else { return false };
    is! { !hour_minute(h0, h1, m0, m1), return false }
    match rest {
        [] => true,
        [b':', s0, s1, fraction @ ..] => {
            // 60 is a leap second
            let seconds = matches!(two(*s0, *s1), Some(0..=60));
            seconds
                && match fraction {
                    [] => true,
                    [b'.', numbers @ ..] => {
                        whilst! { i in 0..numbers.len(); {
                            is! { !numbers[i].is_ascii_digit(), return false }
                        }}
                        !numbers.is_empty()
                    }
                    _ => false,
                }
        }
        _ => false,
    }
}

const fn hour_minute(h0: u8, h1: u8, m0: u8, m1: u8) -> bool {
    matches!(two(h0, h1), Some(0..=23)) && matches!(two(m0, m1), Some(0..=59))
}

/// The number of two digits.
const fn two(tens: u8, ones: u8) -> Option<u8> {
    match (tens, ones) {
        (b'0'..=b'9', b'0'..=b'9') => Some((tens - b'0') * 10 + ones - b'0'),
        _ => None,
    }
}
