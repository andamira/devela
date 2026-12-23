//
//! Display a snapshot or run a paced 48K machine.
//

use super::{input::Keyboard, program, screen::Screen};
use devela::{Duration, Position2, SystemInstant, TimeDeadline};
use devela::{EventWindow, Key, KeyState, XError, XFrontend, XImageMode, XSurfaceFrame};
use devela_micros::{
    ComputerSpectrum48 as S, Spectrum48Border, Spectrum48BorderFrame, Spectrum48Machine,
    SpectrumAttribute, SpectrumColor,
};

const W: usize = S::SCREEN_WIDTH as usize;
const H: usize = S::SCREEN_HEIGHT as usize;
// Leave 32 pixels at each side and 24 above and below at the initial scale.
const FRAME: (usize, usize) = (W + 64, H + 48);
const HALF: u64 = 16 * S::FRAME_TSTATES as u64 * 1_000_000_000 / S::CPU_HZ as u64;

// Stay in phase across slow repaints, resizes and late wakeups.
fn phase(elapsed: Duration) -> (bool, Duration) {
    let ns = elapsed.as_nanos();
    (ns / HALF as u128 & 1 != 0, Duration::from_nanos(HALF - (ns % HALF as u128) as u64))
}

// Keep the display centred at 1:1 even when it must be cropped.
fn layout(w: usize, h: usize) -> (usize, usize, usize) {
    let scale = (w / FRAME.0).min(h / FRAME.1).max(1);
    let x = w.saturating_sub(W * scale) / 2;
    let y = h.saturating_sub(H * scale) / 2;
    (scale, x, y)
}

