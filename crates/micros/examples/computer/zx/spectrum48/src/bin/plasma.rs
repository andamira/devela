//
//! An animated plasma on the 32×24 attribute cells, from a shader written over `GlslFloat`.
//!
//! The shader is generic, so it also runs on a desktop with `f32`. Here it uses Q8.8 numbers.
//!
//! A sine takes about 14,000 T-states and a frame has 69,888, so the shader can't run in
//! every cell. It runs once at the start instead, to fill two tables that each frame reads:
//! - a wave, added up along the columns and the rows.
//! - a palette, that gives the color of each sum.
//

#![no_std]
#![no_main]

use devela::{GlslFloat, GlslVec3, fixed};
use devela_micros::{ComputerSpectrum48 as Spectrum, ProcessorZ80 as Z80, devela, spectrum_main};
use devela_micros::{SpectrumAttrCanvas, SpectrumAttribute as Attr, SpectrumColor as Color};

fixed! { struct Q8_8: (i16, 8) impl; ops(base, trig, glsl); }

/* the shader */

/// The height of the wave, in `0..=1`, at a fraction of a `turn`.
fn wave<S: GlslFloat>(turn: S) -> S {
    let f = S::from_f32;
    (turn * f(6.2832)).sin() * f(0.5) + f(0.5)
}
/// The color for a `value` in `0..=1`, that starts and ends in the same one.
fn palette<S: GlslFloat>(value: S) -> GlslVec3<S> {
    let f = S::from_f32;
    GlslVec3::new(wave(value), wave(value * f(2.0) + f(0.3)), wave(value * f(3.0) + f(0.6)))
}

/* the tables */

/// The wave in 256 steps, up to 63, so that the sum of 4 waves fits in a byte.
static mut WAVE: [u8; 256] = [0; 256];
/// The attribute for each sum.
static mut PALETTE: [u8; 256] = [0; 256];

/// Runs the shader to fill the tables, showing the palette meanwhile.
fn prepare(waves: &mut [u8; 256], colors: &mut [u8; 256], canvas: &mut SpectrumAttrCanvas) {
    let mut i = 0_u8;
    // One color for every 4 values is enough: there are only 15.
    for group in colors.as_chunks_mut::<4>().0 {
        let color = palette(turn(i));
        let channel = |c: Q8_8| c.to_bits().clamp(0, 255) as u8;
        let attr = Attr::solid_rgb8([channel(color.x), channel(color.y), channel(color.z)]);
        *group = [attr.to_u8(); 4];
        canvas.set(i >> 3, 12, attr);
        i = i.wrapping_add(4);
    }
    for height in waves {
        *height = (wave(turn(i)).to_bits() >> 2).clamp(0, 63) as u8;
        i = i.wrapping_add(1);
    }
}
/// Returns `i / 256`.
fn turn(i: u8) -> Q8_8 {
    Q8_8::from_bits(i16::from(i))
}

/* the frames */

/// Paints the plasma at time `t`, with a table lookup and an addition per cell.
fn paint(canvas: &mut SpectrumAttrCanvas, waves: &[u8; 256], colors: &[u8; 256], t: u8) {
    let wave = |i: u8| waves[i as usize];
    // Two waves along the columns, that move in opposite directions.
    let mut columns = [0; 32];
    let (mut a, mut b) = (t, t.wrapping_mul(2));
    for sum in &mut columns {
        *sum = wave(a) + wave(b);
        (a, b) = (a.wrapping_add(5), b.wrapping_sub(11));
    }
    // Two waves along the rows, and the time to turn the palette.
    let (mut a, mut b) = (t.wrapping_mul(3), t);
    for row in canvas.as_bytes_mut().as_chunks_mut::<32>().0 {
        let height = (wave(a) + wave(b)).wrapping_add(t);
        for (cell, sum) in row.iter_mut().zip(&columns) {
            *cell = colors[sum.wrapping_add(height) as usize];
        }
        (a, b) = (a.wrapping_add(7), b.wrapping_sub(13));
    }
}

spectrum_main! {
    unsafe {
        Spectrum::clear_bitmap(); // cells show their paper
        Spectrum::set_border(Color::Black);
    }
    let mut canvas = SpectrumAttrCanvas::new(unsafe { Spectrum::attributes_mut() });
    canvas.fill(Attr::solid(Color::Black, false));

    // SAFETY: nothing else accesses them
    let (waves, colors) = unsafe { (&mut *&raw mut WAVE, &mut *&raw mut PALETTE) };
    prepare(waves, colors, &mut canvas);

    let mut t = 0_u8;
    loop {
        Z80::halt(); // waits for the next frame
        paint(&mut canvas, waves, colors, t);
        t = t.wrapping_add(1);
    }
}
