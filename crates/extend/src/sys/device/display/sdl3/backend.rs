//
//!
//

use ::sdl3::{EventPump, pixels::PixelFormat, surface::Surface, video::Window};
use devela::{Duration, Event, RunBackend, RunWait, SystemInstant, TimeDeadline};
use devela::{IoError, IoErrorKind, IoResult};
use devela::{RasterByteSlice, RasterFormat};

#[doc = crate::_tags!(platform runtime)]
/// A resizable [SDL3 window](https://docs.rs/sdl3/0.23/sdl3/video/struct.Window.html)
/// with a software display surface and event pump.
#[doc = crate::_doc_meta!{
    location("sys/device/display", struct Sdl3Backend),
    #[cfg(target_pointer_width = "32")]
    test_size_of(Sdl3Backend = 36|288; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(Sdl3Backend = 72|576; niche Option),
}]
/// Use on the main thread. This host owns the single SDL event pump.
/// Mouse coordinates and resize events use window units, independent of raster size.
///
/// The keys have their position as the physical one, and as the semantic one what they give
/// in the layout of the user, with the modifiers. Shift and the like are also keys.
pub struct Sdl3Backend {
    frame: Option<Surface<'static>>,
    window: Window,
    pump: EventPump,
    pads: Option<super::gamepad::Pads>,
    pub(super) buttons: devela::EventButtons,
    pub(super) mods: devela::KeyMods,
}

impl Sdl3Backend {
    /// Opens a window with an initial size in window units.
    pub fn open(title: &str, width: u32, height: u32) -> IoResult<Self> {
        if width == 0 || height == 0 || title.contains('\0') {
            return Err(IoErrorKind::InvalidInput.into());
        }
        let sdl = ::sdl3::init().map_err(IoError::other)?;
        let video = sdl.video().map_err(IoError::other)?;
        let pump = sdl.event_pump().map_err(IoError::other)?;
        let window =
            video.window(title, width, height).resizable().build().map_err(IoError::other)?;
        Ok(Self {
            frame: None,
            window,
            pump,
            pads: None,
            buttons: devela::EventButtons::new(),
            mods: devela::KeyMods::new(),
        })
    }

    /// Changes the title of the window. It can't have a nul character.
    pub fn set_title(&mut self, title: &str) -> IoResult<()> {
        self.window.set_title(title).map_err(IoError::other)
    }

    /// Returns the current window width and height.
    pub fn size(&self) -> [u32; 2] {
        self.window.size().into()
    }

    /// Copies a nonempty raster, stretching it to fill the window with nearest sampling.
    ///
    /// The format can be `RGB8`, `RGBX8` or `BGRX8`.
    /// The staging surface is reused until the source dimensions or format change.
    pub fn present(&mut self, src: RasterByteSlice<&[u8]>) -> IoResult<()> {
        let layout = src.layout();
        let [w, h] = src.extent().dim;
        let (format, bytes_per_pixel) = match src.format() {
            RasterFormat::RGB8 => (PixelFormat::RGB24, 3),
            RasterFormat::RGBX8 => (PixelFormat::RGBX32, 4),
            RasterFormat::BGRX8 => (PixelFormat::BGRX32, 4),
            _ => return Err(IoErrorKind::InvalidInput.into()),
        };
        if layout.bytes_per_pixel != bytes_per_pixel
            || w == 0
            || h == 0
            || w > i32::MAX as u32 / u32::from(bytes_per_pixel)
            || h > i32::MAX as u32
            || !layout.min_len_bytes().is_some_and(|n| n <= src.bytes().len())
        {
            return Err(IoErrorKind::InvalidInput.into());
        }
        if self
            .frame
            .as_ref()
            .is_none_or(|f| f.size() != (w, h) || f.pixel_format_enum() != format)
        {
            self.frame = Some(Surface::new(w, h, format).map_err(IoError::other)?);
        }
        let frame = self.frame.as_mut().unwrap();
        let pitch = frame.pitch() as usize;
        let row = w as usize * usize::from(bytes_per_pixel);
        frame.with_lock_mut(|bytes| {
            for y in 0..h {
                let from = layout.row_offset_bytes(y).unwrap();
                let to = pitch * y as usize;
                bytes[to..to + row].copy_from_slice(&src.bytes()[from..from + row]);
            }
        });
        let mut dst = self.window.surface(&self.pump).map_err(IoError::other)?;
        frame
            .blit_scaled(None, &mut dst, None, ::sdl3::sys::surface::SDL_SCALEMODE_NEAREST)
            .map_err(IoError::other)?;
        dst.update_window().map_err(IoError::other)
    }
}

impl RunBackend for Sdl3Backend {
    type Event = Event;
    type Error = IoError;
    type Context<'a> = &'a mut Self;

