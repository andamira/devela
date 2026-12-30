//
//! Defines [`TermOutputParser`].
//
// TOC
// - struct TermOutputParser
// - impl public methods
// - impl helpers
// - enum State
// - enum Step

use crate::{ConstInit, TermOutput, TermOutputCsi, is, slice};

/// The maximum number of parameters of a control sequence.
/// It's also the number of bits of the subparameters mask.
const MAX_PARAMS: usize = 32;

#[doc = crate::_tags!(term parser)]
/// Parses the output of a terminal program into its [items][TermOutput].
#[doc = crate::_doc_meta!{
    location("sys/os/term", struct TermOutputParser),
    #[cfg(target_pointer_width = "32")]
    test_size_of(TermOutputParser = 1112|8896; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(TermOutputParser = 1120|8960; niche Option),
}]
/// It's the counterpart of [`TermInputParser`][crate::TermInputParser]: that one parses
/// what a terminal sends to a program, and this one what a program sends to its terminal.
///
/// The input can be split anywhere, even in the middle of a scalar or a sequence.
/// It never fails: invalid sequences are skipped, and invalid UTF-8 becomes U+FFFD.
///
/// `CAP` is the size in bytes of the longest payload it can hold. Longer
/// [`Osc`][TermOutput::Osc], [`Dcs`][TermOutput::Dcs] and [`Apc`][TermOutput::Apc]
/// strings are skipped. The Kitty graphics protocol needs a little over 4096.
///
/// The parameters of a sequence past the 32nd are ignored. C1 controls are too:
/// programs that write UTF-8 use their two-byte forms, like `ESC [`.
///
/// # Example
/// ```
/// # use devela::{TermOutput, TermOutputParser};
/// let mut parser = TermOutputParser::<64>::new();
/// let mut bytes: &[u8] = b"\x1b[1;31mA\n";
///
/// let Some(TermOutput::Csi(csi)) = parser.parse_next(&mut bytes) else { panic!() };
/// assert_eq!((csi.params(), csi.action()), (&[1, 31][..], b'm'));
///
/// assert_eq!(parser.parse_next(&mut bytes), Some(TermOutput::Print('A')));
/// assert_eq!(parser.parse_next(&mut bytes), Some(TermOutput::Control(b'\n')));
/// assert_eq!(parser.parse_next(&mut bytes), None);
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct TermOutputParser<const CAP: usize = 1024> {
    state: State,
    /* scalar */
    /// The bits decoded so far.
    scalar: u32,
    /// How many continuation bytes are missing.
    need: u8,
    /// The valid range of the next continuation byte.
    range: (u8, u8),
    /* sequence */
    marker: u8,
    intermediate: u8,
    params: [u16; MAX_PARAMS],
    params_len: u8,
    subs: u32,
    /* string */
    kind: Kind,
    string: [u8; CAP],
    string_len: usize,
    /// Whether the string didn't fit.
    overflow: bool,
}
impl<const CAP: usize> ConstInit for TermOutputParser<CAP> {
    const INIT: Self = Self::new();
}
impl<const CAP: usize> Default for TermOutputParser<CAP> {
    fn default() -> Self {
        Self::new()
    }
}

/// # Methods
impl<const CAP: usize> TermOutputParser<CAP> {
    /// Returns a new parser.
    pub const fn new() -> Self {
        Self {
            state: State::Ground,
            scalar: 0,
            need: 0,
            range: (0x80, 0xBF),
            marker: 0,
            intermediate: 0,
            params: [0; MAX_PARAMS],
            params_len: 0,
            subs: 0,
            kind: Kind::Skip,
            string: [0; CAP],
            string_len: 0,
            overflow: false,
        }
    }

