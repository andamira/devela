//
//! The X11 frontend.
//

use devela::{Duration, Event, Position2, SystemInstant, TimeDeadline};
use devela::{XError, XFrontend, XImageMode, XSurfaceFrame};
use devela_micros::{
    Spectrum48Frontend, Spectrum48Session, Spectrum48Window, Spectrum48WindowHost, SpectrumColor,
};

pub(super) struct Window;

impl Spectrum48Frontend for Window {
    const PLACE: &str = "in a window";

    fn run(&mut self, session: Spectrum48Session<'_>) -> Result<(), String> {
        let [w, h] = Spectrum48Window::SIZE;
        let front = XFrontend::open_with(XImageMode::Cpu, 40, 40, w, h).map_err(error)?;
        Spectrum48Window::run(session, &mut Host(front))
    }
}

struct Host(XFrontend);

impl Spectrum48WindowHost for Host {
    fn set_title(&mut self, title: &str) {
        self.0.set_title(title);
    }
    fn present(&mut self, view: &Spectrum48Window) -> Result<(), String> {
        let [w, h] = view.size().map(|n| n as u16);
        let depth = self.0.display().depth();
        let paint = |surface: &mut XSurfaceFrame<'_>| paint(view, surface);
        self.0.with_surface_frame(w, h, depth, true, paint).map_err(error)
    }
    fn wait_event(&mut self, limit: Option<Duration>) -> Result<Option<Event>, String> {
        let deadline = limit.and_then(TimeDeadline::after::<SystemInstant>);
        self.0.wait_event_until(deadline.unwrap_or(TimeDeadline::Never)).map_err(error)
    }
}
fn error(error: XError) -> String {
    error.to_string()
}

/// Copies the last drawing to the window.
fn paint(view: &Spectrum48Window, surface: &mut XSurfaceFrame<'_>) -> Result<(), XError> {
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
