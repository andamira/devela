// devela::sys::os::term::probe
//
//! Defines [`TermProbe`].
//

use crate::{TermCap, TermCaps, is, slice, whilst};

/// The bytes held at most, enough for the longest expected reply.
const CAP: usize = 128;

/// The image queries, ending with the device attributes, which always have a reply.
///
/// Terminals without Kitty images should ignore its query,
/// but tmux takes it as a title, so the current one is saved and restored.
const QUERY_IMAGES: &[u8] = b"\x1b[22;2t\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[23;2t\x1b[c";

/// The DEC private mode queries and the one for the Kitty keyboard, followed by [`QUERY_IMAGES`].
const QUERY_ALL: &[u8] = b"\x1b[?1000$p\x1b[?1002$p\x1b[?1003$p\x1b[?1006$p\x1b[?1016$p\
\x1b[?1004$p\x1b[?2004$p\x1b[?1049$p\x1b[?2026$p\x1b[?u\
\x1b[22;2t\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[23;2t\x1b[c";

#[doc = crate::_tags!(term runtime parser)]
/// Probes the capabilities of a terminal, without doing any I/O.
#[doc = crate::_doc_meta!{
    location("sys/os/term", struct TermProbe),
    #[cfg(target_pointer_width = "32")]
    test_size_of(TermProbe = 144|1152; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(TermProbe = 152|1216; niche Option),
}]
/// The host does the transport, over any backend or byte stream:
/// 1. write the [`query`][Self::query] bytes to the terminal,
///    with its input unbuffered and not echoed;
/// 2. [`feed`][Self::feed] every byte it reads, until [`is_done`][Self::is_done];
/// 3. call [`finish`][Self::finish] if the terminal stays silent for too long;
/// 4. read the [`caps`][Self::caps].
///
/// Only the expected replies are consumed. Every other byte, like what the user
/// types in the meantime, is given back unchanged and in order, to be handled
/// by an input parser.
///
/// Replies arrive in the order of the queries, and the last one asks for the
/// device attributes, which every terminal answers. So a terminal that ignores
/// the other queries doesn't make the probe wait.
///
/// When running inside a terminal multiplexer such as `tmux`, this probes the
/// multiplexer pseudo-terminal, not necessarily the outer terminal emulator.
///
/// # Example
/// ```
/// # use devela::{TermCap, TermCaps, TermProbe};
/// let mut probe = TermProbe::new(TermCaps::ANSI_BASE);
/// let mut typed = Vec::new();
/// // the user types `q` before the replies arrive
/// for &byte in b"q\x1b[?1006;2$y\x1b[?62;4c" {
///     typed.extend_from_slice(probe.feed(byte));
/// }
/// assert!(probe.is_done());
/// assert_eq!(typed, b"q");
/// assert!(probe.caps().has(TermCap::MouseSgr));
/// assert!(probe.caps().has(TermCap::Sixel));
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct TermProbe {
    query: &'static [u8],
    caps: TermCaps,
    state: State,
    buf: [u8; CAP],
    len: u8,
    done: bool,
}

impl TermProbe {
    /// Returns a probe of everything, adding to the `base` capabilities.
    pub const fn new(base: TermCaps) -> Self {
        Self::with_query(base, QUERY_ALL)
    }
    /// Returns a probe of the image protocols only, adding to the `base` capabilities.
    ///
    /// It asks for [`TermCap::Sixel`] and [`TermCap::KittyImage`].
    pub const fn images(base: TermCaps) -> Self {
        Self::with_query(base, QUERY_IMAGES)
    }
    const fn with_query(base: TermCaps, query: &'static [u8]) -> Self {
        Self {
            query,
            caps: base,
            state: State::Ground,
            buf: [0; CAP],
            len: 0,
            done: false,
        }
    }

