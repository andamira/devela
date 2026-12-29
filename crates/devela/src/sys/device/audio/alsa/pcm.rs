//
//! Defines [`AlsaPcmHandle`].
//
// TOC
// - struct AlsaPcmHandle
// - public impls
// - trait impls
// - internal helpers
//   - internal impls
//   - struct HwParams
//   - struct SwParams

use super::{_raw, order::AlsaChannelOrder};
use crate::{AlsaConfig, AlsaError, AudioChannels, PcmBuf, PcmLayout, PcmSampleType, PcmSpec};
#[cfg(ffi_alsa··)]
use crate::{Libc, Slice, c_void};
use crate::{Ptr, c_int, c_uint, is, whilst};

/// Samples copied per write when the device orders the channels differently.
#[cfg(ffi_alsa··)]
const REORDER_SAMPLES: usize = 1024;
/// Times an interrupted transfer is retried after recovering the stream.
#[cfg(ffi_alsa··)]
const MAX_RECOVERIES: usize = 3;
/// Periods in a buffer of the requested latency.
#[cfg(ffi_alsa··)]
const PERIODS: c_uint = 4;

#[doc = crate::_tags!(audio linux guard)]
/// Owned ALSA PCM stream handle.
///
/// Multichannel buffers follow [`AudioChannels::channels_expanded`].
/// They are reordered for the device according to its channel map,
/// or else to ALSA's conventional order, which exists for 4, 5, 6 and 8 channels.
///
/// Transfers recover from underruns, overruns and suspends, and are then retried.
/// The frames a capture stream lost meanwhile are not reported.
/// After [`drain`](Self::drain) or [`discard`](Self::discard),
/// the next transfer starts the stream again.
#[doc = crate::_doc_meta!{
    location("sys/device/audio/alsa", struct AlsaPcmHandle),
    #[cfg(target_pointer_width = "32")]
    test_size_of(AlsaPcmHandle = 32|256),
    #[cfg(target_pointer_width = "64")]
    test_size_of(AlsaPcmHandle = 40|320),
}]
#[derive(Debug)]
pub struct AlsaPcmHandle {
    raw: *mut _raw::snd_pcm_t,
    layout: Option<PcmLayout>,
    spec: Option<PcmSpec>,
    order: AlsaChannelOrder,
    config: AlsaConfig,
}

unsafe impl Send for AlsaPcmHandle {}
#[cfg(ffi_alsa··)]
impl Drop for AlsaPcmHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = _raw::snd_pcm_close(self.raw);
        }
    }
}

#[rustfmt::skip]
mod impl_traits {
    use super::*;
    use crate::{PcmDrain, PcmSink, PcmSinkPlanar, PcmSource, PcmSourcePlanar, PcmStream};

    impl PcmStream for AlsaPcmHandle {
        type Error = AlsaError;
        fn pcm_spec(&self) -> Option<PcmSpec> { self.spec }
        fn pcm_layout(&self) -> Option<PcmLayout> { self.layout }
    }
    impl PcmDrain for AlsaPcmHandle {
        fn drain(&mut self) -> Result<(), AlsaError> { self.drain() }
    }
    impl<T: PcmSampleType> PcmSink<T> for AlsaPcmHandle {
        fn write(&mut self, pcm: PcmBuf<T, &[T]>) -> Result<usize, AlsaError> { self.write(pcm) }
        fn write_all(&mut self, pcm: PcmBuf<T, &[T]>) -> Result<(), AlsaError> {
            self.write_all(pcm)
        }
    }
    impl<T: PcmSampleType> PcmSource<T> for AlsaPcmHandle {
        fn read(&mut self, pcm: PcmBuf<T, &mut [T]>) -> Result<usize, AlsaError> { self.read(pcm) }
        fn read_all(&mut self, pcm: PcmBuf<T, &mut [T]>) -> Result<(), AlsaError> {
            self.read_all(pcm)
        }
    }
    impl<T: PcmSampleType> PcmSinkPlanar<T> for AlsaPcmHandle {
        fn write_planar(&mut self, pcm: PcmBuf<T, &[&[T]]>) -> Result<usize, AlsaError> {
            self.write_planar(pcm)
        }
        fn write_all_planar(&mut self, pcm: PcmBuf<T, &[&[T]]>) -> Result<(), Self::Error> {
            self.write_all_planar(pcm)
        }
    }
    impl<T: PcmSampleType> PcmSourcePlanar<T> for AlsaPcmHandle {
        fn read_planar(&mut self, pcm: PcmBuf<T, &mut [&mut [T]]>) -> Result<usize, AlsaError> {
            self.read_planar(pcm)
        }
        fn read_all_planar(&mut self, pcm: PcmBuf<T, &mut [&mut [T]]>) -> Result<(), Self::Error> {
            self.read_all_planar(pcm)
        }
    }
}

