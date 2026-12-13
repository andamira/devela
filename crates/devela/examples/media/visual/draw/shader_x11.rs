//
//! Animates a GLSL-style plasma in an X11 window, painted on the CPU by every thread.
//!
//! Each thread paints a band of rows into a shared RGB8 raster,
//! which is then painted into the window's surface.
//!
//! ```sh
//! cargo run --release --example draw_shader_x11 -F std,x11,draw,image,glsl
//! ```
//!
//! Press `Q` or close the window to quit.
//

use devela::{CanvasRasterExt, EventWindow, Key, RasterFormat, RasterSlice, XError, XFrontend};
use devela::{ext, g_swz, g_vec2, g_vec4, is};
use std::{
    thread,
    time::{Duration, Instant},
};

const W: u32 = 640;
const H: u32 = 360;
/// The minimum duration of a frame, to stay near 60 frames per second.
const FRAME: Duration = Duration::from_micros(16_667);

fn main() -> Result<(), XError> {
    let mut front = XFrontend::open(100, 100, W as u16, H as u16)?;
    let depth = front.display().depth();

    let mut pixels = vec![[0_u8; 3]; (W * H) as usize];
    let threads = thread::available_parallelism().map_or(1, |n| n.get() as u32);
    let band = H.div_ceil(threads);
    println!("painting {W}×{H} with {threads} threads, {band} rows each");

    let start = Instant::now();
    let (mut frames, mut painting, mut report) = (0_u32, Duration::ZERO, Instant::now());
    loop {
        loop {
            let event = front.poll_event();
            is! { event.is_none(), break }
            if let Some(EventWindow::CloseRequested) = event.some_window() {
                return Ok(());
            }
            if let Some(key) = event.some_key()
                && key.physical == Key::Q
            {
                return Ok(());
            }
        }
        let frame_start = Instant::now();
        paint(&mut pixels, band, start.elapsed().as_secs_f32());
        painting += frame_start.elapsed();
        front.with_surface_frame(W as u16, H as u16, depth, true, |surface| {
            surface.canvas_paint(|cell| pixels[(cell.y() * W + cell.x()) as usize])
        })?;

        frames += 1;
        if report.elapsed() >= Duration::from_secs(2) {
            let fps = frames as f32 / report.elapsed().as_secs_f32();
            println!("{fps:5.1} fps, painting {:?} per frame", painting / frames);
            (frames, painting, report) = (0, Duration::ZERO, Instant::now());
        }
        if let Some(rest) = FRAME.checked_sub(frame_start.elapsed()) {
            thread::sleep(rest);
        }
    }
}

/// Paints the plasma at time `t`, with one thread per `band` of rows.
fn paint(pixels: &mut [[u8; 3]], band: u32, t: f32) {
    let res = g_vec2::new(W as f32, H as f32);
    thread::scope(|s| {
        for (i, rows) in pixels.chunks_mut((band * W) as usize).enumerate() {
            let y0 = i as u32 * band;
            s.spawn(move || {
                let height = rows.len() as u32 / W;
                let mut canvas = RasterSlice::dense_mut(RasterFormat::RGB8, ext![W, height], rows)
                    .expect("a valid band of rows");
                let Ok(()) = canvas.canvas_paint(|cell| {
                    let frag_coord = g_vec2::frag_coord(cell.x(), y0 + cell.y(), H);
                    g_swz!(plasma(frag_coord, res, t); x y z).to_unorm8()
                });
            });
        }
    });
}

/// A plasma at time `t`, in radians.
///
/// Shader by XorDev, ported to C++ by Tsoding in "Graphics API is irrelevant":
/// - <https://x.com/XorDev/status/1894123951401378051>
/// - <https://www.youtube.com/watch?v=xNX9H_ZkfNE>
/// - <https://gist.github.com/rexim/ef86bf70918034a5a57881456c0a0ccf>
fn plasma(frag_coord: g_vec2, res: g_vec2, t: f32) -> g_vec4 {
    let p = (frag_coord * 2.0 - res) / res.y;
    let l = 4.0 - 4.0 * (0.7 - p.dot(p)).abs();
    let mut v = p * l;
    let mut o = g_vec4::ZERO;
    for i in 1..=8 {
        let i = i as f32;
        v += (g_swz!(v; y x) * i + g_vec2::new(0.0, i) + t).cos() / i + 0.7;
        o += (g_swz!(v; x y y x).sin() + 1.0) * (v.x - v.y).abs();
    }
    ((l - 4.0 - p.y * g_vec4::new(-1.0, 1.0, 2.0, 0.0)).exp() * 5.0 / o).tanh()
}
