//
//! A software raster. Move the pointer to change the pattern, Escape to close.
//

use devela::{
    EventKind, EventWindow, IoResult, Key, RasterByteSlice, RasterFormat, RunWait, TimeDeadline,
    ext, is,
};
use devela_extend::Sdl3Backend;

fn main() -> IoResult<()> {
    let once = std::env::args().nth(1).as_deref() == Some("--once");
    let mut host = Sdl3Backend::open("devela · SDL3", 768, 512)?;
    let mut pixels = vec![0u8; 384 * 256 * 3];
    let (mut a, mut b) = (192, 128);
    loop {
        for (i, rgb) in pixels.chunks_exact_mut(3).enumerate() {
            let x = (i % 384) as i32 - a;
            let y = (i / 384) as i32 - b;
            let ring = ((x * x + y * y) >> 6) as u8;
            rgb.copy_from_slice(&[ring, (x ^ y) as u8, 255 - ring]);
        }
        let raster = RasterByteSlice::dense(RasterFormat::RGB8, ext![384, 256], &pixels).unwrap();
        host.present(raster)?;
        is! { once, return Ok(()) }
        match host.wait_event_until(TimeDeadline::Never)? {
            Some(EventKind::Window(EventWindow::CloseRequested)) => return Ok(()),
            Some(EventKind::Key(k)) if k.semantic == Key::Escape => return Ok(()),
            Some(EventKind::Mouse(m)) => {
                let [w, h] = host.size();
                a = (m.x as i64 * 384 / w.max(1) as i64).clamp(0, 383) as i32;
                b = (m.y as i64 * 256 / h.max(1) as i64).clamp(0, 255) as i32;
            }
            _ => {}
        }
    }
}
