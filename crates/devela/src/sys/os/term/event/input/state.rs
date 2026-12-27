//
//! Internal state items for `TermInputParser`:
//! [`TermInputState`], [`TermParsed`], [`TermParsedCsi`], [`TermReply`], [`TermDecModeStatus`].
//

use crate::{_impl_init, EventKind, EventMouse, EventWheel, EventWindow, Key, KeyMods, Position2};

crate::test_size_of!(TermInputState = 18 | 144);
/// Internal parser state.
#[derive(Clone, Debug, Default)]
pub(crate) enum TermInputState {
    #[doc = crate::_tags!(init)]
    /// No partial sequence is active.
    #[default]
    Ground,
    /// A single `ESC` byte has been received.
    Esc,
    /// An SS3 sequence introduced by `ESC O` is waiting for its final byte.
    Ss3,
    /// A CSI sequence introduced by `ESC [` is being collected.
    Csi { buf: [u8; 16], len: u8 },
    /// A UTF-8 scalar is being collected, typed with Alt if `alt`.
    Utf8 { buf: [u8; 4], len: u8, need: u8, alt: bool },
}
impl TermInputState {
    /// Starts collecting a UTF-8 scalar of `need` bytes.
    pub(super) const fn utf8(first: u8, need: u8) -> Self {
        Self::Utf8 { buf: [first, 0, 0, 0], len: 1, need, alt: false }
    }
}
_impl_init! { Self::Ground => TermInputState }

#[cfg(not(feature = "alloc"))]
crate::test_size_of!(TermParsed = 36 | 288);
#[cfg(feature = "alloc")]
crate::test_size_of!(TermParsed = 40 | 320);
/// Internal parser result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TermParsed {
    /// A normalized user-facing event.
    Event(EventKind),
    /// A terminal reply, usually produced by a query sequence.
    Reply(TermReply),
    /// The current sequence is valid so far but incomplete.
    Pending,
    /// The sequence is invalid, unsupported, or intentionally unrecognized.
    Unknown,
}

crate::test_size_of!(TermParsedCsi = 20 | 160);
/// Const-safe CSI parser result.
///
/// Keeps CSI dispatch free of drop-bearing event types
/// until the final conversion to [`TermParsed`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TermParsedCsi {
    /// No CSI match; continue with the next parser layer.
    Continue,
    /// The sequence was handled, but produced no user-facing event.
    Pending,
    /// A keyboard event.
    Key(Key),
    /// A keyboard event with modifiers.
    ModifiedKey(Key, KeyMods),
    /// A mouse event.
    Mouse(EventMouse),
    /// A wheel event.
    Wheel(EventWheel),
    /// Terminal focus was gained.
    FocusGained,
    /// Terminal focus was lost.
    FocusLost,
    /// An internal terminal reply.
    Reply(TermReply),
    /// A complete but unsupported CSI sequence.
    Unknown,
}
impl TermParsedCsi {
    /// Converts this handled CSI result into the general parser result.
    ///
    /// `Continue` maps to `Unknown`; callers should normally handle it before conversion.
    pub(super) const fn to_term_parsed(self) -> TermParsed {
        match self {
            TermParsedCsi::Continue => TermParsed::Unknown,
            TermParsedCsi::Pending => TermParsed::Pending,
            TermParsedCsi::Key(key) => TermParsed::Event(super::TermInputParser::key(key)),
            TermParsedCsi::ModifiedKey(key, mods) => {
                TermParsed::Event(super::TermInputParser::modified_key(key, mods))
            }
            TermParsedCsi::Mouse(mouse) => TermParsed::Event(EventKind::Mouse(mouse)),
            TermParsedCsi::Wheel(wheel) => TermParsed::Event(EventKind::Wheel(wheel)),
            TermParsedCsi::FocusGained => {
                TermParsed::Event(EventKind::Window(EventWindow::FocusGained))
            }
            TermParsedCsi::FocusLost => {
                TermParsed::Event(EventKind::Window(EventWindow::FocusLost))
            }
            TermParsedCsi::Reply(reply) => TermParsed::Reply(reply),
            TermParsedCsi::Unknown => TermParsed::Unknown,
        }
    }
}

crate::test_size_of!(TermReply = 6 | 48);
/// Terminal reply parsed from the input stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TermReply {
    /// Cursor-position report: `ESC [ row ; col R`.
    ///
    /// The position is in terminal cells, meaning x = column and y = row.
    CursorPosition(Position2<u16>),
    /// Device-attributes reply: `ESC [ ... c`.
    DeviceAttributes,
    /// DEC private mode report: `ESC [ ? mode ; status $ y`.
    DecPrivateMode { mode: u16, status: TermDecModeStatus },
}

///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum TermDecModeStatus {
    NotRecognized = 0,
    Set = 1,
    Reset = 2,
    PermanentlySet = 3,
    PermanentlyReset = 4,
}
impl TermDecModeStatus {
    pub(crate) const fn from_u16(value: u16) -> Option<Self> {
        match value {
            0 => Some(Self::NotRecognized),
            1 => Some(Self::Set),
            2 => Some(Self::Reset),
            3 => Some(Self::PermanentlySet),
            4 => Some(Self::PermanentlyReset),
            _ => None,
        }
    }
    // pub(crate) const fn is_set(self) -> bool {
    //     matches!(self, Self::Set | Self::PermanentlySet)
    // }
}
