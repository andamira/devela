//
//! A plasma with the full resolution of 256×192 pixels, that flows by changing only the colors.
//!
//! It has the same shader as `plasma`, which moves its waves but only paints 32×24 cells.
//! Here the waves are drawn once. The bitmap takes too long to redraw it in each frame,
//! but not the 768 attributes, where the colors turn.
//!
//! Each cell of 8×8 pixels can only have two colors. They are two consecutive ones of the
//! palette, and `SpectrumPixelCanvas::paint_levels` mixes them with an ordered dithering,
//! interpolating the waves from the corners of the cells.
//

#![no_std]
#![no_main]

use devela::{GlslFloat, GlslVec3, fixed};
use devela_micros::{ComputerSpectrum48 as Spectrum, ProcessorZ80 as Z80, devela, spectrum_main};
use devela_micros::{
    SpectrumAttrCanvas, SpectrumAttribute as Attr, SpectrumColor as Color, SpectrumPixelCanvas,
};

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
/// The attributes that mix each of the 16 colors of the palette (paper) with the next (ink).
static mut MIXES: [Attr; 16] = [Attr::from_u8(0); 16];
/// The color of the paper in each cell, as an index of the palette.
static mut LEVELS: [u8; 768] = [0; 768];

/// Runs the shader to fill the tables.
fn prepare(waves: &mut [u8; 256], mixes: &mut [Attr; 16]) {
    let turn = |i: u8| Q8_8::from_bits(i16::from(i)); // i / 256
    let color = |i: u8| {
        let color = palette(turn(i << 4));
        let channel = |c: Q8_8| c.to_bits().clamp(0, 255) as u8;
        Attr::solid_rgb8([channel(color.x), channel(color.y), channel(color.z)])
    };
    let mut paper = color(0);
    let mut i = 0_u8;
    for mix in mixes {
        i += 1;
        let ink = color(i & 15);
        // All of them bright, or the edges of the cells would show where it changes.
        *mix = Attr::new(ink.paper(), paper.paper()).bright();
        paper = ink;
    }
    let mut i = 0_u8;
    for height in waves {
        *height = (wave(turn(i)).to_bits() >> 2).clamp(0, 63) as u8;
        i = i.wrapping_add(1);
    }
}

/* the drawing */

/// Returns the sum of 4 waves in the corner of a cell.
fn height(column: u8, row: u8, waves: &[u8; 256]) -> u8 {
    let wave = |i: u8| waves[i as usize];
    let (x, y) = (column.wrapping_mul(8), row << 3);
    // One wave only depends on the row, and bends another. The other two are diagonal.
    let bend = wave(y.wrapping_mul(2));
    bend + wave(x.wrapping_add(y))
        + wave(x.wrapping_mul(2).wrapping_sub(y))
        + wave(x.wrapping_add(bend))
}

spectrum_main! {
    // SAFETY: nothing else accesses the display, nor the tables
    let mut canvas = SpectrumPixelCanvas::new(unsafe { Spectrum::screen_mut() });
    let (waves, mixes, levels) =
        unsafe { (&mut *&raw mut WAVE, &mut *&raw mut MIXES, &mut *&raw mut LEVELS) };
    unsafe { Spectrum::set_border(Color::Black) };
    canvas.attrs().fill(Attr::solid(Color::Black, false));
    prepare(waves, mixes);

    let mut cells = levels.iter_mut();
    canvas.paint_levels(
        |column, row| height(column, row, waves),
        |_, _, color| {
            if let Some(level) = cells.next() {
                *level = color;
            }
            mixes[(color & 15) as usize]
        },
    );

    let mut t = 0_u8;
    loop {
        for _ in 0..4_u8 {
            Z80::halt(); // waits for the next frame
        }
        t = t.wrapping_add(1);
        turn_colors(&mut canvas.attrs(), levels, mixes, t);
    }
}

/// Moves the colors of every cell `t` places in the palette.
fn turn_colors(canvas: &mut SpectrumAttrCanvas, levels: &[u8; 768], mixes: &[Attr; 16], t: u8) {
    // Turning the palette once is cheaper than each cell.
    let mut turned = [0; 16];
    let mut i = t;
    for attr in &mut turned {
        *attr = mixes[(i & 15) as usize].to_u8();
        i = i.wrapping_add(1);
    }
    for (cell, level) in canvas.as_bytes_mut().iter_mut().zip(levels) {
        *cell = turned[(level & 15) as usize];
    }
}
