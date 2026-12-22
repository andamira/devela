//
//! Animated color waves on the 32×24 attribute cells, painted through a devela canvas.
//

#![no_std]
#![no_main]

use devela_micros::{ComputerSpectrum48 as Spectrum, ProcessorZ80 as Z80, devela, spectrum_main};
use devela_micros::{SpectrumAttrCanvas, SpectrumAttribute as Attr, SpectrumColor as Color};

spectrum_main! {
    unsafe {
        Spectrum::clear_bitmap(); // cells show their paper
        Spectrum::set_border(Color::Black);
    }
    let mut canvas = SpectrumAttrCanvas::new(unsafe { Spectrum::attributes_mut() });
    let mut t = 0_u8;

    // debug
    let start = unsafe { Spectrum::rom_frames() };
    for i in 0..16 { paint(&mut canvas, i * 4); }
    let frames = unsafe { Spectrum::rom_frames() }.wrapping_sub(start);
    canvas.fill(Attr::solid(Color::Black, false));
    for i in 0..frames.min(768) {
        canvas.set((i % 32) as u8, (i / 32) as u8, Attr::solid(Color::White, true));
    }
    loop { Z80::halt(); }
    //

    loop {
        Z80::halt(); // waits for the next frame
        paint(&mut canvas, t);
        t = t.wrapping_add(4);
    }
}

/// Paints three triangle waves, one per channel, moving with `t`.
fn paint(canvas: &mut SpectrumAttrCanvas, t: u8) {
    let wave = |v: u8| if v < 128 { v << 1 } else { !v << 1 };
    canvas.paint_rows(|y| {
        // Green only depends on the row. Red and blue grow by a fixed step in each column.
        let green = wave((y * 10).wrapping_add(t >> 1));
        let (mut red, mut blue) = (t, (y * 5).wrapping_sub(t));
        move |_x| {
            let attr = Attr::solid_rgb8([wave(red), green, wave(blue)]);
            (red, blue) = (red.wrapping_add(8), blue.wrapping_add(5));
            attr
        }
    });
}
