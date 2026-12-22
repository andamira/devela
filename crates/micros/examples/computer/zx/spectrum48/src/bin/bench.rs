//
//! Measures ways of painting the 32×24 attribute cells, and of calculating with Q8.8 numbers.
//!
//! Each test paints the whole grid some times while the ROM counts the frames.
//! The results are T-states per cell, and a picture per frame needs 91 or less.
//! Those of the calculations include painting them, and preparing their operands.
//

#![no_std]
#![no_main]

use core::hint::black_box;
use devela::{CanvasRasterExt, fixed};
use devela_micros::{ComputerSpectrum48 as Spectrum, ProcessorZ80 as Z80, devela, spectrum_main};
use devela_micros::{
    SpectrumAttrCanvas as Canvas, SpectrumAttribute as Attr, SpectrumColor as Color,
};

fixed! { struct Q8_8: (i16, 8) impl; ops(base, trig); }

/// A name, the number of pictures to paint, and how to paint each one.
type Test = (&'static [u8], u8, fn(&mut Canvas, u8));

static TESTS: [Test; 22] = [
    (b"CANVAS_PAINT, ONE COLOR", 8, |canvas, t| {
        let Ok(()) = canvas.canvas_paint(|_| Attr::from_u8(t));
    }),
    (b"PAINT, ONE COLOR", 8, |canvas, t| canvas.paint(|_, _| Attr::from_u8(t))),
    (b"PAINT_ROWS, ONE COLOR", 8, |canvas, t| {
        canvas.paint_rows(|_| move |_| Attr::from_u8(t))
    }),
    (b"SOLID_RGB8", 8, |canvas, t| canvas.paint(|x, y| Attr::solid_rgb8([x << 3, y << 3, t]))),
    (b"GRADIENT, CANVAS_PAINT", 8, |canvas, t| {
        let Ok(()) = canvas.canvas_paint(|cell| gradient(cell.x() as u8, cell.y() as u8, t));
    }),
    (b"GRADIENT, PAINT_ROWS", 8, |canvas, t| {
        canvas.paint_rows(|y| {
            let green = wave((y * 10).wrapping_add(t >> 1));
            let (mut red, mut blue) = (t, (y * 5).wrapping_sub(t));
            move |_| {
                let attr = Attr::solid_rgb8([wave(red), green, wave(blue)]);
                (red, blue) = (red.wrapping_add(8), blue.wrapping_add(5));
                attr
            }
        });
    }),
    (b"3 TABLE LOOKUPS", 8, |canvas, t| {
        canvas.paint_rows(|y| {
            let row = WAVE[(y << 3).wrapping_add(t) as usize];
            let (mut a, mut b) = (t, y.wrapping_sub(t));
            move |_| {
                let sum = row.wrapping_add(WAVE[a as usize]).wrapping_add(WAVE[b as usize]);
                (a, b) = (a.wrapping_add(5), b.wrapping_add(11));
                Attr::from_u8(WAVE[sum as usize])
            }
        });
    }),
    (b"COLUMN SUMS, 1 LOOKUP", 8, |canvas, t| {
        let columns: [u8; 32] = black_box([t; 32]);
        for row in canvas.as_bytes_mut().as_chunks_mut::<32>().0 {
            for (cell, sum) in row.iter_mut().zip(&columns) {
                *cell = WAVE[sum.wrapping_add(t) as usize];
            }
        }
    }),
    (b"COLUMN SUMS, BY INDEX", 8, |canvas, t| {
        let columns: [u8; 32] = black_box([t; 32]);
        canvas.paint_rows(|_| {
            |x| Attr::from_u8(WAVE[columns[(x & 31) as usize].wrapping_add(t) as usize])
        });
    }),
    (b"COLUMN SUMS, ITERATOR", 8, |canvas, t| {
        let columns: [u8; 32] = black_box([t; 32]);
        canvas.paint_rows(|_| {
            let mut sums = columns.iter();
            move |_| {
                let sum = sums.next().map_or(0, |sum| *sum);
                Attr::from_u8(WAVE[sum.wrapping_add(t) as usize])
            }
        });
    }),
    (b"Q8.8 MUL", 8, |canvas, t| canvas.paint(|x, y| show(value(x, t) * value(y, t)))),
    (b"Q8.8 MUL, 16 BITS", 8, |canvas, t| {
        canvas.paint(|x, y| show(mul_16(value(x, t), value(y, t))));
    }),
    (b"Q8.8 SIN", 2, |canvas, t| canvas.paint(|x, y| show(value(x ^ y, t).sin()))),
    (b"Q8.8 SIN, 16 BITS", 4, |canvas, t| canvas.paint(|x, y| show(sin_16(value(x ^ y, t))))),
    (b"SIN TABLE, NO RADIANS", 8, |canvas, t| {
        canvas.paint(|x, y| show(Q8_8::from_bits(SINE[(x ^ y).wrapping_add(t) as usize])));
    }),
    (b"Q8.8 DIV", 1, |canvas, t| canvas.paint(|x, y| show(value(x, t) / value(y, t)))),
    (b"Q8.8 DIV, 16 BITS", 4, |canvas, t| {
        canvas.paint(|x, y| show(div_16(value(x, t), value(y, t))));
    }),
    (b"U16 MUL", 8, |canvas, t| {
        canvas.paint(|x, y| show_16(word(x, t).wrapping_mul(word(y, t))));
    }),
    (b"U32 MUL", 4, |canvas, t| {
        canvas.paint(|x, y| show_32(double(x, y, t).wrapping_mul(double(y, t, x))));
    }),
    (b"U32 SHIFT BY 7", 8, |canvas, t| canvas.paint(|x, y| show_32(double(x, y, t) >> 7))),
    (b"U16 DIV", 4, |canvas, t| canvas.paint(|x, y| show_16(word(x, t) / word(y, 1)))),
    (b"U32 DIV", 1, |canvas, t| {
        canvas.paint(|x, y| show_32(double(x, y, t) / u32::from(word(y, 1))));
    }),
];

spectrum_main! {
    unsafe {
        Spectrum::clear_bitmap();
        Spectrum::set_border(Color::Black);
    }
    let mut canvas = Canvas::new(unsafe { Spectrum::attributes_mut() });
    let mut frames = [0_u16; TESTS.len()];
    for (frames, (_, pictures, paint)) in frames.iter_mut().zip(&TESTS) {
        Z80::halt(); // starts with a new frame
        let start = unsafe { Spectrum::rom_frames() };
        for t in 0..*pictures {
            paint(&mut canvas, black_box(t << 3));
        }
        *frames = unsafe { Spectrum::rom_frames() }.wrapping_sub(start);
    }

    canvas.fill(Attr::new(Color::White, Color::Black));
    print(0, 0, b"T-STATES PER CELL");
    let mut row = 1;
    for (frames, (name, pictures, _)) in frames.iter().zip(&TESTS) {
        print(0, row, name);
        // 69888 T-states per frame / 768 cells = 91
        print_number(31, row, u32::from(*frames) * 91 / u32::from(*pictures));
        row += 1;
    }
    loop {
        Z80::halt();
    }
}

/* the tests */

/// A triangle wave.
const fn wave(v: u8) -> u8 {
    if v < 128 { v << 1 } else { !v << 1 }
}
/// The triangle wave as a table.
static WAVE: [u8; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < 256 {
        table[i] = wave(i as u8);
        i += 1;
    }
    table
};

/// The color of a cell in the `gradient` example.
fn gradient(x: u8, y: u8, t: u8) -> Attr {
    Attr::solid_rgb8([
        wave((x << 3).wrapping_add(t)),
        wave((y * 10).wrapping_add(t >> 1)),
        wave((x + y).wrapping_mul(5).wrapping_sub(t)),
    ])
}

/// A value from 1 to 2.2.
fn value(v: u8, t: u8) -> Q8_8 {
    Q8_8::from_bits(i16::from(v) * 8 + i16::from(t) + 256)
}
fn show(value: Q8_8) -> Attr {
    Attr::from_u8(value.to_bits() as u8)
}

/// The operands of the primitive operations, joined from bytes at no cost.
fn word(low: u8, high: u8) -> u16 {
    u16::from_le_bytes([low, high])
}
fn double(a: u8, b: u8, c: u8) -> u32 {
    u32::from_le_bytes([a, b, c, 1])
}
/// These keep the whole result, so the compiler can't calculate only a part.
fn show_16(value: u16) -> Attr {
    Attr::from_u8(black_box(value) as u8)
}
fn show_32(value: u32) -> Attr {
    Attr::from_u8(black_box(value) as u8)
}

/* Q8.8 operations that never use more than 16 bits */

/// The product, rounded down and wrapping, from the products of the halves.
fn mul_16(a: Q8_8, b: Q8_8) -> Q8_8 {
    let (a, b) = (a.to_bits(), b.to_bits());
    let (a_high, a_low) = (a >> 8, a & 0xFF);
    let (b_high, b_low) = (b >> 8, b & 0xFF);
    let low = (a_low as u16).wrapping_mul(b_low as u16) >> 8;
    Q8_8::from_bits(
        (a_high.wrapping_mul(b_high) << 8)
            .wrapping_add(a_high.wrapping_mul(b_low))
            .wrapping_add(a_low.wrapping_mul(b_high))
            .wrapping_add(low as i16),
    )
}

/// The sine of 256ths of a turn, from a Q4.12 that has more precision.
static SINE: [i16; 256] = {
    fixed! { struct Q4_12: (i16, 12) impl; ops(base, trig); }
    let mut table = [0; 256];
    let mut i = 0;
    while i < 256 {
        let radians = Q4_12::from_f64(i as f64 * core::f64::consts::TAU / 256.0);
        table[i] = (radians.sin().to_bits() + 8) >> 4;
        i += 1;
    }
    table
};
/// The sine of an angle in radians, interpolated.
fn sin_16(angle: Q8_8) -> Q8_8 {
    let a = angle.to_bits();
    // Radians to 256ths of a turn: 256/2π is 40 + 190/256. Whole turns wrap around.
    let turn = a
        .wrapping_mul(40)
        .wrapping_add((a >> 8) * 190)
        .wrapping_add((((a & 0xFF) as u16 * 190) >> 8) as i16) as u16;
    let (i, fraction) = ((turn >> 8) as u8, (turn & 0xFF) as i16);
    let (start, end) = (SINE[i as usize], SINE[i.wrapping_add(1) as usize]);
    Q8_8::from_bits(start + (((end - start) * fraction) >> 8))
}

/// The quotient, rounded towards zero and wrapping, bit by bit.
///
/// Dividing by zero doesn't panic, and returns a meaningless value.
fn div_16(a: Q8_8, b: Q8_8) -> Q8_8 {
    let (a, b) = (a.to_bits(), b.to_bits());
    // As the dividend leaves `n` by the top, the quotient enters by the bottom.
    let (mut n, d, mut rest) = (a.unsigned_abs(), b.unsigned_abs(), 0_u16);
    for bit in 0..24_u8 {
        rest <<= 1;
        // The last 8 bits of the dividend are the zeros of `a << 8`.
        if bit < 16 && n & 0x8000 != 0 {
            rest |= 1;
        }
        n <<= 1;
        if rest >= d {
            rest -= d;
            n |= 1;
        }
    }
    let quotient = n as i16;
    Q8_8::from_bits(if (a < 0) != (b < 0) { quotient.wrapping_neg() } else { quotient })
}

/* text, with the font in the ROM */

fn print(column: u8, row: u8, text: &[u8]) {
    let mut column = column;
    for &c in text {
        let glyph = unsafe { &Spectrum::rom_font()[(c - b' ') as usize] };
        for (y, &bits) in (row * 8..).zip(glyph) {
            unsafe { Spectrum::write_bitmap_byte(column, y, bits) };
        }
        column += 1;
    }
}
/// Prints a number that ends at `column`.
fn print_number(mut column: u8, row: u8, mut n: u32) {
    loop {
        print(column, row, &[b'0' + (n % 10) as u8]);
        n /= 10;
        if n == 0 {
            break;
        }
        column -= 1;
    }
}
