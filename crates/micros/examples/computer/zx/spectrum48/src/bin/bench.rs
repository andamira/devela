//
//! Measures ways of painting the 32×24 attribute cells, in T-states per cell.
//!
//! Each test paints the whole grid 8 times while the ROM counts the frames,
//! so the results are multiples of 11 T-states. A picture per frame needs 91 or less.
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

/// The number of pictures painted by each test.
const PICTURES: u8 = 8;

type Test = (&'static [u8], fn(&mut Canvas, u8));

static TESTS: [Test; 11] = [
    (b"CANVAS_PAINT, ONE COLOR", |canvas, t| {
        let Ok(()) = canvas.canvas_paint(|_| Attr::from_u8(t));
    }),
    (b"PAINT, ONE COLOR", |canvas, t| canvas.paint(|_, _| Attr::from_u8(t))),
    (b"PAINT_ROWS, ONE COLOR", |canvas, t| canvas.paint_rows(|_| move |_| Attr::from_u8(t))),
    (b"SOLID_RGB8", |canvas, t| canvas.paint(|x, y| Attr::solid_rgb8([x << 3, y << 3, t]))),
    (b"GRADIENT, CANVAS_PAINT", |canvas, t| {
        let Ok(()) = canvas.canvas_paint(|cell| gradient(cell.x() as u8, cell.y() as u8, t));
    }),
    (b"GRADIENT, PAINT_ROWS", |canvas, t| {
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
    (b"3 TABLE LOOKUPS", |canvas, t| {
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
    (b"COLUMN SUMS, 1 LOOKUP", |canvas, t| {
        let columns: [u8; 32] = black_box([t; 32]);
        for row in canvas.as_bytes_mut().as_chunks_mut::<32>().0 {
            for (cell, sum) in row.iter_mut().zip(&columns) {
                *cell = WAVE[sum.wrapping_add(t) as usize];
            }
        }
    }),
    (b"Q8.8 MUL", |canvas, t| canvas.paint(|x, y| show(value(x, t) * value(y, t)))),
    (b"Q8.8 SIN", |canvas, t| canvas.paint(|x, y| show(value(x ^ y, t).sin()))),
    (b"Q8.8 DIV", |canvas, t| canvas.paint(|x, y| show(value(x, t) / value(y, t)))),
];

spectrum_main! {
    unsafe {
        Spectrum::clear_bitmap();
        Spectrum::set_border(Color::Black);
    }
    let mut canvas = Canvas::new(unsafe { Spectrum::attributes_mut() });
    let mut frames = [0_u16; TESTS.len()];
    for (frames, (_, paint)) in frames.iter_mut().zip(&TESTS) {
        Z80::halt(); // starts with a new frame
        let start = unsafe { Spectrum::rom_frames() };
        for t in 0..PICTURES {
            paint(&mut canvas, black_box(t << 3));
        }
        *frames = unsafe { Spectrum::rom_frames() }.wrapping_sub(start);
    }

    canvas.fill(Attr::new(Color::White, Color::Black));
    print(0, 0, b"T-STATES PER CELL");
    let mut row = 2;
    for (frames, (name, _)) in frames.iter().zip(&TESTS) {
        print(0, row, name);
        // 69888 T-states per frame / 768 cells = 91
        print_number(31, row, u32::from(*frames) * 91 / u32::from(PICTURES));
        row += 2;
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
