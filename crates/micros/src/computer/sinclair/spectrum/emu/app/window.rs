//
//! What a window shows, in any platform.
//

use super::host;
use super::{
    fit,
    host::prelude::*,
    info::{SEPARATOR, divide_in, place_status},
    layout::Layout,
    session::Spectrum48Session as Session,
};
use devela::{Duration, Event, EventWindow, FontBitmap, FontBitmapView, Fonts, is};
#[cfg(doc)]
use devela_micros::SpectrumColor;
use devela_micros::{
    ComputerSpectrum48 as S, Spectrum48Change as Change, Spectrum48Host, Spectrum48Picture,
};

/// The colors of the texts, and of what is behind them in the middle of the picture.
const TEXT: u8 = 15;
const DIM: u8 = 7;
const PAPER: u8 = 15;

const FONT: FontBitmapView<'_> = Fonts::TERMIVELA_8_16;
/// The size of a character, in its own dots.
const CHAR: [usize; 2] = [FONT.advance_x() as usize, FONT.line_advance() as usize];

#[doc = crate::_tags!(ui platform)]
/// A window of some platform, for a [`Spectrum48Window`] to be shown in it.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", trait Spectrum48WindowHost),
}]
pub trait Spectrum48WindowHost {
    /// Changes the title of the window.
    fn set_title(&mut self, title: &str);

    /// Shows the last drawing.
    ///
    /// # Errors
    /// Returns an error if it isn't possible any more.
    fn present(&mut self, view: &Spectrum48Window) -> Result<(), String>;

    /// Waits for the next event, no longer than some time, if there's a limit.
    ///
    /// The ones that matter are those of the keys, the gamepads, and the window:
    /// when it has to be closed or drawn again, its new sizes, and the lost focus.
    ///
    /// # Errors
    /// Returns an error if there can't be more events.
    fn wait_event(&mut self, limit: Option<Duration>) -> Result<Option<Event>, String>;
}

#[doc = crate::_tags!(ui)]
/// What a window shows of a session, in pixels with the colors of the machine.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", struct Spectrum48Window),
    #[cfg(target_pointer_width = "32")]
    test_size_of(Spectrum48Window = 76|608; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(Spectrum48Window = 152|1216; niche Option),
}]
///
/// It's enough for a frontend where it's possible to present an image: it includes the
/// texts, and the picture is already enlarged. [`run`][Self::run] does everything
/// over a [`Spectrum48WindowHost`]. Without it, there has to be another one after each
/// [`Spectrum48Change::Layout`][crate::Spectrum48Change::Layout].
pub struct Spectrum48Window {
    size: [usize; 2],
    layout: Layout,
    /// The rows of text for the status.
    status: usize,
    /// The picture in its final size.
    picture: Vec<u8>,
    /// The whole window.
    frame: Vec<u8>,
}
impl Spectrum48Window {
    /// The space around a text, in its own dots.
    const MARGIN: usize = 8;
    /// The characters of the biggest menu, with some space at the sides, over a row of status.
    const PAGE: [usize; 2] = [52, 22 + 1];

    /// The initial size that is better: 3 dots for each pixel, with the border of a television,
    /// and a row for the status.
    pub const SIZE: [u16; 2] =
        [(S::SCREEN_WIDTH + 64) * 3, (S::SCREEN_HEIGHT + 48) * 3 + CHAR[1] as u16 * 2];

    /// Decides the place of everything in a window with some width and height, in dots.
    #[must_use]
    pub fn new([w, h]: [u16; 2], session: &Session<'_>) -> Self {
        let size = [w, h].map(usize::from);
        let layout = Layout::window(session.framing(), size);
        let mut view = Self {
            size,
            layout,
            status: 0,
            picture: vec![],
            frame: vec![],
        };
        let (row, status) = (CHAR[1] * view.text_dot(), session.status(&view.describe()));
        let without = |rows: usize| {
            let room = size[1].checked_sub(rows * row).filter(|&room| room > 0 || rows == 0)?;
            Some(Layout::window(session.framing(), [size[0], room]))
        };
        (view.status, view.layout) = place_status(&status, view.columns(), without);
        view
    }
    /// Shows a session in a window until it's closed. The window starts with [`SIZE`][Self::SIZE].
    ///
    /// A slow host may skip presentations, but each guest frame runs in full.
    ///
    /// # Errors
    /// Returns the errors of the host, or the one of the machine
    /// if it finds an unsupported instruction.
    pub fn run(
        mut session: Session<'_>,
        window: &mut impl Spectrum48WindowHost,
    ) -> Result<(), String> {
        let mut size = Self::SIZE;
        window.set_title(&Self::title(&session));
        let mut view = Self::new(size, &session);
        let mut next_draw = host::now();
        let mut pending = Change::Picture;
        loop {
            pending = pending.max(session.advance()?);
            is! { pending == Change::Quit, return Ok(()) }
            if pending == Change::Layout {
                window.set_title(&Self::title(&session));
                view = Self::new(size, &session);
                pending = Change::Picture;
            }
            let now = host::now();
            if pending == Change::Picture && now >= next_draw {
                view.draw(&session);
                window.present(&view)?;
                // It doesn't draw more often than the machine does.
                next_draw = now + Spectrum48Host::FRAME / 2;
                pending = Change::None;
            }
            // A single drag can queue many events. The last size is drawn, but without
            // waiting until it ends.
            let mut wait = session.wait();
            loop {
                if pending != Change::None {
                    let left = next_draw.saturating_sub(host::now());
                    is! { left == Duration::ZERO, break }
                    wait = Some(wait.map_or(left, |wait| wait.min(left)));
                }
                let Some(event) = window.wait_event(wait)? else { break };
                let change = if let Some(&key) = event.some_key() {
                    session.key(key)
                } else if let Some(&gamepad) = event.some_gamepad() {
                    session.gamepad(gamepad)
                } else {
                    match event.some_window() {
                        Some(EventWindow::CloseRequested) => Change::Quit,
                        Some(EventWindow::RedrawRequested) => Change::Picture,
                        Some(EventWindow::Resized(Some(new))) => {
                            size = [new.w(), new.h()].map(|n| n.try_into().unwrap_or(u16::MAX));
                            Change::Layout
                        }
                        Some(EventWindow::FocusLost) => {
                            session.focus_lost();
                            Change::None
                        }
                        _ => Change::None,
                    }
                };
                pending = pending.max(change);
                is! { pending == Change::Quit, break }
                wait = session.wait();
            }
        }
    }