#[cfg(ffi_alsa··)]
impl AlsaPcmHandle {
    /* configuration */

    /// Configures this PCM stream for interleaved read/write.
    ///
    /// Returns the actual spec accepted by ALSA. The sample rate may be adjusted.
    pub fn configure_interleaved(&mut self, spec: PcmSpec) -> Result<PcmSpec, AlsaError> {
        self.configure_access(spec, PcmLayout::Interleaved)
    }
    /// Configures this PCM stream for planar read/write.
    ///
    /// Returns the actual spec accepted by ALSA. The sample rate may be adjusted.
    pub fn configure_planar(&mut self, spec: PcmSpec) -> Result<PcmSpec, AlsaError> {
        self.configure_access(spec, PcmLayout::Planar)
    }
    /// Prepares this stream for I/O.
    pub fn prepare(&mut self) -> Result<(), AlsaError> {
        unsafe { AlsaError::result(_raw::snd_pcm_prepare(self.raw)) }
    }
    /// Waits until queued playback frames have been played.
    pub fn drain(&mut self) -> Result<(), AlsaError> {
        unsafe { AlsaError::result(_raw::snd_pcm_drain(self.raw)) }
    }
    /// Stops the stream and discards queued frames.
    pub fn discard(&mut self) -> Result<(), AlsaError> {
        unsafe { AlsaError::result(_raw::snd_pcm_drop(self.raw)) }
    }

    /// Returns the current latency of the stream in microseconds.
    ///
    /// For playback it is how long until a frame written now is heard.
    /// For capture it is how long ago the oldest unread frame was recorded.
    /// It is zero while the stream is stopped by an xrun, a drain or a discard.
    ///
    /// # Errors
    /// Returns [`AlsaError`] if the stream is not configured, or the device fails.
    #[allow(clippy::unnecessary_cast, reason = "frames are 32-bit on some targets")]
    pub fn latency_micros(&mut self) -> Result<u64, AlsaError> {
        let spec = self.spec.ok_or(AlsaError::Unconfigured)?;
        let frames = self.delay_frames()?;
        Ok(frames as u64 * 1_000_000 / u64::from(spec.sample_rate))
    }

    /* interleaved playback */