    /// Returns the next item in `bytes`, advancing the slice past it.
    ///
    /// Returns `None` once `bytes` is empty. An incomplete item
    /// is kept, and continues with the bytes of the next call.
    pub const fn parse_next(&mut self, bytes: &mut &[u8]) -> Option<TermOutput<'_>> {
        while let Some((&byte, rest)) = bytes.split_first() {
            let step = self.step(byte);
            is! { !matches!(step, Step::Retry(_)), *bytes = rest }
            match step {
                Step::Pending => {}
                Step::Retry(None) => {}
                Step::Retry(Some(c)) | Step::Print(c) => return Some(TermOutput::Print(c)),
                Step::Control => return Some(TermOutput::Control(byte)),
                Step::Esc => {
                    let intermediate = self.intermediate;
                    return Some(TermOutput::Esc { intermediate, action: byte });
                }
                Step::Csi => {
                    return Some(TermOutput::Csi(TermOutputCsi {
                        params: slice![&self.params, ..self.params_len as usize],
                        subs: self.subs,
                        marker: self.marker,
                        intermediate: self.intermediate,
                        action: byte,
                    }));
                }
                Step::String => {
                    let payload = slice![&self.string, ..self.string_len];
                    return Some(match self.kind {
                        Kind::Dcs => TermOutput::Dcs(payload),
                        Kind::Apc => TermOutput::Apc(payload),
                        Kind::Osc | Kind::Skip => TermOutput::Osc(payload),
                    });
                }
            }
        }
        None
    }
}

/// # Helpers
impl<const CAP: usize> TermOutputParser<CAP> {
    /// Advances the state with one byte.
    const fn step(&mut self, byte: u8) -> Step {
        match (self.state, byte) {
            // A truncated scalar. The byte is parsed again, on its own.
            (State::Scalar, _) if byte < self.range.0 || byte > self.range.1 => {
                self.state = State::Ground;
                Step::Retry(Some(char::REPLACEMENT_CHARACTER))
            }
            (State::Scalar, _) => {
                self.scalar = self.scalar << 6 | (byte & 0x3F) as u32;
                self.range = (0x80, 0xBF);
                self.need -= 1;
                is! { self.need > 0, return Step::Pending }
                self.state = State::Ground;
                match char::from_u32(self.scalar) {
                    Some('\u{80}'..='\u{9F}') | None => Step::Pending,
                    Some(c) => Step::Print(c),
                }
            }

            // Only `ESC \` ends a string, apart from BEL for OSC.
            (State::StringEsc, b'\\') => self.end_string(),
            (State::StringEsc, _) => {
                self.begin_esc();
                Step::Retry(None)
            }
            // CAN and SUB cancel any sequence.
            (_, 0x18 | 0x1A) => {
                self.state = State::Ground;
                Step::Control
            }
            (State::String, 0x1B) => {
                self.state = State::StringEsc;
                Step::Pending
            }
            (State::String, 0x07) if matches!(self.kind, Kind::Osc) => self.end_string(),
            (State::String, _) => {
                if self.string_len < CAP {
                    self.string[self.string_len] = byte;
                    self.string_len += 1;
                } else {
                    self.overflow = true;
                }
                Step::Pending
            }

            (_, 0x1B) => {
                self.begin_esc();
                Step::Pending
            }
            // The other controls act at once, even inside a sequence.
            (_, 0x00..=0x1F) => Step::Control,
            (_, 0x7F) => Step::Pending,

            (State::Ground, _) => self.step_ground(byte),
            (State::Esc, _) => self.step_esc(byte),
            (State::Csi, _) => self.step_csi(byte),
            (State::CsiSkip, _) => {
                is! { matches!(byte, 0x40..=0x7E), self.state = State::Ground }
                Step::Pending
            }
        }
    }

    const fn step_ground(&mut self, byte: u8) -> Step {
        let (need, bits, range) = match byte {
            0x00..=0x7F => return Step::Print(byte as char),
            0xC2..=0xDF => (1, byte & 0x1F, (0x80, 0xBF)),
            // The ranges exclude overlong forms, surrogates, and values past U+10FFFF.
            0xE0 => (2, 0, (0xA0, 0xBF)),
            0xED => (2, 0xD, (0x80, 0x9F)),
            0xE1..=0xEF => (2, byte & 0xF, (0x80, 0xBF)),
            0xF0 => (3, 0, (0x90, 0xBF)),
            0xF1..=0xF3 => (3, byte & 0x7, (0x80, 0xBF)),
            0xF4 => (3, 4, (0x80, 0x8F)),
            _ => return Step::Print(char::REPLACEMENT_CHARACTER),
        };
        self.state = State::Scalar;
        self.need = need;
        self.scalar = bits as u32;
        self.range = range;
        Step::Pending
    }

