//
//! Defines [`TermInputParser`].
//

use crate::{_impl_init, EventKind, Key, KeyMods, TermInputState, TermParsed};

#[doc = crate::_tags!(term event parser)]
/// Parses terminal input bytes into normalized events.
#[doc = crate::_doc_meta!{
    location("sys/os/term", struct TermInputParser),
    test_size_of2(TermInputParser = 35 align 1; niche Option),
}]
/// `TermInputParser` is a byte-fed state machine. It accepts ordinary bytes,
/// UTF-8 text, and terminal escape sequences, returning an [`EventKind`] when
/// a complete input event has been recognized.
///
/// It is intentionally independent from any concrete terminal backend. Linux,
/// Windows, web-terminal, pseudo-terminal, and test backends can all feed bytes
/// into the same parser.
///
/// # Public output
/// The public [`feed`][Self::feed] method returns only normalized user-facing events.
///
/// Terminal replies used for probing capabilities are parsed internally
/// and are exposed only inside the crate.
///
/// # Pending input
/// The parser does no I/O and keeps no time, so the host decides when input is over.
///
/// A lone `ESC` byte is ambiguous: it may be the Escape key, or it may begin a
/// longer escape sequence. A host can resolve it with
/// [`flush_escape`][Self::flush_escape] as soon as no more bytes are ready.
///
/// Longer sequences can arrive split, and some are also typed, like Alt+`[`.
/// While [`is_pending`][Self::is_pending] a host should wait longer for the next byte,
/// and then call [`flush`][Self::flush].
///
/// ```
/// # use devela::{Key, TermInputParser};
/// let mut parser = TermInputParser::new();
/// assert!(parser.feed(0x1B).is_none() && parser.feed(b'[').is_none());
/// assert!(parser.is_pending() && !parser.is_pending_escape());
///
/// // nothing else arrives in time
/// let event = parser.flush().unwrap();
/// let key = event.some_key().unwrap();
/// assert_eq!(key.semantic, Key::Char('['));
/// assert!(!parser.is_pending());
/// ```
///
/// # Supported seed grammar
/// The first parser layer recognizes:
/// - printable ASCII
/// - UTF-8 scalar values
/// - Enter, Tab, Backspace, Escape
/// - basic Control-letter combinations
/// - keys pressed with Alt, received as `ESC` followed by the key
/// - common CSI navigation, editing and function keys, with their modifiers
/// - keys in the Kitty keyboard protocol
/// - cursor-position and device-attribute replies, internally
///
/// # Kitty keyboard protocol
/// Terminals only use it when asked, like with [`TermMode::KITTY_KEYBOARD_ALL`],
/// and then the events also have:
/// - releases and repetitions, in [`EventKey::state`][crate::EventKey::state].
/// - modifiers pressed on their own, and keypad and media keys.
/// - the physical key, when the terminal reports it.
///
/// Releases don't include the text, so their semantic key can differ
/// from the one of the press. Compare the physical keys instead.
///
/// [`TermMode::KITTY_KEYBOARD_ALL`]: crate::TermMode::KITTY_KEYBOARD_ALL
///
/// ```
/// # use devela::{Key, KeyState, TermInputParser};
/// let mut parser = TermInputParser::new();
/// // Shift+7 in a Spanish keyboard, and its release
/// let events: Vec<_> = b"\x1b[55:47;2;47u\x1b[55:47;2:3u"
///     .iter().filter_map(|&byte| parser.feed(byte)).collect();
/// let [press, release] = [&events[0], &events[1]].map(|e| *e.some_key().unwrap());
/// assert_eq!([press.semantic, press.physical], [Key::Char('/'), Key::Digit7]);
/// assert!(press.mods.has_shift() && press.state == KeyState::Press);
/// assert_eq!([release.physical, press.physical], [Key::Digit7; 2]);
/// assert_eq!(release.state, KeyState::Release);
/// ```
///
/// # Terminal limits
///
/// Terminal input is normalized from the byte stream reported by the active
/// terminal emulator. Some information may be unavailable because terminals
/// often reserve key or mouse combinations for selection, menus, shortcuts, or
/// scrollback behavior before the application receives them.
///
/// In SGR mouse mode, terminal reports can encode Shift, Alt/Meta, and Control
/// modifier bits. `TermInputParser` preserves those bits when present, but
/// applications should not assume every terminal will report every modifier
/// combination. In particular, Shift-click and Control-click are commonly
/// intercepted or repurposed by terminal emulators.
#[derive(Clone, Debug, Default)]
pub struct TermInputParser {
    pub(super) state: TermInputState,
    pub(super) paste: bool,
}
_impl_init! { Self::new() => TermInputParser }

impl TermInputParser {
    /// Returns a new parser in the ground state.
    #[must_use]
    pub const fn new() -> Self {
        Self { state: TermInputState::Ground, paste: false }
    }

    /// Feeds one byte into the parser.
    ///
    /// Returns `Some(EventKind)` when the byte completes a user-facing event.
    ///
    /// Returns `None` while a multi-byte sequence is still pending, or when the
    /// completed sequence is an internal terminal reply.
    ///
    /// An `ESC` ends an incomplete sequence and starts a new one.
    //
    // NOTE: not const because it discards `TermParsed`,
    // whose event path may carry non-const-drop event payloads.
    pub fn feed(&mut self, byte: u8) -> Option<EventKind> {
        match self.feed_parsed(byte) {
            TermParsed::Event(ev) => Some(ev),
            _ => None,
        }
    }

    #[cfg(not(feature = "alloc"))]
    #[cfg_attr(nightly_doc, doc(cfg(not(feature = "alloc"))))]
    /// Feeds one byte into the parser in const contexts.
    ///
    /// This is only available without `alloc`,
    /// because alloc-enabled events may contain owned values with destructors.
    pub const fn feed_const(&mut self, byte: u8) -> Option<EventKind> {
        match self.feed_parsed(byte) {
            TermParsed::Event(ev) => Some(ev),
            _ => None,
        }
    }

    /// Returns whether the parser is waiting for the rest of a sequence.
    #[must_use]
    pub const fn is_pending(&self) -> bool {
        !matches!(self.state, TermInputState::Ground)
    }
    /// Returns whether the parser is holding a lone `ESC`.
    #[must_use]
    pub const fn is_pending_escape(&self) -> bool {
        matches!(self.state, TermInputState::Esc)
    }

    /// Ends any pending sequence, after the host has waited for it long enough.
    ///
    /// Returns the Escape key for a lone `ESC`, and Alt+`[` or Alt+`O`
    /// for the two introducers on their own.
    /// Anything else that is incomplete gets discarded, returning `None`.
    pub const fn flush(&mut self) -> Option<EventKind> {
        let alt = match self.state {
            TermInputState::Esc => return self.flush_escape(),
            TermInputState::Csi { len: 0, .. } => Some('['),
            TermInputState::Ss3 => Some('O'),
            _ => None,
        };
        self.state = TermInputState::Ground;
        match alt {
            Some(c) => {
                let mut mods = KeyMods::new();
                mods.set_alt();
                Some(Self::modified_key(Key::Char(c), mods))
            }
            None => None,
        }
    }

    /// Flushes a pending lone `ESC` as an Escape key press.
    ///
    /// Returns `None` unless the parser is currently waiting after an `ESC` byte.
    ///
    /// This is needed because terminal escape sequences
    /// and the Escape key share the same leading byte.
    pub const fn flush_escape(&mut self) -> Option<EventKind> {
        if matches!(self.state, TermInputState::Esc) {
            self.state = TermInputState::Ground;
            Some(Self::key(Key::Escape))
        } else {
            None
        }
    }
}