    /// Writes interleaved frames. Returns the number of frames written.
    pub fn write<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &[T]>) -> Result<usize, AlsaError> {
        self.validate_pcm(&pcm, PcmLayout::Interleaved)?;
        self.write_pcm(pcm)
    }
    /// Writes interleaved samples from a slice using the configured stream spec.
    /// Returns the number of frames written.
    pub fn write_from<T: PcmSampleType>(&mut self, data: &[T]) -> Result<usize, AlsaError> {
        let spec = self.spec_for_sample::<T>(PcmLayout::Interleaved)?;
        self.write_pcm(PcmBuf::from_interleaved(data, spec))
    }
    /// Writes all requested interleaved samples.
    pub fn write_all<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &[T]>) -> Result<(), AlsaError> {
        self.validate_pcm(&pcm, PcmLayout::Interleaved)?;
        self.write_all_pcm(pcm)
    }
    /// Writes all complete interleaved frames from the given sample slice.
    pub fn write_all_from<T: PcmSampleType>(&mut self, data: &[T]) -> Result<(), AlsaError> {
        let spec = self.spec_for_sample::<T>(PcmLayout::Interleaved)?;
        self.write_all_pcm(PcmBuf::from_interleaved(data, spec))
    }

    /* planar playback */

    /// Writes planar frames. Returns the number of frames written.
    pub fn write_planar<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &[&[T]]>,
    ) -> Result<usize, AlsaError> {
        self.validate_pcm(&pcm, PcmLayout::Planar)?;
        self.write_planar_pcm(pcm)
    }
    /// Writes all requested planar frames.
    pub fn write_all_planar<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &[&[T]]>,
    ) -> Result<(), AlsaError> {
        self.validate_pcm(&pcm, PcmLayout::Planar)?;
        self.write_all_planar_pcm(pcm)
    }

    /* interleaved capture */

    /// Reads interleaved frames. Returns the number of frames read.
    pub fn read<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &mut [T]>) -> Result<usize, AlsaError> {
        self.validate_pcm(&pcm, PcmLayout::Interleaved)?;
        self.read_pcm(pcm)
    }
    /// Reads interleaved samples into a slice using the configured stream spec.
    /// Returns the number of frames read.
    pub fn read_into<T: PcmSampleType>(&mut self, data: &mut [T]) -> Result<usize, AlsaError> {
        let spec = self.spec_for_sample::<T>(PcmLayout::Interleaved)?;
        self.read_pcm(PcmBuf::from_interleaved_mut(data, spec))
    }
    /// Reads all requested interleaved frames.
    pub fn read_all<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &mut [T]>,
    ) -> Result<(), AlsaError> {
        self.validate_pcm(&pcm, PcmLayout::Interleaved)?;
        self.read_all_pcm(pcm)
    }
    /// Reads all requested complete interleaved frames into the given sample slice.
    pub fn read_all_into<T: PcmSampleType>(&mut self, data: &mut [T]) -> Result<(), AlsaError> {
        let spec = self.spec_for_sample::<T>(PcmLayout::Interleaved)?;
        self.read_all_pcm(PcmBuf::from_interleaved_mut(data, spec))
    }

    /* planar capture */

    /// Reads planar frames. Returns the number of frames read.
    pub fn read_planar<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &mut [&mut [T]]>,
    ) -> Result<usize, AlsaError> {
        self.validate_pcm(&pcm, PcmLayout::Planar)?;
        self.read_planar_pcm(pcm)
    }
    /// Reads all requested planar frames.
    pub fn read_all_planar<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &mut [&mut [T]]>,
    ) -> Result<(), AlsaError> {
        self.validate_pcm(&pcm, PcmLayout::Planar)?;
        self.read_all_planar_pcm(pcm)
    }
}

