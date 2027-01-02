//
//! Defines [`TermScreenMode`].
//

use crate::{Digits, NotEnoughSpace, TermRenderer, is, whilst};

crate::set! {
    #[doc = crate::_tags!(term set)]
    /// The modes a program has set in its [`TermScreen`][crate::TermScreen].
    #[doc = crate::_doc_meta!{
        location("sys/os/term", struct TermScreenMode),
        test_size_of2(TermScreenMode = 4 align 4; niche !Option),
    }]
    /// The screen follows the ones about drawing by itself. The [`INPUT`][Self::INPUT] ones
    /// change what the program expects to receive, which is up to who sends it the input.
    ///
    /// If that's an outer terminal, giving it the same modes with
    /// [`TermRenderer::try_screen_modes`] makes it send the input as the program expects it.
    #[must_use]
    pub struct TermScreenMode(u32) {
        /* input */

        /// The arrow keys send `ESC O` instead of `ESC [`.
        APP_CURSOR = 0;
        /// The numeric keypad sends application sequences.
        APP_KEYPAD = 1;
        /// Pasted text is sent between marks.
        BRACKETED_PASTE = 2;
        /// Gaining and losing the focus is reported.
        FOCUS_EVENTS = 3;
        /// Mouse button presses and releases are reported.
        MOUSE = 4;
        /// Mouse motion is reported too, while holding a button.
        MOUSE_DRAG = 5;
        /// All mouse motion is reported.
        MOUSE_MOTION = 6;
        /// Mouse reports use the SGR encoding, in cells.
        MOUSE_SGR = 7;
        /// Mouse reports use the SGR encoding, in pixels.
        MOUSE_SGR_PIXELS = 8;

        /// All the modes about reporting the mouse.
        MOUSE_ALL = 4..=8;
        /// All the modes that affect the input of the program.
        INPUT = 0..=8;

        /* screen */

        /// The cursor is visible.
        CURSOR_VISIBLE = 16;
        /// The text continues in the next line past the last column.
        WRAP = 17;
        /// The text printed moves the rest of the line instead of replacing it.
        INSERT = 18;
        /// A line feed also returns to the first column.
        NEWLINE = 19;
        /// The cursor is addressed from the scrolling region, and stays inside.
        ORIGIN = 20;
        /// The alternate screen is shown.
        ALT_SCREEN = 21;
        /// The program is in the middle of updating the screen.
        ///
        /// Whoever shows the screen should wait until it finishes,
        /// though not for long, in case it never does.
        SYNC_UPDATE = 22;
    }
    impl {
        /// The modes of a new screen.
        pub const DEFAULT: Self = Self::CURSOR_VISIBLE.with(Self::WRAP);

        /// Returns the mode with the given DEC private number, if it's known.
        #[must_use]
        pub const fn from_dec(number: u16) -> Option<Self> {
            Some(match number {
                47 | 1047 => Self::ALT_SCREEN,
                _ => {
                    whilst! { i in 0..DEC_MODES.len(); {
                        is! { DEC_MODES[i].0 == number, return Some(DEC_MODES[i].1) }
                    }}
                    return None;
                }
            })
        }
    }
}

/// The numbers of the DEC private modes.
///
/// The mouse encodings go before the reports, to be set first.
#[rustfmt::skip]
const DEC_MODES: [(u16, TermScreenMode); 13] = [
    (1, TermScreenMode::APP_CURSOR),
    (6, TermScreenMode::ORIGIN),
    (7, TermScreenMode::WRAP),
    (25, TermScreenMode::CURSOR_VISIBLE),
    (1006, TermScreenMode::MOUSE_SGR),
    (1016, TermScreenMode::MOUSE_SGR_PIXELS),
    (1000, TermScreenMode::MOUSE),
    (1002, TermScreenMode::MOUSE_DRAG),
    (1003, TermScreenMode::MOUSE_MOTION),
    (1004, TermScreenMode::FOCUS_EVENTS),
    (1049, TermScreenMode::ALT_SCREEN),
    (2004, TermScreenMode::BRACKETED_PASTE),
    (2026, TermScreenMode::SYNC_UPDATE),
];

/// # Modes of virtual screens
impl<B: AsRef<[u8]> + AsMut<[u8]>> TermRenderer<B> {
    /// Changes the [input modes][TermScreenMode::INPUT] of this terminal from the ones
    /// in `from` to the ones in `to`, ignoring the rest.
    ///
    /// The terminal then encodes the input for a [`TermScreen`][crate::TermScreen]
    /// with the modes `to`, so it can be written as is to the program behind it.
    /// Mouse positions only match if the screen is drawn at the origin.
    pub fn try_screen_modes(
        &mut self,
        from: TermScreenMode,
        to: TermScreenMode,
    ) -> Result<&mut Self, NotEnoughSpace> {
        let mut changed = (from ^ to) & TermScreenMode::INPUT;
        if changed.has_app_keypad() {
            self.try_push_bytes(is! { to.has_app_keypad(), b"\x1b=", b"\x1b>" })?;
        }
        // Terminals keep a single mouse mode, so unsetting one unsets the others.
        is! { changed.intersects_mouse_all(), changed |= TermScreenMode::MOUSE_ALL }
        for (modes, set) in [(from, false), (to, true)] {
            for (number, mode) in DEC_MODES {
                is! { changed.has(mode) && modes.has(mode), { self.try_dec_mode(number, set)?; } }
            }
        }
        Ok(self)
    }

    fn try_dec_mode(&mut self, number: u16, set: bool) -> Result<&mut Self, NotEnoughSpace> {
        let mut buf = [0; 5];
        let digits = Digits(number).write_digits10(&mut buf, 0);
        self.try_push_bytes(b"\x1b[?")?;
        self.try_push_bytes(&buf[..digits])?;
        self.try_push_bytes(is! { set, b"h", b"l" })
    }
}
