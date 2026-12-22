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

static TESTS: [Test; 21] = [
    (b"CANVAS_PAINT, ONE COLOR", 8, |canvas, t| {
        let Ok(()) = canvas.canvas_paint(|_| Attr::from_u8(t));
    }),
    (b"PAINT, ONE COLOR", 8, |canvas, t| canvas.paint(|_, _| Attr::from_u8(t))),
    (b"PAINT_ROWS, ONE COLOR", 8, |canvas, t| {
        canvas.paint_rows(|_| move |_| Attr::from_u8(t))
    }),
    (b"SOLID_RGB8", 8, |canvas, t| canvas.paint(|x, y| Attr::solid_rgb8([x << 3, y << 3, t]))),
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
    (b"COLUMN SUMS, ALIGNED", 8, |canvas, t| {
        let columns: [u8; 32] = black_box([t; 32]);
        canvas.paint_rows(|_| {
            |x| Attr::from_u8(ALIGNED.0[columns[(x & 31) as usize].wrapping_add(t) as usize])
        });
    }),
    (b"COLUMN SUMS, ALL ALIGNED", 8, |canvas, t| {
        // SAFETY: nothing else accesses them
        let columns = unsafe { &mut *&raw mut COLUMNS.0 };
        columns.fill(t);
        let columns = &*black_box(columns);
        canvas.paint_rows(|_| {
            |x| Attr::from_u8(ALIGNED.0[columns[x as usize].wrapping_add(t) as usize])
        });
    }),
    (b"Q8.8 MUL", 8, |canvas, t| canvas.paint(|x, y| show(value(x, t) * value(y, t)))),
    (b"Q8.8 MUL, BYTE LOOPS", 8, |canvas, t| {
        canvas.paint(|x, y| show(mul_8(value(x, t), value(y, t))));
    }),
    (b"Q8.8 SIN", 2, |canvas, t| canvas.paint(|x, y| show(value(x ^ y, t).sin()))),
    (b"Q8.8 SIN, SHIFTS", 8, |canvas, t| canvas.paint(|x, y| show(sin_8(value(x ^ y, t))))),
    (b"SIN TABLE, NO RADIANS", 8, |canvas, t| {
        canvas.paint(|x, y| show(Q8_8::from_bits(SINE[(x ^ y).wrapping_add(t) as usize])));
    }),
    (b"Q8.8 DIV", 1, |canvas, t| canvas.paint(|x, y| show(value(x, t) / value(y, t)))),
    (b"Q8.8 DIV, BYTE LOOPS", 4, |canvas, t| {
        canvas.paint(|x, y| show(div_8(value(x, t), value(y, t))));
    }),
    (b"U8 MUL, BYTE LOOP", 8, |canvas, t| canvas.paint(|x, y| show_16(mul_u8(x ^ t, y ^ t)))),
    (b"U16 MUL", 8, |canvas, t| {
        canvas.paint(|x, y| show_16(word(x, t).wrapping_mul(word(y, t))));
    }),
    (b"U32 MUL", 4, |canvas, t| {
        canvas.paint(|x, y| show_32(double(x, y, t).wrapping_mul(double(y, t, x))));
    }),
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

/// The triangle wave, aligned so that the index is the low byte of its address.
#[repr(align(256))]
struct Aligned([u8; 256]);
static ALIGNED: Aligned = Aligned(WAVE);
static mut COLUMNS: Aligned = Aligned([0; 256]);

/* Q8.8 operations with 8-bit counters, and without products */

/// The product of two bytes.
fn mul_u8(a: u8, mut b: u8) -> u16 {
    let mut product = 0_u16;
    for _ in 0..8_u8 {
        product <<= 1;
        if b & 0x80 != 0 {
            product += u16::from(a);
        }
        b <<= 1;
    }
    product
}

/// The product, rounded down and wrapping.
fn mul_8(a: Q8_8, b: Q8_8) -> Q8_8 {
    let negative = (a.to_bits() < 0) != (b.to_bits() < 0);
    let (mut a, b) = (a.to_bits().unsigned_abs(), b.to_bits().unsigned_abs());
    let [mut low, mut high] = b.to_le_bytes();
    // The fraction of `b`, from its lowest bit: each step halves the sum.
    let (mut product, mut lost) = (0_u16, 0_u8);
    for _ in 0..8_u8 {
        if low & 1 != 0 {
            product += a;
        }
        lost |= product as u8 & 1;
        product >>= 1;
        low >>= 1;
    }
    // The integer part of `b`: each step doubles `a`. Small numbers end soon.
    while high != 0 {
        if high & 1 != 0 {
            product = product.wrapping_add(a);
        }
        a <<= 1;
        high >>= 1;
    }
    Q8_8::from_bits(match (negative, lost) {
        (false, _) => product,
        (true, 0) => product.wrapping_neg(),
        (true, _) => !product, // -product - 1
    } as i16)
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
fn sin_8(angle: Q8_8) -> Q8_8 {
    let a = angle.to_bits();
    // Radians to 256ths of a turn, multiplying by 256/2π = 40.7437
    // as 32 + 8 + 1/2 + 1/4 - 1/128 + 1/512. Whole turns wrap around.
    let high = a >> 8;
    let eight = a << 3;
    let half = a >> 1;
    let turn = (eight << 2)
        .wrapping_add(eight)
        .wrapping_add(half)
        .wrapping_add(half >> 1)
        .wrapping_sub(high << 1)
        .wrapping_add(high >> 1);
    let [fraction, i] = turn.to_le_bytes();
    let (start, end) = (SINE[i as usize], SINE[i.wrapping_add(1) as usize]);
    // The step between two values is 7 at most: 3 bits.
    let step = (end - start) as i8;
    let (mut bits, mut sum) = (step.unsigned_abs(), 0_u8);
    for _ in 0..3_u8 {
        // From the lowest bit, halving the sum: a rough product by the fraction.
        sum >>= 1;
        if bits & 1 != 0 {
            sum += fraction >> 1;
        }
        bits >>= 1;
    }
    let sum = i16::from(sum >> 5);
    Q8_8::from_bits(if step < 0 { start - sum } else { start + sum })
}

/// The quotient, rounded towards zero and wrapping.
///
/// Dividing by zero doesn't panic, and returns a meaningless value.
fn div_8(a: Q8_8, b: Q8_8) -> Q8_8 {
    let negative = (a.to_bits() < 0) != (b.to_bits() < 0);
    let (a, b) = (a.to_bits().unsigned_abs(), b.to_bits().unsigned_abs());
    let [low, high] = a.to_le_bytes();
    // The dividend is `a << 8`, divided byte by byte. The first ones are often smaller than `b`.
    let mut rest = u16::from(high);
    if rest >= b {
        rest = 0;
        div_byte(&mut rest, high, b); // this quotient would overflow
    }
    let quotient = if rest == 0 && u16::from(low) < b {
        rest = u16::from(low);
        0
    } else {
        div_byte(&mut rest, low, b)
    };
    let quotient = i16::from_le_bytes([div_byte(&mut rest, 0, b), quotient]);
    Q8_8::from_bits(if negative { quotient.wrapping_neg() } else { quotient })
}
/// Divides one more byte, updating the rest.
fn div_byte(rest: &mut u16, mut byte: u8, divisor: u16) -> u8 {
    let mut r = *rest;
    for _ in 0..8_u8 {
        r <<= 1;
        if byte & 0x80 != 0 {
            r |= 1;
        }
        // The quotient enters by the bottom, as the dividend leaves by the top.
        byte <<= 1;
        if r >= divisor {
            r -= divisor;
            byte |= 1;
        }
    }
    *rest = r;
    byte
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
