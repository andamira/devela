//
//! Defines [`PulsePcmHandle`].
//
// TOC
// - struct PulsePcmHandle
// - public impls
// - trait impls
// - internal helpers
// - native calls

use super::_raw;
use crate::{PcmBuf, PcmLayout, PcmSampleType, PcmSpec, PulseError};

/// Samples interleaved or separated per transfer of a planar buffer.
const PLANAR_SAMPLES: usize = 1024;

#[doc = crate::_tags!(audio linux guard)]
/// Owned PulseAudio PCM stream.
#[doc = crate::_doc_meta!{
    location("sys/device/audio/pulse", struct PulsePcmHandle),
    #[cfg(target_pointer_width = "64")]
    test_size_of(PulsePcmHandle = 16|128),
}]
/// It is opened by [`Pulse`][crate::Pulse], with a fixed spec.
/// Its frames travel interleaved, so planar buffers are converted on the way,
/// and both kinds can be used on the same stream.
/// The connection is closed on drop, discarding what is still queued,
/// so call [`drain`](Self::drain) to hear the end of a playback.
///
/// Reads and writes block until all the given frames are transferred.
#[derive(Debug)]
pub struct PulsePcmHandle {
    raw: *mut _raw::pa_simple,
    spec: PcmSpec,
}

// SAFETY: the connection is not tied to the thread that creates it. It runs its own
// event loop thread, and every operation of the library locks it.
unsafe impl Send for PulsePcmHandle {}

#[cfg(ffi_pulse··)]
impl Drop for PulsePcmHandle {
    fn drop(&mut self) {
        // SAFETY: `raw` is a live connection, owned by this handle.
        unsafe { _raw::pa_simple_free(self.raw) }
    }
}

impl PulsePcmHandle {
    /* control */

    /// Returns the spec of the stream.
    pub const fn spec(&self) -> PcmSpec {
        self.spec
    }
    /// Waits until queued playback frames have been played.
    ///
    /// # Errors
    /// Returns [`PulseError`] on a capture stream, or if the connection fails.
    pub fn drain(&mut self) -> Result<(), PulseError> {
        self.native_drain()
    }
    /// Discards the queued frames.
    ///
    /// # Errors
    /// Returns [`PulseError`] if the connection fails.
    pub fn discard(&mut self) -> Result<(), PulseError> {
        self.native_flush()
    }
    /// Returns the estimated latency of the stream in microseconds.
    ///
    /// For playback it is how long until a frame written now is heard.
    /// For capture it is how long ago a frame read now was recorded.
    ///
    /// # Errors
    /// Returns [`PulseError`] if the connection fails,
    /// or if there is no timing information yet.
    pub fn latency_micros(&mut self) -> Result<u64, PulseError> {
        self.native_latency()
    }

    /* playback */

    /// Writes all the interleaved frames. Returns their number.
    ///
    /// # Errors
    /// Returns [`PulseError`] if the buffer doesn't match the stream,
    /// or if the connection fails.
    pub fn write<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &[T]>) -> Result<usize, PulseError> {
        self.validate::<T>(pcm.spec)?;
        self.write_pcm(pcm)
    }
    /// Writes all the interleaved samples of a slice. Returns the number of frames.
    ///
    /// # Errors
    /// The same as [`write`](Self::write).
    pub fn write_from<T: PcmSampleType>(&mut self, data: &[T]) -> Result<usize, PulseError> {
        self.write(PcmBuf::from_interleaved(data, self.spec))
    }
    /// Writes all the interleaved frames.
    ///
    /// # Errors
    /// The same as [`write`](Self::write).
    pub fn write_all<T: PcmSampleType>(&mut self, pcm: PcmBuf<T, &[T]>) -> Result<(), PulseError> {
        self.write(pcm).map(|_| ())
    }
    /// Writes all the interleaved samples of a slice.
    ///
    /// # Errors
    /// The same as [`write`](Self::write).
    pub fn write_all_from<T: PcmSampleType>(&mut self, data: &[T]) -> Result<(), PulseError> {
        self.write_from(data).map(|_| ())
    }

    /// Writes all the planar frames. Returns their number.
    ///
    /// # Errors
    /// The same as [`write`](Self::write).
    pub fn write_planar<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &[&[T]]>,
    ) -> Result<usize, PulseError> {
        self.validate::<T>(pcm.spec)?;
        self.write_planar_pcm(pcm)
    }
    /// Writes all the planar frames.
    ///
    /// # Errors
    /// The same as [`write`](Self::write).
    pub fn write_all_planar<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &[&[T]]>,
    ) -> Result<(), PulseError> {
        self.write_planar(pcm).map(|_| ())
    }

    /* capture */

    /// Fills the buffer with interleaved frames. Returns their number.
    ///
    /// # Errors
    /// Returns [`PulseError`] if the buffer doesn't match the stream,
    /// or if the connection fails.
    pub fn read<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &mut [T]>,
    ) -> Result<usize, PulseError> {
        self.validate::<T>(pcm.spec)?;
        self.read_pcm(pcm)
    }
    /// Fills the slice with interleaved samples. Returns the number of frames.
    ///
    /// # Errors
    /// The same as [`read`](Self::read).
    pub fn read_into<T: PcmSampleType>(&mut self, data: &mut [T]) -> Result<usize, PulseError> {
        let spec = self.spec;
        self.read(PcmBuf::from_interleaved_mut(data, spec))
    }
    /// Fills the buffer with interleaved frames.
    ///
    /// # Errors
    /// The same as [`read`](Self::read).
    pub fn read_all<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &mut [T]>,
    ) -> Result<(), PulseError> {
        self.read(pcm).map(|_| ())
    }
    /// Fills the slice with interleaved samples.
    ///
    /// # Errors
    /// The same as [`read`](Self::read).
    pub fn read_all_into<T: PcmSampleType>(&mut self, data: &mut [T]) -> Result<(), PulseError> {
        self.read_into(data).map(|_| ())
    }
    /// Fills the planes with frames. Returns their number.
    ///
    /// # Errors
    /// The same as [`read`](Self::read).
    pub fn read_planar<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &mut [&mut [T]]>,
    ) -> Result<usize, PulseError> {
        self.validate::<T>(pcm.spec)?;
        self.read_planar_pcm(pcm)
    }
    /// Fills the planes with frames.
    ///
    /// # Errors
    /// The same as [`read`](Self::read).
    pub fn read_all_planar<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &mut [&mut [T]]>,
    ) -> Result<(), PulseError> {
        self.read_planar(pcm).map(|_| ())
    }
}

