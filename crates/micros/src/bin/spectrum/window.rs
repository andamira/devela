//
//! The emulator in an X11 window.
//

use super::{
    cli::{Frontend, QUIT_QUESTION, quit_answer},
    export::Screen,
    fit,
    layout::{Framing, Layout},
};
use devela::{Duration, FontBitmap, Fonts, Position2, SystemInstant, TimeDeadline, is};
use devela::{EventWindow, Key, KeyState, XError, XFrontend, XImageMode, XSurfaceFrame};
use devela_micros::{
    ComputerSpectrum48 as S, Spectrum48BorderFrame, Spectrum48Host, Spectrum48Picture,
    SpectrumAttribute, SpectrumColor,
};

/// The initial size, with 32 pixels of border at each side and 24 above and below, at 3x.
const SIZE: [u16; 2] = [(S::SCREEN_WIDTH + 64) * 3, (S::SCREEN_HEIGHT + 48) * 3];
// Half of the FLASH cycle.
const HALF: u64 = Spectrum48Host::FRAME.as_nanos() as u64 * 16;

// Stay in phase across slow repaints, resizes and late wakeups.
fn phase(elapsed: Duration) -> (bool, Duration) {
    let ns = elapsed.as_nanos();
    ((ns / HALF as u128) & 1 != 0, Duration::from_nanos(HALF - (ns % HALF as u128) as u64))
}

/// What the window shows, with the colors of the machine.
struct View {
    size: [usize; 2],
    framing: Framing,
    layout: Layout,
    /// The picture in its final size.
    picture: Vec<u8>,
    /// The whole window.
    frame: Vec<u8>,
}
impl View {
    /// The space around a text, in its own dots.
    const MARGIN: usize = 8;

    fn new(size: [u16; 2], framing: Framing) -> Self {
        let size = size.map(usize::from);
        let layout = Layout::window(framing, size);
        Self {
            size,
            framing,
            layout,
            picture: vec![],
            frame: vec![],
        }
    }
    /// Changes the size of the window.
    fn resize(&mut self, [w, h]: [u32; 2]) {
        *self = Self::new([w as u16, h as u16], self.framing);
    }
    /// Changes the framing with its keys, returning whether it was one of them.
    fn key(&mut self, key: Key) -> bool {
        let changed = self.framing.key(key);
        is! { changed, self.layout = Layout::window(self.framing, self.size) }
        changed
    }

