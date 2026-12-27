//
//! The emulator in an X11 window.
//

use super::{
    cli::{Frontend, QUIT_QUESTION, quit_answer},
    export::Screen,
};
use devela::{Duration, FontBitmap, Fonts, Position2, SystemInstant, TimeDeadline, is};
use devela::{EventWindow, Key, KeyState, XError, XFrontend, XImageMode, XSurfaceFrame};
use devela_micros::{
    ComputerSpectrum48 as S, Spectrum48BorderFrame, Spectrum48Host, Spectrum48Picture,
    SpectrumAttribute, SpectrumColor,
};

const W: usize = S::SCREEN_WIDTH as usize;
const H: usize = S::SCREEN_HEIGHT as usize;
// Leave 32 pixels at each side and 24 above and below at the initial scale.
const FRAME: (usize, usize) = (W + 64, H + 48);
// Half of the FLASH cycle.
const HALF: u64 = Spectrum48Host::FRAME.as_nanos() as u64 * 16;

// Stay in phase across slow repaints, resizes and late wakeups.
fn phase(elapsed: Duration) -> (bool, Duration) {
    let ns = elapsed.as_nanos();
    ((ns / HALF as u128) & 1 != 0, Duration::from_nanos(HALF - (ns % HALF as u128) as u64))
}

// Keep the display centred at 1:1 even when it must be cropped.
fn layout(w: usize, h: usize) -> (usize, usize, usize) {
    let scale = (w / FRAME.0).min(h / FRAME.1).max(1);
    let x = w.saturating_sub(W * scale) / 2;
    let y = h.saturating_sub(H * scale) / 2;
    (scale, x, y)
}

/// A text over the middle of the picture, in black over bright white.
struct Banner {
    size: [i32; 2],
    pixels: Vec<[i32; 2]>,
}
impl Banner {
    /// The space around the text.
    const MARGIN: i32 = 8;

    fn new(text: &str) -> Self {
        let font = Fonts::BIT_5_6;
        let (mut x, mut pixels) = (Self::MARGIN, vec![]);
        for c in text.chars() {
            font.glyph_pixels(c, &mut |dx, dy| pixels.push([x + dx, Self::MARGIN + dy]));
            x += i32::from(font.advance_x());
        }
        let size = [x - 1 + Self::MARGIN, i32::from(font.height()) + Self::MARGIN * 2];
        Self { size, pixels }
    }
    /// Returns the color at a position relative to the display, if it covers it.
    fn index_at(&self, x: i32, y: i32) -> Option<u8> {
        let at = [x - (W as i32 - self.size[0]) / 2, y - (H as i32 - self.size[1]) / 2];
        let inside = (0..2).all(|i| (0..self.size[i]).contains(&at[i]));
        inside.then(|| is![self.pixels.contains(&at), 0, 15])
    }
}

fn paint(
    surface: &mut XSurfaceFrame<'_>,
    picture: &Spectrum48Picture,
    banner: Option<&Banner>,
) -> Result<(), XError> {
    let (w, h) = (surface.width() as usize, surface.height() as usize);
    let (scale, x0, y0) = layout(w, h);
    let (crop_x, crop_y) = (W.saturating_sub(w) / 2, H.saturating_sub(h) / 2);
    let stride = surface.bytes_per_line() as usize;
    let mut y = 0;
    while y < h {
        // Every row can have a different border, even above and below the
        // display. Replicate only the rows of the same guest pixel.
        let sy = crop_y as i32 + (y as i32 - y0 as i32).div_euclid(scale as i32);
        let row_offset = (y as i32 - y0 as i32).rem_euclid(scale as i32) as usize;
        let end = (y + scale - row_offset).min(h);
        for x in 0..w {
            let sx = crop_x as i32 + (x as i32 - x0 as i32).div_euclid(scale as i32);
            let over = banner.and_then(|banner| banner.index_at(sx, sy));
            let index = over.or_else(|| picture.index_at(sx, sy)).unwrap_or(0);
            let color = SpectrumColor::PALETTE_RGB8[index as usize];
            if !surface.write_rgb8(Position2::new([x as u32, y as u32]), color) {
                return Err(XError::Other("cannot write RGB8 to the X11 surface"));
            }
        }
        let bytes = surface.bytes_mut();
        for dest in y + 1..end {
            bytes.copy_within(y * stride..(y + 1) * stride, dest * stride);
        }
        y = end;
    }
    Ok(())
}

/// The X11 frontend.
pub(super) struct Window;

impl Frontend for Window {
    fn live(&mut self, host: Spectrum48Host<'_>, name: &str) -> Result<(), String> {
        live(host, name)
    }
    fn view(&mut self, screen: &Screen, border: SpectrumColor, name: &str) -> Result<(), String> {
        view(screen, border, name).map_err(|e| e.to_string())
    }
}