#[rustfmt::skip]
mod impl_traits {
    use super::*;
    use crate::{PcmDrain, PcmSink, PcmSinkPlanar, PcmSource, PcmSourcePlanar, PcmStream};

    impl PcmStream for PulsePcmHandle {
        type Error = PulseError;
        fn pcm_spec(&self) -> Option<PcmSpec> { Some(self.spec) }
        fn pcm_layout(&self) -> Option<PcmLayout> { Some(PcmLayout::Interleaved) }
    }
    impl PcmDrain for PulsePcmHandle {
        fn drain(&mut self) -> Result<(), PulseError> { self.drain() }
    }
    impl<T: PcmSampleType> PcmSink<T> for PulsePcmHandle {
        fn write(&mut self, pcm: PcmBuf<T, &[T]>) -> Result<usize, PulseError> { self.write(pcm) }
        fn write_all(&mut self, pcm: PcmBuf<T, &[T]>) -> Result<(), PulseError> {
            self.write_all(pcm)
        }
    }
    impl<T: PcmSampleType> PcmSource<T> for PulsePcmHandle {
        fn read(&mut self, pcm: PcmBuf<T, &mut [T]>) -> Result<usize, PulseError> { self.read(pcm) }
        fn read_all(&mut self, pcm: PcmBuf<T, &mut [T]>) -> Result<(), PulseError> {
            self.read_all(pcm)
        }
    }
    impl<T: PcmSampleType> PcmSinkPlanar<T> for PulsePcmHandle {
        fn write_planar(&mut self, pcm: PcmBuf<T, &[&[T]]>) -> Result<usize, PulseError> {
            self.write_planar(pcm)
        }
        fn write_all_planar(&mut self, pcm: PcmBuf<T, &[&[T]]>) -> Result<(), PulseError> {
            self.write_all_planar(pcm)
        }
    }
    impl<T: PcmSampleType> PcmSourcePlanar<T> for PulsePcmHandle {
        fn read_planar(&mut self, pcm: PcmBuf<T, &mut [&mut [T]]>) -> Result<usize, PulseError> {
            self.read_planar(pcm)
        }
        fn read_all_planar(&mut self, pcm: PcmBuf<T, &mut [&mut [T]]>) -> Result<(), PulseError> {
            self.read_all_planar(pcm)
        }
    }
}

/* private helpers */

