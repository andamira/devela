//
//! Applying the items of the output of a program.
//
// TOC
// - impl public methods
// - impl escape sequences
// - impl control sequences
// - impl cursor
// - impl modes
// - impl styles
// - impl replies

use super::define::{Cursor, REPLIES};
use crate::{Digits, TermColor, TermPen, TermScreen, TermScreenCell, TermScreenMode, TermStyle};
use crate::{TermOutput, TermOutputCsi, TermelText, is};

#[rustfmt::skip]
impl<T: TermelText, S> TermScreen<T, S>
where S: AsRef<[TermScreenCell<T>]> + AsMut<[TermScreenCell<T>]> {
    /// Applies an item of the output of a program.
    ///
    /// The unknown ones, and the strings, have no effect.
    pub fn apply(&mut self, output: TermOutput<'_>) {
        match output {
            TermOutput::Print(c) => self.print(c),
            TermOutput::Control(byte) => self.control(byte),
            TermOutput::Esc { intermediate, action } => self.esc(intermediate, action),
            TermOutput::Csi(csi) => self.csi(csi),
            TermOutput::Osc(_) | TermOutput::Dcs(_) | TermOutput::Apc(_) => {}
        }
    }

    fn control(&mut self, byte: u8) {
        match byte {
            0x08 => self.move_to_x(self.cursor.x.saturating_sub(1)),
            b'\t' => self.tab(1),
            b'\n' | 0x0B | 0x0C => {
                self.index();
                is! { self.modes.has_newline(), self.cursor.x = 0 }
            }
            b'\r' => self.move_to_x(0),
            0x0E => self.cursor.charset = 1,
            0x0F => self.cursor.charset = 0,
            _ => {}
        }
    }

    /* escape sequences */

    fn esc(&mut self, intermediate: u8, action: u8) {
        match (intermediate, action) {
            (0, b'7') => self.save_cursor(),
            (0, b'8') => self.restore_cursor(),
            (0, b'=') => self.modes.set_app_keypad(),
            (0, b'>') => self.modes.unset_app_keypad(),
            (0, b'D') => self.index(),
            (0, b'E') => { self.index(); self.cursor.x = 0; }
            (0, b'H') => {
                let x = self.cursor.x;
                is! { x < 256, self.tabs[x / 32] |= 1 << (x % 32) }
            }
            (0, b'M') => self.reverse_index(),
            (0, b'c') => self.reset(),
            (b'#', b'8') => { self.alignment_test(); self.move_to(0, 0); }
            (b'(', set) => self.cursor.graphics[0] = set == b'0',
            (b')', set) => self.cursor.graphics[1] = set == b'0',
            _ => {}
        }
    }

    /* control sequences */

    fn csi(&mut self, csi: TermOutputCsi<'_>) {
        let (x, y) = (self.cursor.x, self.cursor.y);
        let (width, height) = (self.width(), self.height());
        let (top, bottom) = self.region;
        // The first parameter as a count, and as a position from 1.
        let n = csi.param_or(0, 1) as usize;
        let pos = n - 1;

        match (csi.marker(), csi.intermediate(), csi.action()) {
            // cursor
            (0, 0, b'A') => self.move_to_y(y.saturating_sub(n).max(is! { y >= top, top, 0 })),
            (0, 0, b'B' | b'e') => self.move_down(n),
            (0, 0, b'C' | b'a') => self.move_to_x(x.saturating_add(n)),
            (0, 0, b'D') => self.move_to_x(x.saturating_sub(n)),
            (0, 0, b'E') => { self.move_down(n); self.cursor.x = 0; }
            (0, 0, b'F') => {
                self.move_to(0, y.saturating_sub(n).max(is! { y >= top, top, 0 }));
            }
            (0, 0, b'G' | b'`') => self.move_to_x(pos),
            (0, 0, b'H' | b'f') => self.address(csi.param_or(1, 1) as usize - 1, pos),
            (0, 0, b'd') => self.address(x, pos),
            (0, 0, b'I') => self.tab(n),
            (0, 0, b'Z') => self.tab_back(n),
            (0, 0, b's') => self.save_cursor(),
            (0, 0, b'u') => self.restore_cursor(),
            (0, b' ', b'q') => {
                let shape = csi.param_or(0, 0);
                self.shape = is! { shape <= 6, shape as u8, 0 };
            }

            // erase: after a full line there's nothing to its right
            (0 | b'?', 0, b'J') => match csi.param_or(0, 0) {
                0 => {
                    is! { !self.cursor.full, self.erase(y, x, width) }
                    self.erase_rows(y + 1, height);
                }
                1 => { self.erase_rows(0, y); self.erase(y, 0, x + 1); }
                2 => self.erase_rows(0, height),
                _ => {} // 3 erases the lines that scrolled out, which aren't kept
            }
            (0 | b'?', 0, b'K') => match csi.param_or(0, 0) {
                0 if self.cursor.full => {}
                0 => self.erase(y, x, width),
                1 => self.erase(y, 0, x + 1),
                2 => self.erase(y, 0, width),
                _ => {}
            }
            (0, 0, b'X') => {
                self.cursor.full = false;
                self.erase(y, x, x.saturating_add(n).min(width));
            }

            // edit
            (0, 0, b'@') => { self.cursor.full = false; self.insert_cells(n); }
            (0, 0, b'P') => { self.cursor.full = false; self.delete_cells(n); }
            (0, 0, b'L') if top <= y && y <= bottom => {
                self.scroll_down(y, bottom, n);
                self.move_to_x(0);
            }
            (0, 0, b'M') if top <= y && y <= bottom => {
                self.scroll_up(y, bottom, n);
                self.move_to_x(0);
            }
            (0, 0, b'S') => self.scroll_up(top, bottom, n),
            // With more parameters it's an obsolete kind of mouse report.
            (0, 0, b'T') if csi.params().len() <= 1 => self.scroll_down(top, bottom, n),
            (0, 0, b'b') => if let Some(c) = self.last {
                // The text it could add past a full screen would be the same.
                for _ in 0..n.min(self.grid.len()) { self.print_plain(c); }
            }

            // settings
            (0, 0, b'g') => match csi.param_or(0, 0) {
                0 if x < 256 => self.tabs[x / 32] &= !(1 << (x % 32)),
                3 => self.tabs = [0; 8],
                _ => {}
            }
            (0, 0, b'm') => self.style(csi),
            (0, 0, b'r') => {
                let last = csi.param_or(1, u16::MAX) as usize;
                let last = last.min(height) - 1;
                if pos < last {
                    self.region = (pos, last);
                    self.address(0, 0);
                }
            }
            (0, 0, action @ (b'h' | b'l')) => for &number in csi.params() {
                if let Some(mode) = ansi_mode(number) { self.set_mode(mode, action == b'h'); }
            }
            (b'?', 0, action @ (b'h' | b'l')) => for &number in csi.params() {
                self.dec_mode(number, action == b'h');
            }
            (0, b'!', b'p') => self.soft_reset(),

            // queries
            (0, 0, b'n') => match csi.param_or(0, 0) {
                5 => self.reply(b"\x1b[", &[0], b"n"),
                6 => {
                    let y = y - is! { self.modes.has_origin(), top, 0 };
                    self.reply(b"\x1b[", &[y + 1, x + 1], b"R");
                }
                _ => {}
            }
            // A VT220 with colors.
            (0, 0, b'c') if csi.param_or(0, 0) == 0 => self.reply(b"\x1b[?", &[62, 22], b"c"),
            (b'>', 0, b'c') if csi.param_or(0, 0) == 0 => self.reply(b"\x1b[>", &[1, 0, 0], b"c"),
            (marker @ (0 | b'?'), b'$', b'p') => {
                let number = csi.param_or(0, 0);
                let mode = is! { marker == 0, ansi_mode(number), TermScreenMode::from_dec(number) };
                let status = match mode {
                    None => 0,
                    Some(mode) => is! { self.modes.has(mode), 1, 2 },
                };
                let start: &[u8] = is! { marker == 0, b"\x1b[", b"\x1b[?" };
                self.reply(start, &[number as usize, status], b"$y");
            }
            (0, 0, b't') if csi.param_or(0, 0) == 18 => {
                self.reply(b"\x1b[", &[8, height, width], b"t");
            }
            _ => {}
        }
    }
    /// Prints a scalar that has already been translated from its character set.
    fn print_plain(&mut self, c: char) {
        let graphics = core::mem::take(&mut self.cursor.graphics);
        self.print(c);
        self.cursor.graphics = graphics;
    }

    /* cursor */

    fn move_to(&mut self, x: usize, y: usize) {
        self.cursor.x = x.min(self.width() - 1);
        self.cursor.y = y.min(self.height() - 1);
        self.cursor.full = false;
    }
    fn move_to_x(&mut self, x: usize) { self.move_to(x, self.cursor.y); }
    fn move_to_y(&mut self, y: usize) { self.move_to(self.cursor.x, y); }
    /// Moves the cursor down, without leaving the scrolling region if it's inside.
    fn move_down(&mut self, n: usize) {
        let (y, bottom) = (self.cursor.y, self.region.1);
        self.move_to_y(y.saturating_add(n).min(is! { y <= bottom, bottom, usize::MAX }));
    }
    /// Moves the cursor to a position given by the program.
    fn address(&mut self, x: usize, y: usize) {
        let (top, bottom) = self.region;
        let y = is! { self.modes.has_origin(), y.saturating_add(top).min(bottom), y };
        self.move_to(x, y);
    }

    fn is_tab(&self, x: usize) -> bool {
        is! { x < 256, self.tabs[x / 32] & 1 << (x % 32) != 0, x.is_multiple_of(8) }
    }
    fn tab(&mut self, n: usize) {
        let (mut x, last) = (self.cursor.x, self.width() - 1);
        for _ in 0..n {
            is! { x >= last, break }
            x += 1;
            while x < last && !self.is_tab(x) { x += 1; }
        }
        self.move_to_x(x);
    }
    fn tab_back(&mut self, n: usize) {
        let mut x = self.cursor.x;
        for _ in 0..n {
            is! { x == 0, break }
            x -= 1;
            while x > 0 && !self.is_tab(x) { x -= 1; }
        }
        self.move_to_x(x);
    }

    fn save_cursor(&mut self) {
        self.saved[0] = Cursor { origin: self.modes.has_origin(), ..self.cursor };
    }
    fn restore_cursor(&mut self) {
        self.cursor = self.saved[0];
        self.modes.set_origin_if(self.cursor.origin);
        is! { !self.cursor.origin, self.modes.unset_origin() }
    }

    /* modes */

    fn set_mode(&mut self, mode: TermScreenMode, set: bool) {
        is! { set, self.modes.insert(mode), self.modes.remove(mode) }
    }
    fn dec_mode(&mut self, number: u16, set: bool) {
        match number {
            // The size is never changed, but the rest of what comes with it is done.
            3 if self.columns => {
                self.region = (0, self.height() - 1);
                self.erase_rows(0, self.height());
                self.move_to(0, 0);
            }
            40 => self.columns = set,
            47 => self.alt_screen(set),
            1047 => {
                is! { !set && self.modes.has_alt_screen(), self.erase_rows(0, self.height()) }
                self.alt_screen(set);
            }
            1048 => is! { set, self.save_cursor(), self.restore_cursor() },
            1049 if set == self.modes.has_alt_screen() => {}
            1049 if set => {
                self.save_cursor();
                self.alt_screen(true);
                self.erase_rows(0, self.height());
            }
            1049 => { self.alt_screen(false); self.restore_cursor(); }
            _ => if let Some(mode) = TermScreenMode::from_dec(number) {
                self.set_mode(mode, set);
                is! { mode == TermScreenMode::ORIGIN, self.address(0, 0) }
                is! { mode == TermScreenMode::WRAP && !set, self.cursor.full = false }
            }
        }
    }
    /// Shows the alternate screen, or the main one.
    fn alt_screen(&mut self, set: bool) {
        is! { self.modes.has_alt_screen() == set, return }
        core::mem::swap(&mut self.grid, &mut self.hidden);
        self.saved.swap(0, 1);
        self.set_mode(TermScreenMode::ALT_SCREEN, set);
        self.damage_all();
    }
    /// Resets the state that programs may leave changed, without touching the text.
    pub(super) fn soft_reset(&mut self) {
        let kept = self.modes & (TermScreenMode::ALT_SCREEN | TermScreenMode::INPUT);
        self.modes = (kept | TermScreenMode::DEFAULT)
            .without(TermScreenMode::APP_CURSOR | TermScreenMode::APP_KEYPAD);
        self.region = (0, self.height() - 1);
        self.cursor = Cursor { x: self.cursor.x, y: self.cursor.y, ..Cursor::HOME };
        self.saved[0] = Cursor::HOME;
        self.shape = 0;
    }

    /* styles */

    fn style(&mut self, csi: TermOutputCsi<'_>) {
        use TermStyle as Style;
        let (params, pen) = (csi.params(), &mut self.cursor.pen);
        is! { params.is_empty(), { *pen = TermPen::PLAIN; return; } }
        let mut i = 0;
        while i < params.len() {
            let (mut style, mut colors) = (*pen.style(), *pen.colors());
            // The parameters after this one: its subparameters, or else all the rest.
            let mut subs = 0;
            while csi.is_subparam(i + 1 + subs) { subs += 1; }
            let next = &params[i + 1..];
            let mut used = subs;
            match params[i] {
                0 => { style = Style::new(); colors = *TermPen::PLAIN.colors(); }
                1 => style.insert(Style::BOLD),
                2 => style.insert(Style::DIM),
                3 => style.insert(Style::ITALIC),
                4 if subs > 0 && next[0] == 0 => style.remove(Style::UNDERLINE),
                4 | 21 => style.insert(Style::UNDERLINE),
                5 | 6 => style.insert(Style::BLINK),
                7 => style.insert(Style::INVERSE),
                8 => style.insert(Style::HIDDEN),
                9 => style.insert(Style::CROSSED),
                22 => style.remove(Style::BOLD | Style::DIM),
                23 => style.remove(Style::ITALIC),
                24 => style.remove(Style::UNDERLINE),
                25 => style.remove(Style::BLINK),
                27 => style.remove(Style::INVERSE),
                28 => style.remove(Style::HIDDEN),
                29 => style.remove(Style::CROSSED),
                n @ (30..=37 | 90..=97) => colors.set_fg(TermColor::indexed(basic_color(n))),
                n @ (40..=47 | 100..=107) => colors.set_bg(TermColor::indexed(basic_color(n - 10))),
                39 => colors.set_fg(TermColor::DEFAULT),
                49 => colors.set_bg(TermColor::DEFAULT),
                n @ (38 | 48 | 58) => {
                    let (color, len) = is! { subs > 0,
                        (sub_color(&next[..subs]), subs), extended_color(next) };
                    used = len;
                    match (n, color) {
                        (38, Some(color)) => colors.set_fg(color),
                        (48, Some(color)) => colors.set_bg(color),
                        _ => {} // 58 is the color of the underline
                    }
                }
                _ => {}
            }
            *pen = TermPen::new(style, colors);
            i += 1 + used;
        }
    }

    /* replies */

    /// Adds a reply, if it fits.
    fn reply(&mut self, start: &[u8], params: &[usize], end: &[u8]) {
        let (mut buf, mut len) = ([0; REPLIES], 0);
        let mut push = |bytes: &[u8]| {
            buf[len..len + bytes.len()].copy_from_slice(bytes);
            len += bytes.len();
        };
        push(start);
        for (i, &param) in params.iter().enumerate() {
            let mut digits = [0; 20];
            let count = Digits(param).write_digits10(&mut digits, 0);
            is! { i > 0, push(b";") }
            push(&digits[..count]);
        }
        push(end);
        if let Some(free) = self.replies.get_mut(self.replies_len..self.replies_len + len) {
            free.copy_from_slice(&buf[..len]);
            self.replies_len += len;
        }
    }
}