    const fn step_esc(&mut self, byte: u8) -> Step {
        // With an intermediate byte these are ordinary final bytes.
        if self.intermediate == 0 {
            match byte {
                b'[' => {
                    self.state = State::Csi;
                    return Step::Pending;
                }
                b']' => return self.begin_string(Kind::Osc),
                b'P' => return self.begin_string(Kind::Dcs),
                b'_' => return self.begin_string(Kind::Apc),
                b'X' | b'^' => return self.begin_string(Kind::Skip),
                _ => {}
            }
        }
        match byte {
            0x20..=0x2F => {
                is! { self.intermediate == 0, self.intermediate = byte }
                Step::Pending
            }
            0x30..=0x7E => {
                self.state = State::Ground;
                Step::Esc
            }
            _ => {
                self.state = State::Ground;
                Step::Retry(None)
            }
        }
    }

    const fn step_csi(&mut self, byte: u8) -> Step {
        match byte {
            b'0'..=b'9' if self.intermediate == 0 => {
                is! { self.params_len == 0, self.params_len = 1 }
                let i = self.params_len as usize - 1;
                if i < MAX_PARAMS {
                    let digit = (byte - b'0') as u16;
                    self.params[i] = self.params[i].saturating_mul(10).saturating_add(digit);
                }
            }
            b';' | b':' if self.intermediate == 0 => {
                is! { self.params_len == 0, self.params_len = 1 }
                let i = self.params_len as usize;
                if i < MAX_PARAMS {
                    self.params[i] = 0;
                    is! { byte == b':', self.subs |= 1 << i }
                }
                // One more than the maximum means that the last ones are being ignored.
                is! { i <= MAX_PARAMS, self.params_len += 1 }
            }
            b'<'..=b'?' if self.marker == 0 && self.params_len == 0 && self.intermediate == 0 => {
                self.marker = byte;
            }
            0x20..=0x2F => {
                is! { self.intermediate == 0, self.intermediate = byte }
            }
            0x40..=0x7E => {
                self.state = State::Ground;
                is! { self.params_len as usize > MAX_PARAMS, self.params_len = MAX_PARAMS as u8 }
                return Step::Csi;
            }
            _ => self.state = State::CsiSkip,
        }
        Step::Pending
    }

    const fn begin_esc(&mut self) {
        self.state = State::Esc;
        self.marker = 0;
        self.intermediate = 0;
        self.params[0] = 0;
        self.params_len = 0;
        self.subs = 0;
    }
    const fn begin_string(&mut self, kind: Kind) -> Step {
        self.state = State::String;
        self.kind = kind;
        self.string_len = 0;
        self.overflow = false;
        Step::Pending
    }
    const fn end_string(&mut self) -> Step {
        self.state = State::Ground;
        is! { self.overflow || matches!(self.kind, Kind::Skip), Step::Pending, Step::String }
    }
}

/// What the parser is in the middle of.
#[derive(Clone, Copy, Debug)]
enum State {
    /// Nothing.
    Ground,
    /// A scalar of several bytes.
    Scalar,
    /// An escape sequence.
    Esc,
    /// A control sequence.
    Csi,
    /// An invalid control sequence, skipped until its final byte.
    CsiSkip,
    /// A string.
    String,
    /// An `ESC` inside a string, which ends it if a `\` follows.
    StringEsc,
}

/// The kind of a string.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Osc,
    Dcs,
    Apc,
    /// The unused ones: start of string, and privacy message.
    Skip,
}

/// The result of parsing a byte.
#[derive(Clone, Copy)]
enum Step {
    /// The byte is consumed, and there's no item yet.
    Pending,
    /// The byte has to be parsed again, maybe after printing a scalar.
    Retry(Option<char>),
    /// The byte completes a scalar.
    Print(char),
    /// The byte is a control.
    Control,
    /// The byte ends an escape sequence.
    Esc,
    /// The byte ends a control sequence.
    Csi,
    /// The byte ends a string.
    String,
}