impl PulsePcmHandle {
    /// Validates that a buffer matches the Rust sample type and the stream.
    fn validate<T: PcmSampleType>(&self, buffer: PcmSpec) -> Result<(), PulseError> {
        if buffer.sample != T::SAMPLE {
            return Err(PulseError::SampleMismatch { pcm: buffer.sample, ty: T::SAMPLE });
        }
        if buffer != self.spec {
            return Err(PulseError::SpecMismatch { buffer, stream: self.spec });
        }
        Ok(())
    }
    /// Writes an already validated buffer.
    fn write_pcm<T>(&mut self, pcm: PcmBuf<T, &[T]>) -> Result<usize, PulseError> {
        let frames = pcm.frames().ok_or(PulseError::IncompleteFrames)?;
        // the library rejects empty transfers
        if frames > 0 {
            self.native_write(pcm.data.as_ptr().cast(), core::mem::size_of_val(pcm.data))?;
        }
        Ok(frames)
    }
    /// Writes an already validated planar buffer, interleaving it in chunks.
    fn write_planar_pcm<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &[&[T]]>,
    ) -> Result<usize, PulseError> {
        let frames = pcm.frames().ok_or(PulseError::IncompleteFrames)?;
        let channels = pcm.channel_count();
        let mut samples = [T::SILENCE; PLANAR_SAMPLES];
        let mut done = 0;
        while done < frames {
            let count = (frames - done).min(PLANAR_SAMPLES / channels);
            let chunk = &mut samples[..count * channels];
            for (offset, frame) in chunk.chunks_exact_mut(channels).enumerate() {
                for (sample, plane) in frame.iter_mut().zip(pcm.data) {
                    *sample = plane[done + offset];
                }
            }
            self.write_pcm(PcmBuf::from_interleaved(chunk, pcm.spec))?;
            done += count;
        }
        Ok(frames)
    }
    /// Reads into an already validated buffer.
    fn read_pcm<T>(&mut self, pcm: PcmBuf<T, &mut [T]>) -> Result<usize, PulseError> {
        let frames = pcm.frames().ok_or(PulseError::IncompleteFrames)?;
        if frames > 0 {
            let bytes = core::mem::size_of_val(&*pcm.data);
            self.native_read(pcm.data.as_mut_ptr().cast(), bytes)?;
        }
        Ok(frames)
    }
    /// Reads into an already validated planar buffer, separating it in chunks.
    fn read_planar_pcm<T: PcmSampleType>(
        &mut self,
        mut pcm: PcmBuf<T, &mut [&mut [T]]>,
    ) -> Result<usize, PulseError> {
        let frames = pcm.frames().ok_or(PulseError::IncompleteFrames)?;
        let channels = pcm.channel_count();
        let spec = pcm.spec;
        let mut samples = [T::SILENCE; PLANAR_SAMPLES];
        let mut done = 0;
        while done < frames {
            let count = (frames - done).min(PLANAR_SAMPLES / channels);
            let chunk = &mut samples[..count * channels];
            self.read_pcm(PcmBuf::from_interleaved_mut(chunk, spec))?;
            for (offset, frame) in chunk.chunks_exact(channels).enumerate() {
                for (&sample, plane) in frame.iter().zip(pcm.planes_mut()) {
                    plane[done + offset] = sample;
                }
            }
            done += count;
        }
        Ok(frames)
    }
}

/* native calls */

#[cfg(ffi_pulse··)]
impl PulsePcmHandle {
    pub(super) const fn from_raw(raw: *mut _raw::pa_simple, spec: PcmSpec) -> Self {
        Self { raw, spec }
    }
    /// Turns a status and its error code into a result.
    const fn result(status: i32, code: i32) -> Result<(), PulseError> {
        if status < 0 { Err(PulseError::Code(code)) } else { Ok(()) }
    }
    fn native_write(&mut self, data: *const u8, bytes: usize) -> Result<(), PulseError> {
        let mut code = 0;
        // SAFETY: `data` points to `bytes` readable bytes, borrowed for this call.
        let status = unsafe { _raw::pa_simple_write(self.raw, data.cast(), bytes, &mut code) };
        Self::result(status, code)
    }
    fn native_read(&mut self, data: *mut u8, bytes: usize) -> Result<(), PulseError> {
        let mut code = 0;
        // SAFETY: `data` points to `bytes` writable bytes, exclusively borrowed for this call,
        // and any bit pattern is valid for the sealed sample types.
        let status = unsafe { _raw::pa_simple_read(self.raw, data.cast(), bytes, &mut code) };
        Self::result(status, code)
    }
    fn native_drain(&mut self) -> Result<(), PulseError> {
        let mut code = 0;
        // SAFETY: `raw` is a live connection.
        let status = unsafe { _raw::pa_simple_drain(self.raw, &mut code) };
        Self::result(status, code)
    }
    fn native_flush(&mut self) -> Result<(), PulseError> {
        let mut code = 0;
        // SAFETY: `raw` is a live connection.
        let status = unsafe { _raw::pa_simple_flush(self.raw, &mut code) };
        Self::result(status, code)
    }
    fn native_latency(&mut self) -> Result<u64, PulseError> {
        let mut code = 0;
        // SAFETY: `raw` is a live connection.
        let micros = unsafe { _raw::pa_simple_get_latency(self.raw, &mut code) };
        if micros == u64::MAX { Err(PulseError::Code(code)) } else { Ok(micros) }
    }
}

// Without the native library no handle can be opened.
#[cfg(not(ffi_pulse··))]
impl PulsePcmHandle {
    fn native_write(&mut self, _: *const u8, _: usize) -> Result<(), PulseError> {
        Err(PulseError::Unavailable)
    }
    fn native_read(&mut self, _: *mut u8, _: usize) -> Result<(), PulseError> {
        Err(PulseError::Unavailable)
    }
    fn native_drain(&mut self) -> Result<(), PulseError> {
        Err(PulseError::Unavailable)
    }
    fn native_flush(&mut self) -> Result<(), PulseError> {
        Err(PulseError::Unavailable)
    }
    fn native_latency(&mut self) -> Result<u64, PulseError> {
        Err(PulseError::Unavailable)
    }
}
