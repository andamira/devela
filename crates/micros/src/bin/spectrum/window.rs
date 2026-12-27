//
//! The emulator in an X11 window.
//

use super::{
    args::Opt,
    cli::Frontend,
    export::Screen,
    fit,
    info::{SEPARATOR, divide_in, place_status},
    layout::Layout,
    session::{Change, Options, Session, deadline},
    tapes::Media,
};
use devela::{Duration, FontBitmap, Fonts, Position2, SystemInstant, is};
use devela::{EventWindow, XError, XFrontend, XImageMode, XSurfaceFrame};
use devela_micros::{ComputerSpectrum48 as S, Spectrum48Host, Spectrum48Picture, SpectrumColor};

/// The initial size, with 32 pixels of border at each side and 24 above and below, at 3x.
const SIZE: [u16; 2] = [(S::SCREEN_WIDTH + 64) * 3, (S::SCREEN_HEIGHT + 48) * 3];
/// The colors of the texts, and of what is behind them in the middle of the picture.
const TEXT: u8 = 15;
const DIM: u8 = 7;
const PAPER: u8 = 15;

/// What the window shows, with the colors of the machine.
struct View {
    size: [usize; 2],
    layout: Layout,
    /// The rows of text for the status.
    status: usize,
    /// The picture in its final size.
    picture: Vec<u8>,
    /// The whole window.
    frame: Vec<u8>,
}
impl View {
    /// The space around a text, in its own dots.
    const MARGIN: usize = 8;
    /// The height of a row of text, in its own dots.
    const ROW: usize = 10;

    fn new([w, h]: [u16; 2], session: &Session<'_>) -> Self {
        let size = [w, h].map(usize::from);
        let layout = Layout::window(session.framing(), size);
        let mut view = Self {
            size,
            layout,
            status: 0,
            picture: vec![],
            frame: vec![],
        };
        let (row, status) = (Self::ROW * view.text_dot(), session.status(&view.describe()));
        let without = |rows: usize| {
            let room = size[1].checked_sub(rows * row).filter(|&room| room > 0 || rows == 0)?;
            Some(Layout::window(session.framing(), [size[0], room]))
        };
        (view.status, view.layout) = place_status(&status, view.columns(), without);
        view
    }
    /// The characters that fit in a row.
    fn columns(&self) -> usize {
        let advance = usize::from(Fonts::BIT_5_6.advance_x());
        (self.size[0] / self.text_dot() / advance).saturating_sub(2)
    }
    /// Describes how the picture is shown.
    fn describe(&self) -> String {
        format!("{}{SEPARATOR}{}×{}", self.layout.scale(), self.size[0], self.size[1])
    }

    /// Draws the current state.
    fn draw(&mut self, session: &Session<'_>) {
        self.frame.clear();
        self.frame.resize(self.size[0] * self.size[1], 0);
        let picture = self.describe();
        let row = Self::ROW * self.text_dot();
        let room = [self.columns(), (self.size[1] / row).saturating_sub(self.status)];
        match session.page(&picture, None, room) {
            Some(lines) => self.draw_page(&lines),
            None => self.draw_picture(session.picture()),
        }
        is! { session.is_asking(), self.draw_box(Session::QUESTION) }
        let (dot, advance) = (self.text_dot(), usize::from(Fonts::BIT_5_6.advance_x()));
        let y = self.size[1] - self.status * Self::ROW * dot + 2 * dot;
        if self.status > 0
            && let Some(message) = session.message()
        {
            return self.draw_text(message, [advance * dot, y], dot, TEXT);
        }
        let lines = divide_in(&session.status(&picture), self.columns(), self.status);
        for (i, line) in lines.iter().enumerate() {
            self.draw_text(line, [advance * dot, y + i * Self::ROW * dot], dot, DIM);
        }
    }
    fn draw_picture(&mut self, picture: &Spectrum48Picture) {
        let source = picture.rows();
        let whole = [Spectrum48Picture::WIDTH, Spectrum48Picture::HEIGHT].map(usize::from);
        let Layout { columns, rows, cells, .. } = &self.layout;
        fit::resize(|x, y| source[y][x], whole, columns, rows, &mut self.picture);
        let [w, h] = self.size;
        let room = [w, h - self.status * Self::ROW * self.text_dot()];
        let [x, y] = [0, 1].map(|i| room[i].saturating_sub(cells[i]) / 2);
        let rows = self.frame.chunks_mut(w.max(1)).skip(y);
        for (to, from) in rows.zip(self.picture.chunks(cells[0])) {
            to[x..x + cells[0]].copy_from_slice(from);
        }
    }
    /// Draws several lines in the middle, as big as they fit.
    fn draw_page(&mut self, lines: &[String]) {
        let advance = usize::from(Fonts::BIT_5_6.advance_x());
        let widest = lines.iter().map(|line| line.chars().count()).max().unwrap_or(0) * advance;
        let (size, high) =
            ([widest, lines.len() * Self::ROW], self.status * Self::ROW * self.text_dot());
        let room = [self.size[0], self.size[1] - high];
        let fits = [0, 1].map(|i| room[i] / size[i].max(1)).into_iter().min().unwrap();
        let dot = self.text_dot().min(fits).max(1);
        let [x, y] = [0, 1].map(|i| room[i].saturating_sub(size[i] * dot) / 2);
        for (i, line) in lines.iter().enumerate() {
            self.draw_text(line, [x, y + i * Self::ROW * dot], dot, TEXT);
        }
    }
    /// Draws a text in the middle, in black over bright white.
    fn draw_box(&mut self, text: &str) {
        let (font, dot) = (Fonts::BIT_5_6, self.text_dot());
        let size = [font.text_width(text), usize::from(font.height())];
        let size = size.map(|n| (n + Self::MARGIN * 2) * dot);
        let [x, y] = [0, 1].map(|i| self.size[i].saturating_sub(size[i]) / 2);
        for row in self.frame.chunks_mut(self.size[0].max(1)).skip(y).take(size[1]) {
            row.iter_mut().skip(x).take(size[0]).for_each(|color| *color = PAPER);
        }
        self.draw_text(text, [x, y].map(|n| n + Self::MARGIN * dot), dot, 0);
    }
    /// The size of the dots of the text, for the size of the window.
    fn text_dot(&self) -> usize {
        let [w, h] = self.size;
        // rounded to the nearest
        (((w / 200).min(h / 150)) + 1).div_euclid(2).max(1)
    }
    fn draw_text(&mut self, text: &str, [mut x, y]: [usize; 2], dot: usize, color: u8) {
        let (font, [w, h]) = (Fonts::BIT_5_6, self.size);
        for c in text.chars() {
            // the ones of the status that the font doesn't have
            let c = match c {
                '·' => '-',
                '×' => 'x',
                _ => c,
            };
            font.glyph_pixels(c, &mut |dx, dy| {
                let [x, y] = [x + dx as usize * dot, y + dy as usize * dot];
                for y in y..(y + dot).min(h) {
                    (x..(x + dot).min(w)).for_each(|x| self.frame[y * w + x] = color);
                }
            });
            x += usize::from(font.advance_x()) * dot;
        }
    }