// Public ALSA surface preserved when the native backend is unavailable.
#[cfg(not(ffi_alsa··))]
crate::items! {
    macro_rules! _unavailable { () => { Err(AlsaError::Unavailable) }; }
    #[allow(missing_docs, unused_variables)]
    impl AlsaPcmHandle {
        /* configuration */
        pub fn configure_interleaved(&mut self, spec: PcmSpec)
            -> Result<PcmSpec, AlsaError> { _unavailable!() }
        pub fn configure_planar(&mut self, spec: PcmSpec)
            -> Result<PcmSpec, AlsaError> { _unavailable!() }
        pub fn prepare(&mut self) -> Result<(), AlsaError> { _unavailable!() }
        pub fn drain(&mut self) -> Result<(), AlsaError> { _unavailable!() }
        pub fn discard(&mut self) -> Result<(), AlsaError> { _unavailable!() }
        pub fn latency_micros(&mut self) -> Result<u64, AlsaError> { _unavailable!() }
        /* interleaved playback */
        pub fn write<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &[T]>)
            -> Result<usize, AlsaError> { _unavailable!() }
        pub fn write_from<T: PcmSampleType>(&mut self, data: &[T])
            -> Result<usize, AlsaError> { _unavailable!() }
        pub fn write_all<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &[T]>)
            -> Result<(), AlsaError> { _unavailable!() }
        pub fn write_all_from<T: PcmSampleType>(&mut self, data: &[T])
            -> Result<(), AlsaError> { _unavailable!() }
        /* planar playback */
        pub fn write_planar<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &[&[T]]>)
            -> Result<usize, AlsaError> { _unavailable!() }
        pub fn write_all_planar<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &[&[T]]>)
            -> Result<(), AlsaError> { _unavailable!() }
        /* interleaved capture */
        pub fn read<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &mut [T]>)
            -> Result<usize, AlsaError> { _unavailable!() }
        pub fn read_into<T: PcmSampleType>(&mut self, data: &mut [T])
            -> Result<usize, AlsaError> { _unavailable!() }
        pub fn read_all<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &mut [T]>)
            -> Result<(), AlsaError> { _unavailable!() }
        pub fn read_all_into<T: PcmSampleType>(&mut self, data: &mut [T])
            -> Result<(), AlsaError> { _unavailable!() }
        /* planar capture */
        pub fn read_planar<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &mut [&mut [T]]>)
            -> Result<usize, AlsaError> { _unavailable!() }
        pub fn read_all_planar<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &mut [&mut [T]]>)
            -> Result<(), AlsaError> { _unavailable!() }
    }
}

/* private helpers */

#[cfg(ffi_alsa··)]
impl AlsaPcmHandle {
    pub(super) const unsafe fn from_raw(raw: *mut _raw::snd_pcm_t, config: AlsaConfig) -> Self {
        Self {
            raw,
            config,
            layout: None,
            spec: None,
            order: AlsaChannelOrder::IDENTITY,
        }
    }

    /* configuration and validation*/

