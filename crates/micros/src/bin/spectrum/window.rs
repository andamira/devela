//
//! The X11 frontend.
//

use devela::{Duration, EventWindow, Position2, TimeDeadline, is};
use devela::{XError, XFrontend, XImageMode, XSurfaceFrame};
use devela_micros::{
    Spectrum48Change as Change, Spectrum48Frontend, Spectrum48Host, Spectrum48Session as Session,
    Spectrum48Window as View, SpectrumColor,
};
use std::time::Instant;

pub(super) struct Window;

impl Spectrum48Frontend for Window {
    const PLACE: &str = "in a window";

    fn run(&mut self, session: Session<'_>) -> Result<(), String> {
        run(session)
    }
}

/// Copies the last drawing to the window.
fn paint(view: &View, surface: &mut XSurfaceFrame<'_>) -> Result<(), XError> {
    let stride = surface.bytes_per_line() as usize;
    let mut last: &[u8] = &[];
    for (y, row) in view.rows().enumerate() {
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

/// Shows a session until it's closed.
///
/// A slow host may skip presentations, but each guest frame runs in full.
fn run(mut session: Session<'_>) -> Result<(), String> {
    let error = |e: XError| e.to_string();
    let mut size = View::SIZE;
    let mut front =
        XFrontend::open_with(XImageMode::Cpu, 40, 40, size[0], size[1]).map_err(error)?;
    front.set_title(&View::title(&session));
    let depth = front.display().depth();
    let mut view = View::new(size, &session);
    let mut next_draw = Instant::now();
    let mut pending = Change::Picture;
    loop {
        pending = pending.max(session.advance()?);
        is! { pending == Change::Quit, return Ok(()) }
        if pending == Change::Layout {
            front.set_title(&View::title(&session));
            view = View::new(size, &session);
            pending = Change::Picture;
        }
        let now = Instant::now();
        if pending == Change::Picture && now >= next_draw {
            view.draw(&session);
            front
                .with_surface_frame(size[0], size[1], depth, true, |surface| paint(&view, surface))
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
                let left = next_draw.saturating_duration_since(Instant::now());
                is! { left == Duration::ZERO, break }
                wait = Some(wait.map_or(left, |wait| wait.min(left)));
            }
            let deadline = wait.and_then(TimeDeadline::after::<Instant>);
            let deadline = deadline.unwrap_or(TimeDeadline::Never);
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