fn paint(
    surface: &mut XSurfaceFrame<'_>,
    screen: &Screen,
    border: SpectrumColor,
    raster: Option<&Spectrum48BorderFrame>,
    flash: bool,
) -> Result<(), XError> {
    let (w, h) = (surface.width() as usize, surface.height() as usize);
    let (scale, x0, y0) = layout(w, h);
    let (crop_x, crop_y) = (W.saturating_sub(w) / 2, H.saturating_sub(h) / 2);
    let stride = surface.bytes_per_line() as usize;
    let mut line = [[0; 3]; W];
    let mut y = 0;
    while y < h {
        let sy = crop_y as i32 + (y as i32 - y0 as i32).div_euclid(scale as i32);
        let active = (0..H as i32).contains(&sy);
        // Every raster row can have a different border, even above/below
        // the bitmap. Replicate only rows belonging to the same guest pixel.
        let row_offset = (y as i32 - y0 as i32).rem_euclid(scale as i32) as usize;
        let end = (y + scale - row_offset).min(h);
        if active {
            assert!(S::screen_line_rgb8(screen, sy as u8, flash, &mut line));
        }
        for x in 0..w {
            let sx = crop_x as i32 + (x as i32 - x0 as i32).div_euclid(scale as i32);
            let color = if active && (0..W as i32).contains(&sx) {
                line[sx as usize]
            } else {
                match raster {
                    Some(raster) => raster.color_at(sx, sy).unwrap_or(SpectrumColor::Black),
                    None => border,
                }
                .to_rgb8(false)
            };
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

pub(super) fn view(screen: &Screen, border: SpectrumColor, name: &str) -> Result<(), XError> {
    let (mut w, mut h) = (FRAME.0 as u16 * 3, FRAME.1 as u16 * 3);
    let mut front = XFrontend::open_with(XImageMode::Cpu, 40, 40, w, h)?;
    front.set_title(&format!("ZX Spectrum 48K - {name}"));
    let depth = front.display().depth();
    let flashes = screen[S::SCREEN_BITMAP_LEN as usize..]
        .iter()
        .any(|&a| SpectrumAttribute::from_u8(a).is_flash());
    let start = SystemInstant::now();
    let mut dirty = true;
    let mut shown = false;
    loop {
        let (flash, remaining) = phase(start.elapsed());
        let deadline = if flashes {
            TimeDeadline::after::<SystemInstant>(remaining).unwrap()
        } else {
            TimeDeadline::Never
        };
        if dirty || (flashes && flash != shown) {
            front.with_surface_frame(w, h, depth, true, |surface| {
                paint(surface, screen, border, None, flash)
            })?;
            shown = flash;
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
                let batch = TimeDeadline::after::<SystemInstant>(Duration::from_millis(2)).unwrap();
                until = deadline.earliest(batch);
                dirty = true;
            }
        }
    }
}

// Pace from absolute host deadlines. A slow host may skip presentations,
// but each guest frame runs in full. Keep servicing input when behind.
pub(super) fn live(
    guest: &mut Spectrum48Machine<'_>,
    name: &str,
    cold: bool,
    mut turbo: bool,
) -> Result<(), String> {
    const PERIOD: Duration = Duration::from_nanos(HALF / 16);
    let (mut w, mut h) = (FRAME.0 as u16 * 3, FRAME.1 as u16 * 3);
    let mut front =
        XFrontend::open_with(XImageMode::Cpu, 40, 40, w, h).map_err(|e| e.to_string())?;
    front.set_title(&format!("ZX Spectrum 48K - {name}"));
    let depth = front.display().depth();
    let mut keyboard = Keyboard::default();
    let mut last = [0; S::SCREEN_LEN as usize];
    let mut border = guest.bus.ula.border();
    let mut raster = Spectrum48Border::new(border);
    let mut last_raster = Spectrum48BorderFrame::new(border);
    let mut dirty = true;
    let mut next = SystemInstant::now();
    let mut frame = 0u64;
    let mut running = true;
    let mut last_paint = SystemInstant::now() - PERIOD;
    let accelerated = |guest: &Spectrum48Machine<'_>, turbo: bool| {
        turbo && guest.bus.tape.as_ref().is_some_and(|tape| tape.is_playing())
    };
    loop {
        let now = SystemInstant::now();
        for _ in 0..4 {
            let fast = accelerated(guest, turbo);
            if !running || (!fast && now < next) {
                break;
            }
            guest.bus.keys = keyboard.snapshot();
            if cold {
                guest.frame_with_border(&mut raster).map_err(|e| e.to_string())?;
            } else {
                running = program::advance_with_border(guest, &mut raster)?;
                dirty |= !running;
            }
            frame += 1;
            if fast {
                // Discard the accelerated interval rather than accumulating host
                // pacing debt. If the tape stops, the next frame is paced again.
                next = SystemInstant::now() + PERIOD;
            } else {
                next += PERIOD;
            }
            if frame % 16 == 0
                && guest.bus.screen()[S::SCREEN_BITMAP_LEN as usize..]
                    .iter()
                    .any(|&a| SpectrumAttribute::from_u8(a).is_flash())
            {
                dirty = true;
            }
        }
        // Limit catch-up after a suspended process or a long window-manager stall.
        if next <= now {
            next = now + PERIOD;
        }
        let screen = guest.bus.screen();
        // Present at most once per host frame during acceleration; guest
        // frames still execute in full. Keep input responsive between batches.
        let fast = running && accelerated(guest, turbo);
        if (!fast || last_paint.elapsed() >= PERIOD)
            && (dirty
                || border != guest.bus.ula.border()
                || screen != &last
                || (running && raster.completed() != &last_raster))
        {
            border = guest.bus.ula.border();
            front
                .with_surface_frame(w, h, depth, true, |surface| {
                    paint(
                        surface,
                        screen,
                        border,
                        running.then(|| raster.completed()),
                        frame & 16 != 0,
                    )
                })
                .map_err(|e| e.to_string())?;
            last.copy_from_slice(screen);
            last_raster.clone_from(raster.completed());
            last_paint = SystemInstant::now();
            dirty = false;
        }
        let deadline = if fast {
            // An already expired deadline would skip queued input in X11.
            TimeDeadline::after::<SystemInstant>(Duration::from_millis(1)).unwrap()
        } else if running {
            let wait =
                next.saturating_duration_since(SystemInstant::now()).max(Duration::from_millis(1));
            TimeDeadline::after::<SystemInstant>(wait).unwrap()
        } else {
            TimeDeadline::Never
        };
        while let Some(event) = front.wait_event_until(deadline).map_err(|e| e.to_string())? {
            if let Some(key) = event.some_key() {
                if key.physical == Key::Fn(10) && key.state == KeyState::Press {
                    return Ok(());
                }
                if matches!(key.physical, Key::Fn(5..=8)) {
                    if key.state == KeyState::Press
                        && let Some(tape) = &mut guest.bus.tape
                    {
                        if key.physical == Key::Fn(8) {
                            turbo = !turbo;
                            next = SystemInstant::now() + PERIOD;
                            eprintln!("Tape turbo {}", if turbo { "on" } else { "off" });
                        } else if key.physical == Key::Fn(7) {
                            tape.set_auto_play(!tape.is_auto_play());
                            eprintln!(
                                "Tape auto {}",
                                if tape.is_auto_play() { "on" } else { "off" }
                            );
                        } else if key.physical == Key::Fn(6) {
                            tape.rewind();
                            eprintln!("Tape rewound (manual)");
                        } else if tape.is_playing() {
                            tape.pause();
                            eprintln!("Tape paused (manual)");
                        } else {
                            tape.play();
                            eprintln!(
                                "{}",
                                if tape.is_finished() {
                                    "End of tape"
                                } else {
                                    "Tape playing (manual)"
                                }
                            );
                        }
                    }
                } else {
                    keyboard.update(*key);
                }
            }
            match event.some_window() {
                Some(EventWindow::CloseRequested) => return Ok(()),
                Some(EventWindow::FocusLost) => keyboard = Keyboard::default(),
                Some(EventWindow::RedrawRequested) => dirty = true,
                Some(EventWindow::Resized(Some(size))) => {
                    w = size.w() as u16;
                    h = size.h() as u16;
                    dirty = true;
                }
                _ => {}
            }
            if dirty && !running {
                break;
            }
        }
    }
}

#[cfg(test)]
mod _test {
    use super::*;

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