    /// Configures this PCM stream for the given ALSA access mode.
    fn configure_access(
        &mut self,
        mut spec: PcmSpec,
        layout: PcmLayout,
    ) -> Result<PcmSpec, AlsaError> {
        if !spec.has_valid_rate() || spec.channel_count() == 0 {
            return Err(AlsaError::invalid_spec(spec));
        }
        unsafe {
            let hw = HwParams::new(self.raw)?;
            AlsaError::result(_raw::snd_pcm_hw_params_set_access(
                self.raw,
                hw.raw,
                layout.to_alsa(),
            ))?;
            AlsaError::result(_raw::snd_pcm_hw_params_set_format(
                self.raw,
                hw.raw,
                spec.sample.to_alsa(),
            ))?;
            let mut rate = spec.sample_rate as c_uint;
            AlsaError::result(_raw::snd_pcm_hw_params_set_rate_near(
                self.raw,
                hw.raw,
                &mut rate,
                Ptr::null_mut(),
            ))?;
            spec.sample_rate = rate;
            AlsaError::result(_raw::snd_pcm_hw_params_set_channels(
                self.raw,
                hw.raw,
                spec.channel_count() as c_uint,
            ))?;
            if let Some(latency_ms) = self.config.latency_ms {
                self.set_buffer_time(&hw, latency_ms)?;
            }
            AlsaError::result(_raw::snd_pcm_hw_params(self.raw, hw.raw))?;
            if self.config.latency_ms.is_some() {
                self.start_when_full()?;
            }
            self.prepare()?;
            self.order = self.device_order(spec.channels);
            self.spec = Some(spec);
            self.layout = Some(layout);
            Ok(spec)
        }
    }
    /// Asks for a buffer of the given duration, divided in a few periods.
    fn set_buffer_time(&mut self, hw: &HwParams, latency_ms: u32) -> Result<(), AlsaError> {
        let mut buffer_us = latency_ms.saturating_mul(1000);
        unsafe {
            AlsaError::result(_raw::snd_pcm_hw_params_set_buffer_time_near(
                self.raw,
                hw.raw,
                &mut buffer_us,
                Ptr::null_mut(),
            ))?;
            let mut period_us = buffer_us / PERIODS;
            AlsaError::result(_raw::snd_pcm_hw_params_set_period_time_near(
                self.raw,
                hw.raw,
                &mut period_us,
                Ptr::null_mut(),
            ))
        }
    }
    /// Makes a playback stream wait for a full buffer before starting.
    ///
    /// Otherwise it would start with the first frames, and underrun
    /// whenever they are written as they are needed.
    fn start_when_full(&mut self) -> Result<(), AlsaError> {
        unsafe {
            // a capture stream has to start with the first read
            is![_raw::snd_pcm_stream(self.raw) != _raw::SND_PCM_STREAM_PLAYBACK, return Ok(())];
            let (mut buffer, mut period) = (0, 0);
            AlsaError::result(_raw::snd_pcm_get_params(self.raw, &mut buffer, &mut period))?;
            is![period == 0, return Ok(())];
            let sw = SwParams::new(self.raw)?;
            let threshold = buffer / period * period;
            AlsaError::result(_raw::snd_pcm_sw_params_set_start_threshold(
                self.raw, sw.raw, threshold,
            ))?;
            AlsaError::result(_raw::snd_pcm_sw_params(self.raw, sw.raw))
        }
    }
    /// Returns the frames between the next one transferred and the speaker or microphone.
    fn delay_frames(&mut self) -> Result<_raw::snd_pcm_uframes_t, AlsaError> {
        unsafe {
            // updates the state, which some plugins only do when asked
            let avail = _raw::snd_pcm_avail_update(self.raw);
            let state = _raw::snd_pcm_state(self.raw);
            let stopped = [_raw::SND_PCM_STATE_SETUP, _raw::SND_PCM_STATE_XRUN];
            if _raw::snd_pcm_stream(self.raw) == _raw::SND_PCM_STREAM_PLAYBACK {
                // nothing is queued, but some plugins report otherwise
                is![stopped.contains(&state), return Ok(0)];
                // not started yet: some plugins can't tell the delay, but all know the room left
                if state == _raw::SND_PCM_STATE_PREPARED && avail >= 0 {
                    let (mut buffer, mut period) = (0, 0);
                    let status = _raw::snd_pcm_get_params(self.raw, &mut buffer, &mut period);
                    AlsaError::result(status)?;
                    return Ok(buffer.saturating_sub(avail as _raw::snd_pcm_uframes_t));
                }
            }
            let mut delay = 0;
            let status = _raw::snd_pcm_delay(self.raw, &mut delay);
            if status < 0 {
                // a capture stream that is stopped has nothing to read
                is![stopped.contains(&state), return Ok(0)];
                return Err(AlsaError::Code(status));
            }
            Ok(delay.max(0) as _raw::snd_pcm_uframes_t)
        }
    }
    /// Returns how the configured device orders the channels.
    fn device_order(&self, channels: AudioChannels) -> AlsaChannelOrder {
        unsafe {
            let map = _raw::snd_pcm_get_chmap(self.raw);
            is![map.is_null(), return AlsaChannelOrder::new(channels, None)];
            let positions = (&raw const (*map).pos).cast::<c_uint>();
            let positions = Slice::from_raw_parts(positions, (*map).channels as usize);
            let order = AlsaChannelOrder::new(channels, Some(positions));
            Libc::free(map.cast());
            order
        }
    }
    /// Validates that `pcm` matches the Rust sample type and configured stream.
    fn validate_pcm<T, B>(
        &self,
        pcm: &PcmBuf<T, B>,
        expected_layout: PcmLayout,
    ) -> Result<(), AlsaError>
    where
        T: PcmSampleType,
    {
        let spec = self.spec.ok_or(AlsaError::Unconfigured)?;
        let active_layout = self.layout.ok_or(AlsaError::LayoutUnconfigured)?;
        if active_layout != expected_layout {
            return Err(AlsaError::LayoutMismatch {
                active: active_layout,
                expected: expected_layout,
            });
        }
        if pcm.spec.sample != T::SAMPLE {
            return Err(AlsaError::SampleMismatch { pcm: pcm.spec.sample, ty: T::SAMPLE });
        }
        if pcm.spec != spec {
            return Err(AlsaError::SpecMismatch { buffer: pcm.spec, stream: spec });
        }
        Ok(())
    }
    /// Returns the configured spec if it matches the Rust sample type and layout.
    fn spec_for_sample<T>(&self, expected_layout: PcmLayout) -> Result<PcmSpec, AlsaError>
    where
        T: PcmSampleType,
    {
        let spec = self.spec.ok_or(AlsaError::Unconfigured)?;
        let active_layout = self.layout.ok_or(AlsaError::LayoutUnconfigured)?;
        if active_layout != expected_layout {
            return Err(AlsaError::layout_mismatch(active_layout, expected_layout));
        }
        if spec.sample != T::SAMPLE {
            return Err(AlsaError::sample_mismatch(spec.sample, T::SAMPLE));
        }
        Ok(spec)
    }
    /// Validates progress from a partial read/write operation.
    fn check_progress(n: usize, remaining: usize) -> Result<(), AlsaError> {
        is![n == 0, return Err(AlsaError::NoProgress)];
        is![n > remaining, return Err(AlsaError::frame_count_exceeded(n, remaining))];
        Ok(())
    }