    fn collect_events(&mut self, out: &mut [Event]) -> IoResult<usize> {
        let mut n = 0;
        while n < out.len() {
            let Some(raw) = self.pump.poll_event() else { break };
            if let Some(event) = self.address(raw)? {
                out[n] = event;
                n += 1;
            }
        }
        Ok(n)
    }

    fn context(&mut self) -> Self::Context<'_> {
        self
    }
}

impl RunWait<SystemInstant> for Sdl3Backend {
    type Source = SystemInstant;
    type Event = Event;
    type Error = IoError;
    fn wait_config(&self) {}

    fn wait_event_until(
        &mut self,
        deadline: TimeDeadline<SystemInstant>,
    ) -> IoResult<Option<Event>> {
        loop {
            let dt = deadline.remaining::<SystemInstant>().unwrap_or(Duration::from_secs(3600));
            if dt.is_zero() {
                return Ok(None);
            }
            let ms = dt.as_nanos().div_ceil(1_000_000).min(3_600_000) as u32;
            ::sdl3::clear_error();
            if let Some(raw) = self.pump.wait_event_timeout_ms(ms) {
                if let Some(event) = self.address(raw)? {
                    return Ok(Some(event));
                }
            } else {
                let error = ::sdl3::get_error();
                if !error.to_string().is_empty() {
                    return Err(IoError::other(error));
                }
            }
        }
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use devela::{Boundary1d, EventWindow, RasterLayout, ext};
    use devela::{EventKind, EventTarget};

    #[test]
    #[ignore = "run in a separate process with SDL_VIDEO_DRIVER=dummy"]
    fn sdl3_dummy() -> IoResult<()> {
        let mut host = Sdl3Backend::open("headless", 32, 24)?;
        host.enable_gamepads()?;
        let id = host.window.id();
        let raw = ::sdl3::event::Event::Window {
            timestamp: 0,
            window_id: id,
            win_event: ::sdl3::event::WindowEvent::FocusGained,
        };
        assert_eq!(host.address(raw)?.unwrap().target, EventTarget::Window(devela::WindowId(id)));
        let layout = RasterLayout::interleaved(ext![1, 2], 3, 4, Boundary1d::Lower);
        let raster =
            RasterByteSlice::new(RasterFormat::RGB8, layout, &[1, 2, 3, 99, 4, 5, 6]).unwrap();
        host.present(raster)?;
        let frame = host.frame.as_ref().unwrap();
        let stride = frame.pitch() as usize;
        frame.with_lock(|bytes| {
            assert_eq!(&bytes[..3], &[4, 5, 6]);
            assert_eq!(&bytes[stride..stride + 3], &[1, 2, 3]);
        });
        let bgrx = [3, 2, 1, 0, 6, 5, 4, 0];
        host.present(RasterByteSlice::dense(RasterFormat::BGRX8, ext![2, 1], &bgrx).unwrap())?;
        let shown = host.window.surface(&host.pump).map_err(IoError::other)?;
        assert_eq!(shown.pixel_format_enum(), PixelFormat::XRGB8888);
        shown.with_lock(|bytes| assert_eq!(bytes[..3], [3, 2, 1]));
        let mut out = [Event::default()];
        while host.collect_events(&mut out)? != 0 {}
        let deadline = TimeDeadline::after::<SystemInstant>(Duration::from_millis(5)).unwrap();
        assert!(host.wait_event_until(deadline)?.is_none());
        assert!(deadline.remaining::<SystemInstant>() == Some(Duration::ZERO));
        let events = ::sdl3::init().unwrap().event().unwrap();
        events.push_event(::sdl3::event::Event::Quit { timestamp: 0 }).unwrap();
        assert_eq!(host.collect_events(&mut [])?, 0);
        let limit = TimeDeadline::after::<SystemInstant>(Duration::from_secs(1)).unwrap();
        assert!(matches!(
            host.wait_event_until(limit)?,
            Some(Event {
                target: EventTarget::Global,
                kind: EventKind::Window(EventWindow::CloseRequested),
                ..
            })
        ));
        Ok(())
    }
}

impl Sdl3Backend {
    /// Enables mapped controllers. Already connected pads and hotplugged pads
    /// produce device-targeted events through both polling and waiting.
    /// Leave disabled when a separate input provider handles gamepads.
    pub fn enable_gamepads(&mut self) -> IoResult<()> {
        if self.pads.is_none() {
            self.pads = Some(super::gamepad::Pads::open()?);
        }
        Ok(())
    }

    fn address(&mut self, raw: ::sdl3::event::Event) -> IoResult<Option<Event>> {
        let target = match raw.get_window_id() {
            Some(id) => devela::EventTarget::Window(devela::WindowId(id)),
            None if matches!(raw, ::sdl3::event::Event::Quit { .. }) => devela::EventTarget::Global,
            None => {
                return match &mut self.pads {
                    Some(pads) => pads.translate(raw),
                    None => Ok(None),
                };
            }
        };
        Ok(self.translate(raw).map(|kind| Event::new_with(target, kind, None)))
    }
}