fn open(name: &str) -> Result<(XFrontend, u16, u16), XError> {
    let (w, h) = (FRAME.0 as u16 * 3, FRAME.1 as u16 * 3);
    let mut front = XFrontend::open_with(XImageMode::Cpu, 40, 40, w, h)?;
    front.set_title(&format!("ZX Spectrum 48K - {name}"));
    Ok((front, w, h))
}

fn after(wait: Duration) -> TimeDeadline<SystemInstant> {
    TimeDeadline::after::<SystemInstant>(wait).unwrap()
}

fn view(screen: &Screen, border: SpectrumColor, name: &str) -> Result<(), XError> {
    let (mut front, mut w, mut h) = open(name)?;
    let depth = front.display().depth();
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
            front
                .with_surface_frame(w, h, depth, true, |surface| paint(surface, &picture, None))?;
            dirty = false;
        }
        // A single drag can queue many configure and expose events. Keep the
        // latest size, with a fixed deadline so a continuous drag still paints.
        let mut until = deadline;
        while let Some(event) = front.wait_event_until(until)? {
            if event.some_key().is_some_and(|k| k.physical == Key::Escape) {
                return Ok(());
            }
            match event.some_window() {
                Some(EventWindow::CloseRequested) => return Ok(()),
                Some(EventWindow::RedrawRequested) => {}
                Some(EventWindow::Resized(Some(size))) => {
                    w = size.w() as u16;
                    h = size.h() as u16;
                }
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
fn live(mut host: Spectrum48Host<'_>, name: &str) -> Result<(), String> {
    if let Some(tape) = &host.machine.bus.tape {
        let mode = is![tape.is_auto_play(), "auto", "manual"];
        eprintln!("TAP mounted ({mode}). F5 play/pause, F6 rewind, F7 auto, F8 turbo.");
    }
    let (mut front, mut w, mut h) = open(name).map_err(|e| e.to_string())?;
    let depth = front.display().depth();
    let mut last = SystemInstant::now();
    let mut last_paint = last;
    let mut dirty = true;
    // It waits for an answer, with the machine stopped.
    let mut question: Option<Banner> = None;
    loop {
        let now = SystemInstant::now();
        if question.is_none() {
            host.advance(now - last).map_err(|e| e.to_string())?;
        }
        last = now;
        // While accelerated the frames still run in full, but aren't all presented.
        if question.is_some()
            || !host.is_accelerated()
            || last_paint.elapsed() >= Spectrum48Host::FRAME
        {
            if host.refresh() || dirty {
                let banner = question.as_ref();
                front
                    .with_surface_frame(w, h, depth, true, |surface| {
                        paint(surface, host.picture(), banner)
                    })
                    .map_err(|e| e.to_string())?;
                dirty = false;
            }
            last_paint = SystemInstant::now();
        }
        let wait = is![question.is_some(), None, host.wait()];
        let deadline = wait.map_or(TimeDeadline::Never, after);
        while let Some(event) = front.wait_event_until(deadline).map_err(|e| e.to_string())? {
            if let Some(&key) = event.some_key() {
                let pressed = key.state == KeyState::Press;
                match key.physical {
                    _ if question.is_some() => match quit_answer(&key) {
                        Some(true) => return Ok(()),
                        Some(false) => {
                            // The time that has passed doesn't count.
                            (question, last, dirty) = (None, SystemInstant::now(), true);
                        }
                        None => {}
                    },
                    Key::Fn(10) if pressed => {
                        host.keyboard.release_all();
                        (question, dirty) = (Some(Banner::new(QUIT_QUESTION)), true);
                    }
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
                    w = size.w() as u16;
                    h = size.h() as u16;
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
    fn banner() {
        let banner = Banner::new("I ");
        assert_eq!(banner.size, [27, 22]);
        let shown: String = (0..H as i32)
            .flat_map(|y| (0..W as i32).map(move |x| (x, y)))
            .filter_map(|(x, y)| banner.index_at(x, y))
            .map(|index| is![index == 0, '#', '.'])
            .collect();
        assert_eq!(shown.len(), 27 * 22);
        assert_eq!(shown.matches('#').count(), banner.pixels.len());
        assert!(!banner.pixels.is_empty());
    }
    #[test]
    fn integer_layout() {
        assert_eq!(layout(960, 720), (3, 96, 72));
        assert_eq!(layout(801, 480), (2, 144, 48));
        assert_eq!(layout(256, 192), (1, 0, 0));
        assert_eq!(layout(10, 10), (1, 0, 0));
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