    /* interleaved playback */

    /// Writes interleaved frames. Returns the number of frames written.
    fn write_pcm<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &[T]>) -> Result<usize, AlsaError> {
        let channels = pcm.channel_count();
        let frames = pcm.frames().ok_or_else(AlsaError::incomplete_frames)?;
        is![self.order.is_identity(), return self.writei(pcm.data, frames)];

        let mut reordered = [T::SILENCE; REORDER_SAMPLES];
        let mut done = 0;
        for chunk in pcm.data.chunks(REORDER_SAMPLES / channels * channels) {
            let reordered = &mut reordered[..chunk.len()];
            self.order.to_device(chunk, reordered, channels);
            let frames = chunk.len() / channels;
            match self.writei(reordered, frames) {
                Ok(written) => {
                    done += written;
                    is![written < frames, break];
                }
                // report the progress; a lasting error will show up in the next call
                Err(error) => {
                    is![done == 0, return Err(error)];
                    break;
                }
            }
        }
        Ok(done)
    }
    /// Writes `frames` interleaved frames from `data`, already in device order.
    fn writei<T>(&mut self, data: &[T], frames: usize) -> Result<usize, AlsaError> {
        let (raw, data) = (self.raw, data.as_ptr().cast::<c_void>());
        let frames = frames as _raw::snd_pcm_uframes_t;
        self.transfer(|| unsafe { _raw::snd_pcm_writei(raw, data, frames) })
    }
    /// Writes all requested interleaved frames.
    fn write_all_pcm<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &[T]>) -> Result<(), AlsaError> {
        let channels = pcm.channel_count();
        let frames = pcm.frames().ok_or_else(AlsaError::incomplete_frames)?;
        let mut done = 0;
        while done < frames {
            let offset = done * channels;
            let remaining = frames - done;
            let sub = PcmBuf::new(&pcm.data[offset..], pcm.spec);
            let n = self.write_pcm(sub)?;
            Self::check_progress(n, remaining)?;
            done += n;
        }
        Ok(())
    }

    /* planar playback */

    /// Writes planar frames. Returns the number of frames written.
    fn write_planar_pcm<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &[&[T]]>,
    ) -> Result<usize, AlsaError> {
        let frames = pcm.frames().ok_or_else(AlsaError::incomplete_frames)?;
        let frames = frames as _raw::snd_pcm_uframes_t;
        let planes = pcm.planes_len();
        let mut ptrs = [Ptr::null_mut(); AudioChannels::MAX_COUNT];
        is![planes > ptrs.len(), return Err(AlsaError::too_many_channels(planes, ptrs.len()))];
        whilst! { i in 0..planes; {
            ptrs[i] = pcm.data[self.order.source(i)].as_ptr().cast_mut().cast();
        }}
        let raw = self.raw;
        self.transfer(|| unsafe { _raw::snd_pcm_writen(raw, ptrs.as_mut_ptr(), frames) })
    }
    /// Writes all requested planar frames.
    fn write_all_planar_pcm<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &[&[T]]>,
    ) -> Result<(), AlsaError> {
        let frames = pcm.frames().ok_or_else(AlsaError::incomplete_frames)?;
        let planes_len = pcm.planes_len();
        let mut done = 0;
        while done < frames {
            let remaining = frames - done;
            let mut planes = [<&[T]>::default(); AudioChannels::MAX_COUNT];
            if planes_len > planes.len() {
                return Err(AlsaError::too_many_channels(planes_len, planes.len()));
            }
            whilst! { i in 0..planes_len; { planes[i] = &pcm.data[i][done..]; }}
            let sub = PcmBuf::from_planar(&planes[..planes_len], pcm.spec);
            let n = self.write_planar_pcm(sub)?;
            Self::check_progress(n, remaining)?;
            done += n;
        }
        Ok(())
    }

    /* interleaved capture */

    /// Reads interleaved frames. Returns the number of frames read.
    fn read_pcm<T: PcmSampleType>(
        &mut self,
        mut pcm: PcmBuf<T, &mut [T]>,
    ) -> Result<usize, AlsaError> {
        let channels = pcm.channel_count();
        let frames = pcm.frames().ok_or_else(AlsaError::incomplete_frames)?;
        let frames = frames as _raw::snd_pcm_uframes_t;
        let (raw, data) = (self.raw, pcm.data_mut());
        let buffer = data.as_mut_ptr().cast::<c_void>();
        let read = self.transfer(|| unsafe { _raw::snd_pcm_readi(raw, buffer, frames) })?;
        self.order.to_buffer(&mut data[..read * channels], channels);
        Ok(read)
    }
    /// Reads all requested interleaved frames.
    fn read_all_pcm<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &mut [T]>,
    ) -> Result<(), AlsaError> {
        let channel_count = pcm.channel_count();
        let frames = pcm.frames().ok_or_else(AlsaError::incomplete_frames)?;
        let mut done = 0;
        while done < frames {
            let offset = done * channel_count;
            let remaining = frames - done;
            let sub = PcmBuf::new(&mut pcm.data[offset..], pcm.spec);
            let n = self.read_pcm(sub)?;
            Self::check_progress(n, remaining)?;
            done += n;
        }
        Ok(())
    }

    /* planar capture */

    /// Reads planar frames. Returns the number of frames read.
    fn read_planar_pcm<T: PcmSampleType>(
        &mut self,
        mut pcm: PcmBuf<T, &mut [&mut [T]]>,
    ) -> Result<usize, AlsaError> {
        let frames = pcm.frames().ok_or_else(AlsaError::incomplete_frames)?;
        let frames = frames as _raw::snd_pcm_uframes_t;
        let planes = pcm.planes_len();
        let mut ptrs = [Ptr::null_mut(); AudioChannels::MAX_COUNT];
        is![planes > ptrs.len(), return Err(AlsaError::too_many_channels(planes, ptrs.len()))];
        let data = pcm.planes_mut();
        whilst! { i in 0..planes; { ptrs[i] = data[self.order.source(i)].as_mut_ptr().cast(); }}
        let raw = self.raw;
        self.transfer(|| unsafe { _raw::snd_pcm_readn(raw, ptrs.as_mut_ptr(), frames) })
    }
    /// Reads all requested planar frames.
    fn read_all_planar_pcm<T: PcmSampleType>(
        &mut self,
        mut pcm: PcmBuf<T, &mut [&mut [T]]>,
    ) -> Result<(), AlsaError> {
        let frames = pcm.frames().ok_or_else(AlsaError::incomplete_frames)?;
        let planes = pcm.planes_len();
        let data = pcm.planes_mut();
        let mut done = 0;
        while done < frames {
            let remaining = frames - done;
            let mut ptrs = [Ptr::null_mut(); AudioChannels::MAX_COUNT];
            is![planes > ptrs.len(), return Err(AlsaError::too_many_channels(planes, ptrs.len()))];
            whilst! { i in 0..planes; {
                ptrs[i] = data[self.order.source(i)][done..].as_mut_ptr().cast();
            }}
            let (raw, frames) = (self.raw, remaining as _raw::snd_pcm_uframes_t);
            let n =
                self.transfer(|| unsafe { _raw::snd_pcm_readn(raw, ptrs.as_mut_ptr(), frames) })?;
            Self::check_progress(n, remaining)?;
            done += n;
        }
        Ok(())
    }

    /* low-level result handling */

    /// Runs a transfer, repeating it after getting the stream ready again.
    ///
    /// That is needed after an xrun, a suspend, a signal, a drain or a discard.
    fn transfer(
        &mut self,
        mut io: impl FnMut() -> _raw::snd_pcm_sframes_t,
    ) -> Result<usize, AlsaError> {
        let mut recoveries = 0;
        loop {
            let frames = io();
            is![frames >= 0, return Ok(frames as usize)];
            let error = frames as c_int;
            // `drain` and `discard` leave the stream set up, which `recover` doesn't handle
            if unsafe { _raw::snd_pcm_state(self.raw) } == _raw::SND_PCM_STATE_SETUP {
                self.prepare()?;
            } else {
                AlsaError::result(unsafe { _raw::snd_pcm_recover(self.raw, error, 1) })?;
            }
            recoveries += 1;
            is![recoveries > MAX_RECOVERIES, return Err(AlsaError::Code(error))];
        }
    }
}