    /// The characters that fit in a row, with some space at the sides.
    fn columns(&self) -> usize {
        (self.size[0] / (self.text_dot() * CHAR[0])).saturating_sub(2)
    }
    /// The size of the dots of the text: as big as it's possible for any menu to fit.
    fn text_dot(&self) -> usize {
        let [w, h] = [0, 1].map(|i| self.size[i] / (Self::PAGE[i] * CHAR[i]));
        w.min(h).max(1)
    }
    /// Describes how the picture is shown.
    fn describe(&self) -> String {
        format!("{}{SEPARATOR}{}×{}", self.layout.scale(), self.size[0], self.size[1])
    }

    /// Returns the title of the window.
    #[must_use]
    pub fn title(session: &Session<'_>) -> String {
        format!("ZX Spectrum 48K - {}", session.name())
    }
    /// Returns the width and height, in dots.
    #[must_use]
    pub const fn size(&self) -> [usize; 2] {
        self.size
    }
    /// Returns the rows of the last drawing.
    ///
    /// Each dot is an index of [`SpectrumColor::PALETTE_RGB8`].
    pub fn rows(&self) -> impl Iterator<Item = &[u8]> {
        self.frame.chunks(self.size[0].max(1))
    }

    /// Draws the current state.
    pub fn draw(&mut self, session: &Session<'_>) {
        self.frame.clear();
        self.frame.resize(self.size[0] * self.size[1], 0);
        let picture = self.describe();
        let row = CHAR[1] * self.text_dot();
        let rows = |status: usize| (self.size[1] / row).saturating_sub(status);
        // The menus leave a single row for the status, the first one.
        let mut status = self.status;
        match session.page([self.columns(), rows(status.min(1))]) {
            Some(lines) => {
                status = status.min(1);
                self.draw_page(&lines, status);
            }
            None => self.draw_picture(session.picture()),
        }
        is! { session.is_asking(), self.draw_box(Session::QUESTION) }
        let dot = self.text_dot();
        let [x, y] = [CHAR[0] * dot, self.size[1] - status * row];
        if status > 0
            && let Some(message) = session.message()
        {
            return self.draw_text(message, [x, y], dot, TEXT);
        }
        let lines = divide_in(&session.status(&picture), self.columns(), self.status);
        for (i, line) in lines.iter().take(status).enumerate() {
            self.draw_text(line, [x, y + i * row], dot, DIM);
        }
    }
    fn draw_picture(&mut self, picture: &Spectrum48Picture) {
        let source = picture.rows();
        let whole = [Spectrum48Picture::WIDTH, Spectrum48Picture::HEIGHT].map(usize::from);
        let Layout { columns, rows, cells, .. } = &self.layout;
        fit::resize(|x, y| source[y][x], whole, columns, rows, &mut self.picture);
        let [w, h] = self.size;
        let room = [w, h - self.status * CHAR[1] * self.text_dot()];
        let [x, y] = [0, 1].map(|i| room[i].saturating_sub(cells[i]) / 2);
        let rows = self.frame.chunks_mut(w.max(1)).skip(y);
        for (to, from) in rows.zip(self.picture.chunks(cells[0])) {
            to[x..x + cells[0]].copy_from_slice(from);
        }
    }
    /// Draws several lines in the middle, over some rows of status.
    ///
    /// They are smaller if they don't fit.
    fn draw_page(&mut self, lines: &[String], status: usize) {
        let widest = lines.iter().map(|line| line.chars().count()).max().unwrap_or(0);
        let size = [widest * CHAR[0], lines.len() * CHAR[1]];
        let room = [self.size[0], self.size[1] - status * CHAR[1] * self.text_dot()];
        let fits = [0, 1].map(|i| room[i] / size[i].max(1)).into_iter().min().unwrap();
        let dot = self.text_dot().min(fits).max(1);
        let [x, y] = [0, 1].map(|i| room[i].saturating_sub(size[i] * dot) / 2);
        for (i, line) in lines.iter().enumerate() {
            self.draw_text(line, [x, y + i * CHAR[1] * dot], dot, TEXT);
        }
    }
    /// Draws a text in the middle, in black over bright white.
    fn draw_box(&mut self, text: &str) {
        let dot = self.text_dot();
        let size = [text.chars().count() * CHAR[0], CHAR[1]];
        let size = size.map(|n| (n + Self::MARGIN * 2) * dot);
        let [x, y] = [0, 1].map(|i| self.size[i].saturating_sub(size[i]) / 2);
        for row in self.frame.chunks_mut(self.size[0].max(1)).skip(y).take(size[1]) {
            row.iter_mut().skip(x).take(size[0]).for_each(|color| *color = PAPER);
        }
        self.draw_text(text, [x, y].map(|n| n + Self::MARGIN * dot), dot, 0);
    }
    fn draw_text(&mut self, text: &str, [mut x, y]: [usize; 2], dot: usize, color: u8) {
        let [w, h] = self.size;
        for c in text.chars() {
            FONT.glyph_pixels(c, &mut |dx, dy| {
                let [x, y] = [x + dx as usize * dot, y + dy as usize * dot];
                for y in y..(y + dot).min(h) {
                    (x..(x + dot).min(w)).for_each(|x| self.frame[y * w + x] = color);
                }
            });
            x += CHAR[0] * dot;
        }
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use super::{super::session::Options, Spectrum48Window as View};
    use crate::SpectrumColor;
    use devela::{EventKey, Key};

    #[test]
    fn window_until_closed() {
        /// Gives some events, and keeps what it's asked for.
        struct Host(Vec<Event>, Vec<String>);
        impl Spectrum48WindowHost for Host {
            fn set_title(&mut self, title: &str) {
                self.1.push(title.into());
            }
            fn present(&mut self, view: &View) -> Result<(), String> {
                assert_eq!(view.rows().count(), view.size()[1]);
                self.1.push(format!("{:?}", view.size()));
                Ok(())
            }
            fn wait_event(&mut self, limit: Option<Duration>) -> Result<Option<Event>, String> {
                match limit {
                    // everything is drawn before the next event
                    Some(limit) => {
                        std::thread::sleep(limit);
                        Ok(None)
                    }
                    None => Ok(Some(self.0.remove(0))),
                }
            }
        }
        let resized = EventWindow::Resized(Some(devela::ext![300, 200]));
        let events = [resized, EventWindow::RedrawRequested, EventWindow::FocusLost];
        let events = events.into_iter().chain([EventWindow::CloseRequested]);
        let mut host = Host(events.map(Event::from).collect(), vec![]);
        let screen = [0; S::SCREEN_LEN as usize];
        let session = Session::still(&screen, SpectrumColor::Red, "a", Options::default());
        View::run(session, &mut host).unwrap();
        let (title, new) = ("ZX Spectrum 48K - a", "[300, 200]");
        assert_eq!(host.1, [title, "[960, 752]", title, new, new]);
        assert!(host.0.is_empty());
    }
    #[test]
    fn drawn_window() {
        let screen = [0; S::SCREEN_LEN as usize]; // black
        let mut options = Options::default();
        options.option("--no-status", "").unwrap();
        let mut session = Session::still(&screen, SpectrumColor::Red, "a", options);
        let count = |view: &View, color| view.frame.iter().filter(|&&c| c == color).count();
        // there's room for a border around
        let mut view = View::new([700, 420], &session);
        view.draw(&session);
        assert_eq!((view.frame.len(), view.layout.cells), (700 * 420, [700, 420]));
        assert_eq!(count(&view, 2), 700 * 420 - 512 * 384);
        assert_eq!(view.text_dot(), 1);
        view.draw_box("I");
        assert_eq!((count(&view, PAPER) > 20 * 20, view.frame[210 * 700 + 340]), (true, PAPER));
        // the status takes some space
        session.key(EventKey::press(Key::Fn(2)));
        view = View::new([700, 420], &session);
        view.draw(&session);
        assert_eq!((view.status, view.layout.cells), (1, [700, 404]));
        assert!(count(&view, DIM) > 100);
        // the texts are as big as possible
        for (size, dot) in [(View::SIZE, 2), ([1366, 700], 1), ([1920, 1080], 2), ([3840, 2160], 5)]
        {
            assert_eq!(View::new(size, &session).text_dot(), dot, "{size:?}");
        }
        // any size is possible, with everything
        for key in [Key::Fn(2), Key::Fn(1)] {
            session.key(EventKey::press(key));
            for size in [[1, 1], [3, 200], [200, 3], [200, 11], [256, 192], [1920, 1080]] {
                let mut view = View::new(size, &session);
                view.draw(&session);
                view.draw_box(Session::QUESTION);
                assert_eq!(view.frame.len(), usize::from(size[0]) * usize::from(size[1]));
            }
        }
    }
}