    /// Draws the picture, and maybe a text over it.
    fn draw(&mut self, picture: &Spectrum48Picture, text: Option<&str>) {
        let (source, [w, h]) = (picture.rows(), self.size);
        let whole = [Spectrum48Picture::WIDTH, Spectrum48Picture::HEIGHT].map(usize::from);
        let Layout { columns, rows, cells, .. } = &self.layout;
        fit::resize(|x, y| source[y][x], whole, columns, rows, &mut self.picture);
        self.frame.clear();
        self.frame.resize(w * h, 0);
        let [x, y] = [0, 1].map(|i| self.size[i].saturating_sub(cells[i]) / 2);
        let rows = self.frame.chunks_mut(w.max(1)).skip(y);
        for (to, from) in rows.zip(self.picture.chunks(cells[0])) {
            to[x..x + cells[0]].copy_from_slice(from);
        }
        is! { let Some(text) = text, self.draw_box(text) }
    }
    /// Draws a text in the middle, in black over bright white.
    fn draw_box(&mut self, text: &str) {
        let (font, dot) = (Fonts::BIT_5_6, self.text_dot());
        let size = [font.text_width(text), usize::from(font.height())];
        let size = size.map(|n| (n + Self::MARGIN * 2) * dot);
        let [x, y] = [0, 1].map(|i| self.size[i].saturating_sub(size[i]) / 2);
        for row in self.frame.chunks_mut(self.size[0].max(1)).skip(y).take(size[1]) {
            row.iter_mut().skip(x).take(size[0]).for_each(|color| *color = 15);
        }
        self.draw_text(text, [x, y].map(|n| n + Self::MARGIN * dot), 0);
    }
    /// The size of the dots of the text, for the size of the window.
    fn text_dot(&self) -> usize {
        let [w, h] = self.size;
        // rounded to the nearest
        (((w / 200).min(h / 150)) + 1).div_euclid(2).max(1)
    }
    fn draw_text(&mut self, text: &str, [mut x, y]: [usize; 2], color: u8) {
        let (font, dot, [w, h]) = (Fonts::BIT_5_6, self.text_dot(), self.size);
        for c in text.chars() {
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
    framing: Framing,
}

impl Frontend for Window {
    const OPTIONS: &str = "\n\
        options: --border auto|full|thin|none, --scale integer|fill";

    fn option(&mut self, flag: &str, value: Option<&str>) -> Result<usize, String> {
        self.framing.option(flag, value)
    }
    fn live(&mut self, host: Spectrum48Host<'_>, name: &str) -> Result<(), String> {
        live(host, name, self.framing)
    }
    fn view(&mut self, screen: &Screen, border: SpectrumColor, name: &str) -> Result<(), String> {
        view(screen, border, name, self.framing).map_err(|e| e.to_string())
    }
}

fn open(name: &str, framing: Framing) -> Result<(XFrontend, View), XError> {
    let mut front = XFrontend::open_with(XImageMode::Cpu, 40, 40, SIZE[0], SIZE[1])?;
    front.set_title(&format!("ZX Spectrum 48K - {name}"));
    Ok((front, View::new(SIZE, framing)))
}

fn show(front: &mut XFrontend, view: &View) -> Result<(), XError> {
    let ([w, h], depth) = (view.size.map(|n| n as u16), front.display().depth());
    front.with_surface_frame(w, h, depth, true, |surface| view.paint(surface))
}

fn after(wait: Duration) -> TimeDeadline<SystemInstant> {
    TimeDeadline::after::<SystemInstant>(wait).unwrap()
}

fn view(
    screen: &Screen,
    border: SpectrumColor,
    name: &str,
    framing: Framing,
) -> Result<(), XError> {
    let (mut front, mut view) = open(name, framing)?;
    let flashes = screen[S::SCREEN_BITMAP_LEN as usize..]
        .iter()
        .any(|&a| SpectrumAttribute::from_u8(a).is_flash());
    let border = Spectrum48BorderFrame::new(border);
    let mut picture = Spectrum48Picture::new();
    let start = SystemInstant::now();
    let mut dirty = true;
    loop {
        let (flash, remaining) = phase(start.elapsed());
        let deadline = is![flashes, after(remaining), TimeDeadline::Never];
        if picture.draw(screen, &border, flash) || dirty {
            view.draw(&picture, None);
            show(&mut front, &view)?;
            dirty = false;
        }
        // A single drag can queue many configure and expose events. Keep the
        // latest size, with a fixed deadline so a continuous drag still paints.
        let mut until = deadline;
        while let Some(event) = front.wait_event_until(until)? {
            let key = event.some_key().filter(|key| key.state == KeyState::Press);
            is! { key.is_some_and(|key| key.physical == Key::Escape), return Ok(()) }
            match event.some_window() {
                _ if key.is_some_and(|key| view.key(key.physical)) => {}
                Some(EventWindow::CloseRequested) => return Ok(()),
                Some(EventWindow::RedrawRequested) => {}
                Some(EventWindow::Resized(Some(size))) => view.resize([size.w(), size.h()]),
                _ => continue,
            }
            if !dirty {
                until = deadline.earliest(after(Duration::from_millis(2)));
                dirty = true;
            }
        }
    }
}

// A slow host may skip presentations, but each guest frame runs in full.
fn live(mut host: Spectrum48Host<'_>, name: &str, framing: Framing) -> Result<(), String> {
    if let Some(tape) = &host.machine.bus.tape {
        let mode = is![tape.is_auto_play(), "auto", "manual"];
        eprintln!("TAP mounted ({mode}). F5 play/pause, F6 rewind, F7 auto, F8 turbo.");
    }
    let (mut front, mut view) = open(name, framing).map_err(|e| e.to_string())?;
    let mut last = SystemInstant::now();
    let mut last_paint = last;
    let mut dirty = true;
    // It waits for an answer, with the machine stopped.
    let mut asking = false;
    loop {
        let now = SystemInstant::now();
        if !asking {
            host.advance(now - last).map_err(|e| e.to_string())?;
        }
        last = now;
        // While accelerated the frames still run in full, but aren't all presented.
        if asking || !host.is_accelerated() || last_paint.elapsed() >= Spectrum48Host::FRAME {
            if host.refresh() || dirty {
                view.draw(host.picture(), asking.then_some(QUIT_QUESTION));
                show(&mut front, &view).map_err(|e| e.to_string())?;
                dirty = false;
            }
            last_paint = SystemInstant::now();
        }
        let wait = is![asking, None, host.wait()];
        let deadline = wait.map_or(TimeDeadline::Never, after);
        while let Some(event) = front.wait_event_until(deadline).map_err(|e| e.to_string())? {
            if let Some(&key) = event.some_key() {
                let pressed = key.state == KeyState::Press;
                match key.physical {
                    _ if asking => match quit_answer(&key) {
                        Some(true) => return Ok(()),
                        Some(false) => {
                            // The time that has passed doesn't count.
                            (asking, last, dirty) = (false, SystemInstant::now(), true);
                        }
                        None => {}
                    },
                    Key::Fn(10) if pressed => {
                        host.keyboard.release_all();
                        (asking, dirty) = (true, true);
                    }
                    key if pressed && view.key(key) => dirty = true,
                    Key::Fn(5..=8) => {
                        if pressed && let Some(message) = host.tape_key(key.physical) {
                            eprintln!("{message}");
                        }
                    }
                    _ => host.keyboard.update(key),
                }
            }
            match event.some_window() {
                Some(EventWindow::CloseRequested) => return Ok(()),
                Some(EventWindow::FocusLost) => host.keyboard.release_all(),
                Some(EventWindow::RedrawRequested) => dirty = true,
                Some(EventWindow::Resized(Some(size))) => {
                    view.resize([size.w(), size.h()]);
                    dirty = true;
                }
                _ => {}
            }
            is! { dirty && wait.is_none(), break }
        }
    }
}

#[cfg(test)]
mod _test {
    use super::*;

    #[test]
    fn drawn_window() {
        let mut picture = Spectrum48Picture::new();
        let border = Spectrum48BorderFrame::new(SpectrumColor::Red);
        picture.draw(&[0; S::SCREEN_LEN as usize], &border, false);
        // the screen is black, and there's room for a border around but not for all the window
        let mut view = View::new([700, 420], Framing::default());
        view.draw(&picture, None);
        let count = |view: &View, color| view.frame.iter().filter(|&&c| c == color).count();
        assert_eq!((view.frame.len(), view.layout.cells), (700 * 420, [700, 420]));
        assert_eq!(count(&view, 2), 700 * 420 - 512 * 384);
        // the text has its own size, in the middle
        view.draw(&picture, Some("I"));
        assert_eq!(view.text_dot(), 1);
        assert_eq!(count(&view, 15) + count(&view, 0) - 512 * 384, 0);
        assert!(count(&view, 15) > 20 * 20);
        assert_eq!(view.frame[210 * 700 + 350 - 10], 15);
        // any size is possible
        for size in [[1, 1], [3, 200], [200, 3], [256, 192], [1920, 1080]] {
            view.resize(size);
            view.draw(&picture, Some("Quit? y/n"));
            assert_eq!(view.frame.len(), (size[0] * size[1]) as usize);
        }
    }
    #[test]
    fn flash_deadlines() {
        let half = Duration::from_micros(319_488);
        let tick = Duration::from_nanos(1);
        assert_eq!(phase(half - tick), (false, tick));
        assert_eq!(phase(half), (true, half));
        assert_eq!(phase(half * 10 + tick), (false, half - tick));
    }
}
