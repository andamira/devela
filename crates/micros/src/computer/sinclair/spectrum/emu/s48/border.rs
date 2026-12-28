//
//! Instruction-timed capture of the ULA border, independent of presentation.
//

use super::S;
use crate::SpectrumColor;

#[doc = crate::_tags!(hw display)]
/// A completed 48K border raster, sampled in eight-pixel (four-T-state) groups.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", struct Spectrum48BorderFrame),
    test_size_of(Spectrum48BorderFrame = 17472),
}]
/// Coordinates are relative to the 256×192 bitmap origin. The conventional
/// visible border extends 48 pixels around the bitmap; a frontend can crop it.
/// Samples under the bitmap also contain the border latch, not display pixels.
#[derive(Clone, PartialEq, Eq)]
pub struct Spectrum48BorderFrame {
    samples: [SpectrumColor; Self::SAMPLES],
}

impl Spectrum48BorderFrame {
    /// Samples per frame, including blanking intervals.
    pub const SAMPLES: usize = S::FRAME_TSTATES as usize / 4;

    /// A frame with a uniform border latch.
    pub const fn new(color: SpectrumColor) -> Self {
        Self { samples: [color; Self::SAMPLES] }
    }

    /// Returns the raster's border latch at a visible pixel location.
    ///
    /// The top left bitmap pixel corresponds to nominal T-state 14,336.
    /// Returns None outside the conventional visible area.
    pub fn color_at(&self, x: i32, y: i32) -> Option<SpectrumColor> {
        if !(-48..304).contains(&x) || !(-48..240).contains(&y) {
            return None;
        }
        let tstate = (64 + y) * i32::from(S::SCANLINE_TSTATES) + x.div_euclid(2);
        Some(self.samples[tstate as usize / 4])
    }

    fn fill(&mut self, start: u32, end: u32, color: SpectrumColor) {
        // Each sample represents the latch at the beginning of its group.
        self.samples[start.div_ceil(4) as usize..end.div_ceil(4) as usize].fill(color);
    }
}

#[doc = crate::_tags!(hw display state)]
/// Optional allocation-free capture of the current and last completed border frames.
#[doc = crate::_doc_meta!{
    location("computer/sinclair/spectrum/emu", struct Spectrum48Border),
    #[cfg(target_pointer_width = "32")]
    test_size_of(Spectrum48Border = 34948),
    #[cfg(target_pointer_width = "64")]
    test_size_of(Spectrum48Border = 34952),
}]
///
/// Use with `Spectrum48Machine::step_with_border` or `frame_with_border`.
/// The capture is separate from the machine so headless emulation need not
/// allocate raster storage. Border changes are timed at instruction boundaries;
/// the color changes at the end of the instruction, not at its bus cycle.
pub struct Spectrum48Border {
    frames: [Spectrum48BorderFrame; 2],
    writing: usize,
}

impl Spectrum48Border {
    /// Starts capturing with the given initial latch color.
    pub const fn new(color: SpectrumColor) -> Self {
        Self {
            frames: [Spectrum48BorderFrame::new(color), Spectrum48BorderFrame::new(color)],
            writing: 0,
        }
    }

    /// Last completed frame (initially uniform).
    pub const fn completed(&self) -> &Spectrum48BorderFrame {
        &self.frames[self.writing ^ 1]
    }

    // The machine applies a new OUT value at instruction completion.
    // The old latch covers the interval, including any frame overshoot.
    pub(super) fn record(&mut self, phase: u32, elapsed: u32, color: SpectrumColor) {
        let end = phase + elapsed;
        self.frames[self.writing].fill(phase, end.min(S::FRAME_TSTATES), color);
        if end >= S::FRAME_TSTATES {
            self.writing ^= 1;
            self.frames[self.writing].fill(0, end - S::FRAME_TSTATES, color);
        }
    }
}

#[cfg(test)]
mod _test {
    use super::*;
    use SpectrumColor::{Black, Blue, Yellow};

    #[test]
    fn raster_coordinates() {
        let mut frame = Spectrum48BorderFrame::new(Black);
        let t = 64 * 224;
        frame.fill(t - 16, t - 8, Blue);
        frame.fill(t - 8, t, Yellow);
        assert_eq!(frame.color_at(-33, 0), Some(Black));
        assert_eq!(frame.color_at(-32, 0), Some(Blue));
        assert_eq!(frame.color_at(-17, 0), Some(Blue));
        assert_eq!(frame.color_at(-16, 0), Some(Yellow));
        assert_eq!(frame.color_at(-1, 0), Some(Yellow));
        assert_eq!(frame.color_at(0, 0), Some(Black));
        assert_eq!(frame.color_at(-32, 1), Some(Black));
        assert_eq!(frame.color_at(-49, 0), None);
        assert_eq!(frame.color_at(0, 240), None);
    }

    #[test]
    fn frame_carry_and_group_boundaries() {
        let mut border = Spectrum48Border::new(Black);
        let end = S::FRAME_TSTATES;
        border.record(0, end - 2, Blue);
        border.record(end - 2, 5, Yellow);
        assert!(border.completed().samples.iter().all(|&c| c == Blue));
        border.record(3, end - 3, Black);
        let samples = &border.completed().samples;
        assert_eq!(samples[0], Yellow);
        assert!(samples[1..].iter().all(|&c| c == Black));
    }
}
