//
//! Paints GLSL-style fragment shaders on the CPU, and saves the result as a PPM image.
//!
//! The whole canvas is painted with a plasma,
//! and a triangle on top with the signed distance to a circle.
//!
//! ```sh
//! cargo run --release --example draw_shader -F std,draw,glsl,pnm
//!
//! # alternatively:
//! ./x rre draw_shader -F std,draw,glsl,pnm
//! ```
//

use devela::{CanvasRasterExt, Glsl, Pnm, Position2, RasterFormat, RasterSlice, ext, pos};
use devela::{g_swz, g_vec2, g_vec3, g_vec4};
use std::{fs, time::Instant};

const W: u32 = 960;
const H: u32 = 540;
const OUT: &str = "draw_shader.ppm";

fn main() {
    let mut pixels = vec![[0_u8; 3]; (W * H) as usize];
    let mut canvas = RasterSlice::dense_mut(RasterFormat::RGB8, ext![W, H], &mut pixels)
        .expect("a valid RGB8 raster");

    let res = g_vec2::new(W as f32, H as f32);
    let frag = |cell: Position2<u32>| g_vec2::frag_coord(cell.x(), cell.y(), H);
    let rgb = |color: g_vec4| g_swz!(color; x y z).to_unorm8();

    let start = Instant::now();
    let Ok(()) = canvas.canvas_paint(|cell| rgb(plasma(frag(cell), res, 1.0)));
    let (a, b, c) = (pos![180, 500], pos![480, 20], pos![780, 500]);
    let Ok(()) = canvas.canvas_paint_triangle(a, b, c, |cell| rgb(circle(frag(cell), res)));
    println!("painted {W}×{H} in {:?}", start.elapsed());

    let mut ppm = vec![0_u8; pixels.len() * 3 + 32];
    let len = Pnm::encode_p6_rgb8(pixels.as_flattened(), W as usize, H as usize, &mut ppm)
        .expect("a buffer large enough");
    fs::write(OUT, &ppm[..len]).expect("a writable file");
    println!("saved {OUT}");
}

/// The signed distance to a circle, colored inside and out.
///
/// <https://www.shadertoy.com/view/3ltSW2>
fn circle(frag_coord: g_vec2, res: g_vec2) -> g_vec4 {
    let p = (frag_coord * 2.0 - res) / res.y;
    let d = p.length() - 0.5;
    let mut col = if d > 0.0 { g_vec3::new(0.9, 0.6, 0.3) } else { g_vec3::new(0.65, 0.85, 1.0) };
    col *= 1.0 - (-6.0 * d.abs()).exp();
    col *= 0.8 + 0.2 * (150.0 * d).cos();
    col = col.mix(g_vec3::ONE, 1.0 - Glsl::smoothstep(0.0, 0.01, d.abs()));
    col.extend(1.0)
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