#[cfg(ffi_alsa··)]
struct HwParams {
    raw: *mut _raw::snd_pcm_hw_params_t,
}
#[cfg(ffi_alsa··)]
impl HwParams {
    fn new(pcm: *mut _raw::snd_pcm_t) -> Result<Self, AlsaError> {
        unsafe {
            let mut raw = Ptr::null_mut();
            AlsaError::result(_raw::snd_pcm_hw_params_malloc(&mut raw))?;
            let params = Self { raw }; // freed on drop from here on
            AlsaError::result(_raw::snd_pcm_hw_params_any(pcm, raw))?;
            Ok(params)
        }
    }
}
#[cfg(ffi_alsa··)]
impl Drop for HwParams {
    fn drop(&mut self) {
        unsafe { _raw::snd_pcm_hw_params_free(self.raw) }
    }
}

#[cfg(ffi_alsa··)]
struct SwParams {
    raw: *mut _raw::snd_pcm_sw_params_t,
}
#[cfg(ffi_alsa··)]
impl SwParams {
    /// Loads the current software parameters of a configured stream.
    fn new(pcm: *mut _raw::snd_pcm_t) -> Result<Self, AlsaError> {
        unsafe {
            let mut raw = Ptr::null_mut();
            AlsaError::result(_raw::snd_pcm_sw_params_malloc(&mut raw))?;
            let params = Self { raw }; // freed on drop from here on
            AlsaError::result(_raw::snd_pcm_sw_params_current(pcm, raw))?;
            Ok(params)
        }
    }
}
#[cfg(ffi_alsa··)]
impl Drop for SwParams {
    fn drop(&mut self) {
        unsafe { _raw::snd_pcm_sw_params_free(self.raw) }
    }
}