    /// Returns the bytes to write to the terminal.
    #[must_use]
    pub const fn query(&self) -> &'static [u8] {
        self.query
    }
    /// Returns the capabilities known so far.
    pub const fn caps(&self) -> TermCaps {
        self.caps
    }
    /// Returns `true` after the last reply, or after [`finish`][Self::finish].
    #[must_use]
    pub const fn is_done(&self) -> bool {
        self.done
    }

    /// Takes one byte read from the terminal.
    ///
    /// Returns the bytes that aren't part of a reply, which are empty
    /// while a possible reply is incomplete.
    /// Once done, every byte is returned.
    #[must_use]
    pub const fn feed(&mut self, byte: u8) -> &[u8] {
        if self.done {
            self.start(byte);
            return self.release();
        }
        match self.state {
            State::Ground => {
                if byte == 0x1B {
                    self.state = State::Esc;
                    return self.hold();
                }
                self.start(byte);
                self.release()
            }
            State::Esc => {
                self.start(0x1B);
                match byte {
                    // the previous ESC goes out, and this one is held
                    0x1B => return slice![&self.buf, ..1],
                    b'[' => self.state = State::Csi,
                    b'_' => self.state = State::Apc,
                    _ => return self.release_with(byte),
                }
                self.push(byte);
                self.hold()
            }
            _ if byte == 0x1B && !matches!(self.state, State::ApcBody) => {
                // an interrupted sequence goes out, and this ESC is held
                self.state = State::Esc;
                slice![&self.buf, ..self.len as usize]
            }
            // room is kept for two more bytes
            _ if self.len as usize >= CAP - 2 => self.release_with(byte),
            State::Csi => {
                is! { byte != b'?', return self.release_with(byte) }
                self.state = State::CsiPrivate;
                self.push(byte);
                self.hold()
            }
            State::CsiPrivate => match byte {
                0x20..=0x3F => {
                    self.push(byte);
                    self.hold()
                }
                b'c' => {
                    self.device_attributes();
                    self.done = true;
                    self.consume()
                }
                b'y' if self.buf[self.len as usize - 1] == b'$' => {
                    self.dec_mode();
                    self.consume()
                }
                // `ESC [ ? flags`, before the final `u`
                b'u' => {
                    self.caps.set_cap(TermCap::KittyKeyboard);
                    self.consume()
                }
                _ => self.release_with(byte),
            },
            State::Apc => {
                is! { byte != b'G', return self.release_with(byte) }
                self.state = State::ApcBody;
                self.push(byte);
                self.hold()
            }
            State::ApcBody => {
                is! { byte == 0x1B, self.state = State::ApcEsc }
                self.push(byte);
                self.hold()
            }
            State::ApcEsc => {
                is! { byte != b'\\', return self.release_with(byte) }
                self.kitty();
                self.consume()
            }
        }
    }

    /// Ends the probe, when the terminal has been silent for too long.
    ///
    /// Returns the bytes still held, like a lone `ESC` typed by the user.
    #[must_use]
    pub const fn finish(&mut self) -> &[u8] {
        self.done = true;
        match self.state {
            State::Ground => self.hold(),
            State::Esc => {
                self.start(0x1B);
                self.release()
            }
            _ => self.release(),
        }
    }

    /* helpers */

    const fn start(&mut self, byte: u8) {
        self.buf[0] = byte;
        self.len = 1;
    }
    const fn push(&mut self, byte: u8) {
        self.buf[self.len as usize] = byte;
        self.len += 1;
    }
    /// Returns nothing, keeping the held bytes.
    const fn hold(&self) -> &[u8] {
        &[]
    }
    /// Drops the held bytes of a reply.
    const fn consume(&mut self) -> &[u8] {
        self.state = State::Ground;
        &[]
    }
    /// Gives back the held bytes.
    const fn release(&mut self) -> &[u8] {
        self.state = State::Ground;
        slice![&self.buf, ..self.len as usize]
    }
    /// Gives back the held bytes, followed by `byte`.
    const fn release_with(&mut self, byte: u8) -> &[u8] {
        self.push(byte);
        self.release()
    }

    /// Reads `ESC [ ? class ; feature ; …`, before the final `c`.
    const fn device_attributes(&mut self) {
        self.caps.set_cap(TermCap::QueryDeviceAttrs);
        // the first parameter is the class, not a feature
        let (mut index, mut value) = (0, 0u32);
        whilst! { i in 3..self.len as usize + 1; {
            let byte = is! { i < self.len as usize, self.buf[i], b';' };
            if byte == b';' {
                is! { index > 0 && value == 4, self.caps.set_cap(TermCap::Sixel) }
                index += 1;
                value = 0;
            } else if byte.is_ascii_digit() {
                value = value.saturating_mul(10).saturating_add((byte - b'0') as u32);
            }
        }}
    }
    /// Reads `ESC [ ? mode ; status $`, before the final `y`.
    ///
    /// Counts as supported the modes that can be set: a status of 0 means unrecognized,
    /// and 4 permanently reset.
    const fn dec_mode(&mut self) {
        let (mut mode, mut status, mut second) = (0u32, 0u8, false);
        whilst! { i in 3..self.len as usize - 1; {
            match self.buf[i] {
                b';' => second = true,
                b @ b'0'..=b'9' if second => status = status.saturating_mul(10).saturating_add(b - b'0'),
                b @ b'0'..=b'9' => mode = mode.saturating_mul(10).saturating_add((b - b'0') as u32),
                _ => return,
            }
        }}
        is! { status == 0 || status > 3, return }
        let cap = match mode {
            1000 => TermCap::Mouse,
            1002 => TermCap::MouseDrag,
            1003 => TermCap::MouseMotion,
            1004 => TermCap::Focus,
            1006 => TermCap::MouseSgr,
            1016 => TermCap::MouseSgrPixels,
            1049 => TermCap::AltScreen,
            2004 => TermCap::BracketedPaste,
            2026 => TermCap::SyncUpdate,
            _ => return,
        };
        self.caps.set_cap(cap);
    }
    /// Reads `ESC _ G … ESC`, before the final `\`.
    const fn kitty(&mut self) {
        const OK: &[u8] = b"Gi=31;OK";
        // ESC _ before, and ESC after
        is! { self.len as usize != OK.len() + 3, return }
        whilst! { i in 0..OK.len(); { is! { self.buf[i + 2] != OK[i], return } }}
        self.caps.set_cap(TermCap::KittyImage);
    }
}