/// Returns the ANSI mode with the given number, if it's known.
const fn ansi_mode(number: u16) -> Option<TermScreenMode> {
    match number {
        4 => Some(TermScreenMode::INSERT),
        20 => Some(TermScreenMode::NEWLINE),
        _ => None,
    }
}

/// Returns the palette index of the foreground color `n`, in `30..=37` or `90..=97`.
const fn basic_color(n: u16) -> u8 {
    (is! { n >= 90, n - 90 + 8, n - 30 }) as u8
}
/// Returns the color of `5;index` or `2;r;g;b`, and how many parameters it took.
const fn extended_color(params: &[u16]) -> (Option<TermColor>, usize) {
    match params {
        [5, index, ..] => (index_color(*index), 2),
        [2, r, g, b, ..] => (rgb_color(*r, *g, *b), 4),
        _ => (None, params.len()), // incomplete or unknown, so the rest can't be trusted
    }
}
/// Returns the color of `5:index`, `2:space:r:g:b` or `2:r:g:b`.
const fn sub_color(params: &[u16]) -> Option<TermColor> {
    match params {
        [5, index, ..] => index_color(*index),
        [2, r, g, b] | [2, _, r, g, b, ..] => rgb_color(*r, *g, *b),
        _ => None,
    }
}
const fn index_color(index: u16) -> Option<TermColor> {
    is! { index < 256, Some(TermColor::indexed(index as u8)), None }
}
const fn rgb_color(r: u16, g: u16, b: u16) -> Option<TermColor> {
    is! { r < 256 && g < 256 && b < 256, Some(TermColor::rgb([r as u8, g as u8, b as u8])), None }
}
