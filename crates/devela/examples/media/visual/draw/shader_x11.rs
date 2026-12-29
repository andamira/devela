//
//! Animates a GLSL-style plasma in an X11 window, painted on the CPU by every thread.
//!
//! Each thread paints a band of rows into a shared RGB8 raster,
//! which is then painted into the window's surface.
//!
//! The same generic shader runs either per pixel, with `f32`,
//! or 8 pixels at a time, with a lane of 8 `f32` as its scalar.
//!
//! Build it in release mode: because in debug,
//! the `wide` lanes are much slower than single pixels.
//!
//! ```sh
//! cargo run --release --example draw_shader_x11 -F std,x11,draw,image,glsl
//! # with SIMD lanes from the `wide` crate:
//! RUSTFLAGS="-C target-cpu=native" \
//!   cargo run --release --example draw_shader_x11 -F std,x11,draw,image,glsl,dep_wide
//! ```
//!
//! using devela's workspace command wrapper:
//! ```sh
//! ./x rre draw_shader_x11 -F std,x11,draw,image,glsl
//! ./x --native rre draw_shader_x11 -F std,x11,draw,image,glsl,dep_wide
//! ./x +nightly --native --cfg nightly_simd rre draw_shader_x11 -F std,x11,draw,image,glsl
//! ```
//!
//! Press `L` to switch between lanes and single pixels,
//! `Q` or close the window to quit.
//

#![cfg_attr(nightly_simd, feature(portable_simd))] // for lane! _core_simd methods

use devela::{
    CanvasRasterExt, EventWindow, Key, KeyState, RasterFormat, RasterSlice, XError, XFrontend,
};
use devela::{GlslFloat, GlslVec2, GlslVec4, ext, g_swz, g_vec2, g_vec3, is, lane};
use std::{
    thread,
    time::{Duration, Instant},
};

const W: u32 = 640;
const H: u32 = 360;
const _: () = assert![W.is_multiple_of(8), "rows are painted in lanes of 8 pixels"];

lane!(auto Lane8 lanes(8); float(f32); glsl(f32););
/// The minimum duration of a frame, to stay near 60 frames per second.
const FRAME: Duration = Duration::from_micros(16_667);

fn main() -> Result<(), XError> {
    let mut front = XFrontend::open(100, 100, W as u16, H as u16)?;
    let depth = front.display().depth();

    let mut pixels = vec![[0_u8; 3]; (W * H) as usize];
    let threads = thread::available_parallelism().map_or(1, |n| n.get() as u32);
    let band = H.div_ceil(threads);
    println!("painting {W}×{H} with {threads} threads, {band} rows each");

    let mut lanes = true;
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
                && key.state == KeyState::Press
            {
                match key.physical {
                    Key::Q => return Ok(()),
                    Key::L => {
                        lanes = !lanes;
                        (frames, painting, report) = (0, Duration::ZERO, Instant::now());
                    }
                    _ => (),
                }
            }
        }
        let frame_start = Instant::now();
        paint(&mut pixels, band, start.elapsed().as_secs_f32(), lanes);
        painting += frame_start.elapsed();
        front.with_surface_frame(W as u16, H as u16, depth, true, |surface| {
            surface.canvas_paint(|cell| pixels[(cell.y() * W + cell.x()) as usize])
        })?;

        frames += 1;
        if report.elapsed() >= Duration::from_secs(2) {
            let fps = frames as f32 / report.elapsed().as_secs_f32();
            let mode = is![lanes, "lanes of 8", "per pixel"];
            println!("{fps:5.1} fps, painting {:?} per frame, {mode}", painting / frames);
            (frames, painting, report) = (0, Duration::ZERO, Instant::now());
        }
        if let Some(rest) = FRAME.checked_sub(frame_start.elapsed()) {
            thread::sleep(rest);
        }
    }
}

/// Paints the plasma at time `t`, with one thread per `band` of rows.
fn paint(pixels: &mut [[u8; 3]], band: u32, t: f32, lanes: bool) {
    thread::scope(|s| {
        for (i, rows) in pixels.chunks_mut((band * W) as usize).enumerate() {
            let y0 = i as u32 * band;
            s.spawn(move || is![lanes, paint_lanes(rows, y0, t), paint_pixels(rows, y0, t)]);
        }
    });
}

/// Paints the `rows` starting at row `y0`, one pixel at a time.
fn paint_pixels(rows: &mut [[u8; 3]], y0: u32, t: f32) {
    let res = g_vec2::new(W as f32, H as f32);
    let height = rows.len() as u32 / W;
    let mut canvas = RasterSlice::dense_mut(RasterFormat::RGB8, ext![W, height], rows)
        .expect("a valid band of rows");
    let Ok(()) = canvas.canvas_paint(|cell| {
        let frag_coord = g_vec2::frag_coord(cell.x(), y0 + cell.y(), H);
        g_swz!(plasma(frag_coord, res, t); x y z).to_unorm8()
    });
}

/// Paints the `rows` starting at row `y0`, 8 pixels at a time.
fn paint_lanes(rows: &mut [[u8; 3]], y0: u32, t: f32) {
    let res = GlslVec2::new(Lane8::splat(W as f32), Lane8::splat(H as f32));
    let t = Lane8::splat(t);
    let offsets = Lane8([0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5]);
    for (y, row) in rows.chunks_exact_mut(W as usize).enumerate() {
        let frag_y = Lane8::splat((H - 1 - (y0 + y as u32)) as f32 + 0.5);
        for (x, pixels) in row.chunks_exact_mut(8).enumerate() {
            let frag_coord = GlslVec2::new(offsets + (x * 8) as f32, frag_y);
            let c = plasma(frag_coord, res, t);
            for (i, pixel) in pixels.iter_mut().enumerate() {
                *pixel = g_vec3::new(c.x.0[i], c.y.0[i], c.z.0[i]).to_unorm8();
            }
        }
    }
}

/// A plasma at time `t`, in radians.
///
/// Shader by XorDev, ported to C++ by Tsoding in "Graphics API is irrelevant":
/// - <https://x.com/XorDev/status/1894123951401378051>
/// - <https://www.youtube.com/watch?v=xNX9H_ZkfNE>
/// - <https://gist.github.com/rexim/ef86bf70918034a5a57881456c0a0ccf>
fn plasma<S: GlslFloat>(frag_coord: GlslVec2<S>, res: GlslVec2<S>, t: S) -> GlslVec4<S> {
    let f = S::from_f32;
    let p = (frag_coord * f(2.0) - res) / res.y;
    let l = f(4.0) - f(4.0) * (f(0.7) - p.dot(p)).abs();
    let mut v = p * l;
    let mut o = GlslVec4::ZERO;
    for i in 1..=8 {
        let i = f(i as f32);
        v += (g_swz!(v; y x) * i + GlslVec2::new(S::ZERO, i) + t).cos() / i + f(0.7);
        o += (g_swz!(v; x y y x).sin() + S::ONE) * (v.x - v.y).abs();
    }
    let k = GlslVec4::new(f(-1.0), S::ONE, f(2.0), S::ZERO);
    ((GlslVec4::splat(l - f(4.0)) - k * p.y).exp() * f(5.0) / o).tanh()
}