    /// Copies the last drawing to the window.
    fn paint(&self, surface: &mut XSurfaceFrame<'_>) -> Result<(), XError> {
        let stride = surface.bytes_per_line() as usize;
        let mut last: &[u8] = &[];
        for (y, row) in self.frame.chunks(self.size[0].max(1)).enumerate() {
            // An enlarged row is the same as the one before.
            if row == last {
                surface.bytes_mut().copy_within((y - 1) * stride..y * stride, y * stride);
                continue;
            }
            for (x, &index) in row.iter().enumerate() {
                let color = SpectrumColor::PALETTE_RGB8[usize::from(index & 15)];
                if !surface.write_rgb8(Position2::new([x as u32, y as u32]), color) {
                    return Err(XError::Other("cannot write RGB8 to the X11 surface"));
                }
            }
            last = row;
        }
        Ok(())
    }
}

/// The X11 frontend, with its options.
#[derive(Default)]
pub(super) struct Window {
    options: Options,
}

impl Frontend for Window {
    const PLACE: &str = "in a window";
    const OPTIONS: &[Opt] = &[Options::BORDER, Options::SCALE, Options::NO_STATUS];

    fn option(&mut self, name: &str, value: &str) -> Result<(), String> {
        self.options.option(name, value)
    }
    fn live<'a>(&mut self, host: Spectrum48Host<'a>, media: Media<'a>) -> Result<(), String> {
        run(Session::live(host, media, self.options))
    }
    fn view(&mut self, screen: &Screen, border: SpectrumColor, name: &str) -> Result<(), String> {
        run(Session::still(screen, border, name, self.options))
    }
}

/// Shows a session until it's closed.
///
/// A slow host may skip presentations, but each guest frame runs in full.
fn run(mut session: Session<'_>) -> Result<(), String> {
    let error = |e: XError| e.to_string();
    let mut front =
        XFrontend::open_with(XImageMode::Cpu, 40, 40, SIZE[0], SIZE[1]).map_err(error)?;
    let title = |session: &Session<'_>| format!("ZX Spectrum 48K - {}", session.name());
    front.set_title(&title(&session));
    let depth = front.display().depth();
    let mut size = SIZE;
    let mut view = View::new(size, &session);
    let mut next_draw = SystemInstant::now();
    let mut pending = Change::Picture;
    loop {
        pending = pending.max(session.advance()?);
        is! { pending == Change::Quit, return Ok(()) }
        if pending == Change::Layout {
            front.set_title(&title(&session));
            view = View::new(size, &session);
            pending = Change::Picture;
        }
        let now = SystemInstant::now();
        if pending == Change::Picture && now >= next_draw {
            view.draw(&session);
            front
                .with_surface_frame(size[0], size[1], depth, true, |surface| view.paint(surface))
                .map_err(error)?;
            // It doesn't draw more often than the machine does.
            next_draw = now + Spectrum48Host::FRAME / 2;
            pending = Change::None;
        }
        // A single drag can queue many events. The last size is drawn, but without
        // waiting until it ends.
        let mut wait = session.wait();
        loop {
            if pending != Change::None {
                let left = next_draw.saturating_duration_since(SystemInstant::now());
                is! { left == Duration::ZERO, break }
                wait = Some(wait.map_or(left, |wait| wait.min(left)));
            }
            let deadline = deadline(wait);
            let Some(event) = front.wait_event_until(deadline).map_err(error)? else {
                break;
            };
            let change = match (event.some_key(), event.some_window()) {
                (Some(&key), _) => session.key(key),
                (_, Some(EventWindow::CloseRequested)) => Change::Quit,
                (_, Some(EventWindow::RedrawRequested)) => Change::Picture,
                (_, Some(EventWindow::Resized(Some(new)))) => {
                    size = [new.w() as u16, new.h() as u16];
                    Change::Layout
                }
                (_, Some(EventWindow::FocusLost)) => {
                    session.focus_lost();
                    Change::None
                }
                _ => Change::None,
            };
            pending = pending.max(change);
            is! { pending == Change::Quit, break }
            wait = session.wait();
        }
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use devela::{EventKey, Key};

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
        assert_eq!((view.status, view.layout.cells), (1, [700, 410]));
        assert!(count(&view, DIM) > 100);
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