/// What the held bytes are, as far as known.
#[derive(Clone, Copy, Debug)]
enum State {
    Ground,
    /// `ESC`, which isn't stored while held.
    Esc,
    /// `ESC [`
    Csi,
    /// `ESC [ ?`
    CsiPrivate,
    /// `ESC _`
    Apc,
    /// `ESC _ G`
    ApcBody,
    /// `ESC _ G … ESC`
    ApcEsc,
}

#[cfg(all(test, feature = "std"))]
mod _test {
    use super::*;
    use std::vec::Vec;

    /// Feeds all the bytes, finishing if the probe isn't done, and returns what's given back.
    fn run(probe: &mut TermProbe, bytes: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        for &byte in bytes {
            out.extend_from_slice(probe.feed(byte));
        }
        if !probe.is_done() {
            out.extend_from_slice(probe.finish());
        }
        out
    }
    fn probe() -> TermProbe {
        TermProbe::new(TermCaps::ANSI_BASE)
    }

    #[test]
    fn replies() {
        let mut p = probe();
        let out = run(
            &mut p,
            b"\x1b[?1000;2$y\x1b[?1002;1$y\x1b[?1003;0$y\x1b[?1006;3$y\x1b[?1016;2$y\x1b[?1004;2$y\
\x1b[?2004;2$y\x1b[?1049;2$y\x1b[?2026;2$y\x1b[?0u\x1b_Gi=31;OK\x1b\\\x1b[?62;4;22c",
        );
        assert!(out.is_empty());
        let c = p.caps();
        for cap in [
            TermCap::Mouse,
            TermCap::MouseDrag,
            TermCap::MouseSgr,
            TermCap::MouseSgrPixels,
            TermCap::Focus,
            TermCap::BracketedPaste,
            TermCap::AltScreen,
            TermCap::SyncUpdate,
            TermCap::Sixel,
            TermCap::KittyKeyboard,
            TermCap::KittyImage,
            TermCap::QueryDeviceAttrs,
            TermCap::Keyboard,
            TermCap::Ansi,
        ] {
            assert!(c.has(cap), "{cap:?}");
        }
        assert!(!c.has(TermCap::MouseMotion));
    }
    #[test]
    fn permanently_reset_modes() {
        let mut p = probe();
        assert!(run(&mut p, b"\x1b[?1016;4$y\x1b[?2026;0$y\x1b[?62c").is_empty());
        assert!(!p.caps().has(TermCap::MouseSgrPixels));
        assert!(!p.caps().has(TermCap::SyncUpdate));
        assert!(!p.caps().has(TermCap::KittyKeyboard));
    }
    #[test]
    fn refusals() {
        let mut p = probe();
        assert!(run(&mut p, b"\x1b_Gi=31;ENOTSUPPORTED:no\x1b\\\x1b[?64;14;44c").is_empty());
        assert!(!p.caps().has(TermCap::KittyImage));
        // neither the class 64 nor 14 or 44 mean sixel
        assert!(!p.caps().has(TermCap::Sixel));
    }
    #[test]
    fn typed_input_is_given_back() {
        const TYPED: &[&[u8]] = &[
            b"a",
            "\u{f1}".as_bytes(),
            b"\r",
            b"\x1b[A",
            b"\x1b[1;5C",
            b"\x1b[97;5u",
            b"\x1bOP",
            b"\x1bx",
            b"\x1b[<0;10;5M",
            b"\x1b[12;40R",
            b"\x1b_q",
        ];
        for typed in TYPED {
            let mut p = probe();
            let mut bytes = typed.to_vec();
            bytes.extend_from_slice(b"\x1b[?1006;2$y");
            bytes.extend_from_slice(typed);
            bytes.extend_from_slice(b"\x1b[?62c");
            assert_eq!(run(&mut p, &bytes), [*typed, *typed].concat());
            assert!(p.caps().has(TermCap::MouseSgr));
        }
    }
    #[test]
    fn escape_before_a_reply() {
        for typed in [&b"\x1b"[..], b"\x1b\x1b", b"\x1b[", b"\x1b[?12"] {
            let mut p = probe();
            let mut bytes = typed.to_vec();
            bytes.extend_from_slice(b"\x1b[?62;4c");
            assert_eq!(run(&mut p, &bytes), typed);
            assert!(p.caps().has(TermCap::Sixel));
        }
    }
    #[test]
    fn silence() {
        for typed in [
            &b""[..],
            b"\x1b",
            b"\x1b[",
            b"\x1b[?1",
            b"\x1b_Gx",
            b"\x1b_Gx\x1b",
            b"\x1b_Gx\x1by",
            b"\x1b_Gx\x1b\x1b",
        ] {
            let mut p = probe();
            assert_eq!(run(&mut p, typed), typed);
            assert!(p.is_done());
            assert_eq!(p.caps(), TermCaps::ANSI_BASE);
            assert_eq!(p.feed(0x1b), b"\x1b");
        }
    }
    #[test]
    fn overlong_sequences_are_given_back() {
        for start in [&b"\x1b[?"[..], b"\x1b_G"] {
            let mut p = probe();
            let mut bytes = start.to_vec();
            bytes.resize(3 * CAP, b'1');
            assert_eq!(run(&mut p, &bytes), bytes);
        }
    }
}
