//
//! A software raster. Move the pointer to change the pattern, Escape to close.
//

use devela::{
    EventKind, EventWindow, IoResult, Key, RasterByteSlice, RasterFormat, RunWait, TimeDeadline,
    ext, is,
};
use devela_extend::Sdl3Backend;

fn main() -> IoResult<()> {
    let once = std::env::args().any(|a| a == "--once");
    let mut host = Sdl3Backend::open("devela · SDL3", 768, 512)?;
    if std::env::args().any(|a| a == "--gamepads") {
        host.enable_gamepads()?;
    }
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
        let Some(event) = host.wait_event_until(TimeDeadline::Never)? else { continue };
        match event.kind {
            EventKind::Gamepad(g) => println!("{:?} {g:?}", event.target),
            EventKind::Window(EventWindow::CloseRequested) => return Ok(()),
            EventKind::Key(k) if k.semantic == Key::Escape => return Ok(()),
            EventKind::Mouse(m) => {
                let [w, h] = host.size();
                a = (m.x as i64 * 384 / w.max(1) as i64).clamp(0, 383) as i32;
                b = (m.y as i64 * 256 / h.max(1) as i64).clamp(0, 255) as i32;
            }
            _ => {}
        }
    }
}
