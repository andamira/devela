//
//! Animated color waves on the 32×24 attribute cells, painted through a devela canvas.
//

#![no_std]
#![no_main]

use devela::CanvasRasterExt;
use devela_micros::{ComputerSpectrum48 as Spectrum, ProcessorZ80 as Z80, devela, spectrum_main};
use devela_micros::{SpectrumAttrCanvas, SpectrumAttribute as Attr, SpectrumColor as Color};

spectrum_main! {
    unsafe {
        Spectrum::clear_bitmap(); // cells show their paper
        Spectrum::set_border(Color::Black);
    }
    let mut canvas = SpectrumAttrCanvas::new(unsafe { Spectrum::attributes_mut() });
    let mut t = 0_u8;
    loop {
        Z80::halt(); // waits for the next frame
        paint(&mut canvas, t);
        t = t.wrapping_add(4);
    }
}

/// Paints three triangle waves, one per channel, moving with `t`.
fn paint(canvas: &mut SpectrumAttrCanvas, t: u8) {
    let wave = |v: u8| if v < 128 { v << 1 } else { !v << 1 };
    let Ok(()) = canvas.canvas_paint(|cell| {
        let (x, y) = (cell.x() as u8, cell.y() as u8);
        Attr::solid_rgb8([
            wave((x << 3).wrapping_add(t)),
            wave((y * 10).wrapping_add(t >> 1)),
            wave((x + y).wrapping_mul(5).wrapping_sub(t)),
        ])
    });
}
