//
//! PCM sample and interleaved buffer conversions.
//

use crate::{PcmBuf, PcmSample};

impl PcmSample {
    /// Normalizes signed 16-bit PCM to `[-1, 1)`, preserving every input value.
    #[must_use]
    pub const fn i16_to_f32(sample: i16) -> f32 {
        sample as f32 * (1.0 / 32768.0)
    }

    /// Quantizes normalized PCM to signed 16-bit, rounding ties away from zero.
    ///
    /// Out-of-range values saturate. NaN becomes silence.
    #[must_use]
    pub const fn f32_to_i16(sample: f32) -> i16 {
        let scaled = sample as f64 * 32768.0;
        if scaled < 0.0 { (scaled - 0.5) as i16 } else { (scaled + 0.5) as i16 }
    }
}

impl PcmBuf<f32, &[f32]> {
    /// Renders a window of this interleaved clip into an interleaved destination.
    ///
    /// `start` counts **destination frames** from the beginning of the clip.
    /// Advance it by the returned frame count across successive output buffers.
    /// The unwritten tail is untouched. At the end of the clip this returns `Some(0)`.
    ///
    /// Duplicates mono and averages stereo when changing channel count.
    /// Linear interpolation holds the last sample until the clip ends.
    /// Downsampling has no anti-alias filter.
    ///
    /// Returns `None` before writing for zero rates, incomplete frames,
    /// non-f32 metadata or layouts other than mono and stereo.
    #[must_use]
    pub const fn render_linear(
        &self,
        start: u64,
        dst: &mut PcmBuf<f32, &mut [f32]>,
    ) -> Option<usize> {
        let (src_ch, dst_ch) = (self.channel_count(), dst.channel_count());
        let (src_hz, dst_hz) = (self.sample_rate() as u64, dst.sample_rate() as u64);
        if src_hz == 0
            || dst_hz == 0
            || src_ch > 2
            || dst_ch > 2
            || !matches!(self.sample(), PcmSample::F32)
            || !matches!(dst.sample(), PcmSample::F32)
        {
            return None;
        }
        let (Some(len), Some(cap)) = (self.frames(), dst.frames()) else { return None };

        // Compute the exact starting phase once. Only the remainder carries forward.
        let phase = start as u128 * src_hz as u128;
        let first = phase / dst_hz as u128;
        if first >= len as u128 {
            return Some(0);
        }
        let mut i = first as u64;
        let mut rem = (phase % dst_hz as u128) as u64;
        let (step, frac) = (src_hz / dst_hz, src_hz % dst_hz);
        let mut written = 0;
        while written < cap && i < len as u64 {
            let a = i as usize * src_ch;
            let b = if i + 1 < len as u64 { a + src_ch } else { a };
            let t = rem as f32 / dst_hz as f32;
            let left = self.data[a] + t * (self.data[b] - self.data[a]);
            let right = if src_ch == 1 {
                left
            } else {
                self.data[a + 1] + t * (self.data[b + 1] - self.data[a + 1])
            };
            if dst_ch == 1 {
                dst.data[written] = (left + right) * 0.5;
            } else {
                dst.data[written * 2] = left;
                dst.data[written * 2 + 1] = right;
            }
            written += 1;
            i += step;
            rem += frac;
            if rem >= dst_hz {
                rem -= dst_hz;
                i += 1;
            }
        }
        Some(written)
    }
}
