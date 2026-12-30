//
//! Defines [`PulseWireCapture`].
//

use super::stream::{CHANNELS, PLANAR_SAMPLES, channel_map, checked_format, target_bytes};
use super::{codec::*, connection::Connection};
use crate::{CStr, LinuxFd, PcmBuf, PcmSampleType, PcmSpec};
use crate::{PulseConfig, PulseWireError, is, whilst};

/// The latency that's asked for when the configuration has none,
/// instead of the two seconds of the server.
const DEFAULT_LATENCY_MS: u32 = 20;
/// The size of the largest frame.
const MAX_FRAME: usize = CHANNELS * 4;

#[doc = crate::_tags!(audio linux guard)]
/// Owned capture stream, over its own connection to the server.
#[doc = crate::_doc_meta!{
    location("sys/device/audio/pulse", struct PulseWireCapture),
    #[cfg(target_pointer_width = "32")]
    test_size_of(PulseWireCapture = 332|2656; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(PulseWireCapture = 352|2816; niche Option),
}]
/// It is opened by [`PulseWire`][crate::PulseWire], with a fixed spec.
/// Its frames travel interleaved, so planar buffers are converted on the way.
///
/// The server sends what it records as it goes. [`read_into`](Self::read_into)
/// waits for it, while [`try_read_into`](Self::try_read_into) never waits,
/// so that a program with a single thread can take it from its own loop.
///
/// What isn't read is kept by the server, and heard late when it is read.
/// After some seconds of it the server drops what's new, without saying so.
/// Call [`discard`](Self::discard) to catch up.
///
/// A call that waits fails with [`PulseWireError::Timeout`]
/// if the server says nothing for 30 seconds.
#[derive(Debug)]
pub struct PulseWireCapture {
    connection: Connection,
    spec: PcmSpec,
    /// The channel of the packets with its samples.
    channel: u32,
    paused: bool,
    /// The start of a frame whose end hasn't been read.
    partial: [u8; MAX_FRAME],
    partial_len: usize,
}

impl PulseWireCapture {
    /// Returns the spec of the stream.
    pub const fn spec(&self) -> PcmSpec {
        self.spec
    }
    /// Returns whether it has been paused with [`set_paused`](Self::set_paused).
    pub const fn is_paused(&self) -> bool {
        self.paused
    }
    /// Pauses or resumes the capture. What was recorded before can still be read.
    /// It doesn't wait for the server to answer.
    ///
    /// While paused a call that waits for more fails with a timeout.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if the connection fails.
    /// If the server rejects the change, a later call returns its error.
    pub fn set_paused(&mut self, paused: bool) -> Result<(), PulseWireError> {
        let mut packet = self.connection.command(CORK_RECORD_STREAM);
        packet.u32(self.channel);
        packet.bool(paused);
        self.connection.request(packet)?;
        self.paused = paused;
        Ok(())
    }

    /// Reads the frames that have arrived, as many as fit, without waiting.
    /// Returns their number, which can be 0.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if the samples don't match the stream,
    /// or if the connection fails.
    pub fn try_read_into<T: PcmSampleType>(
        &mut self,
        data: &mut [T],
    ) -> Result<usize, PulseWireError> {
        self.read_frames(data, false)
    }

    /// Fills the slice with frames, waiting for them to be recorded.
    /// Returns their number.
    ///
    /// # Errors
    /// The same as [`try_read_into`](Self::try_read_into).
    pub fn read_into<T: PcmSampleType>(&mut self, data: &mut [T]) -> Result<usize, PulseWireError> {
        self.read_frames(data, true)
    }

    /// Fills the interleaved buffer, waiting for the frames. Returns their number.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if the buffer doesn't match the stream,
    /// or if the connection fails.
    pub fn read<T: PcmSampleType>(
        &mut self,
        mut pcm: PcmBuf<T, &mut [T]>,
    ) -> Result<usize, PulseWireError> {
        is! { pcm.spec != self.spec, return Err(PulseWireError::SpecMismatch {
        buffer: pcm.spec, stream: self.spec }) }
        self.read_into(pcm.data_mut())
    }
    /// Fills the interleaved buffer.
    ///
    /// # Errors
    /// The same as [`read`](Self::read).
    pub fn read_all<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &mut [T]>,
    ) -> Result<(), PulseWireError> {
        self.read(pcm).map(|_| ())
    }

    /// Fills the planar buffer, waiting for the frames. Returns their number.
    ///
    /// # Errors
    /// The same as [`read`](Self::read).
    pub fn read_planar<T: PcmSampleType>(
        &mut self,
        mut pcm: PcmBuf<T, &mut [&mut [T]]>,
    ) -> Result<usize, PulseWireError> {
        is! { pcm.spec.sample != T::SAMPLE,
        return Err(PulseWireError::SampleMismatch { pcm: pcm.spec.sample, ty: T::SAMPLE }) }
        is! { pcm.spec != self.spec, return Err(PulseWireError::SpecMismatch {
        buffer: pcm.spec, stream: self.spec }) }
        let frames = pcm.frames().ok_or(PulseWireError::IncompleteFrames)?;
        let channels = self.spec.channel_count();
        let mut samples = [T::SILENCE; PLANAR_SAMPLES];
        let mut done = 0;
        while done < frames {
            let count = (frames - done).min(PLANAR_SAMPLES / channels);
            let chunk = &mut samples[..count * channels];
            self.read_into(chunk)?;
            for (offset, frame) in chunk.chunks_exact(channels).enumerate() {
                for (&sample, plane) in frame.iter().zip(pcm.planes_mut()) {
                    plane[done + offset] = sample;
                }
            }
            done += count;
        }
        Ok(frames)
    }
    /// Fills the planar buffer.
    ///
    /// # Errors
    /// The same as [`read`](Self::read).
    pub fn read_all_planar<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &mut [&mut [T]]>,
    ) -> Result<(), PulseWireError> {
        self.read_planar(pcm).map(|_| ())
    }

    /// Discards what has been recorded and not read.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if the connection fails.
    pub fn discard(&mut self) -> Result<(), PulseWireError> {
        let mut packet = self.connection.command(FLUSH_RECORD_STREAM);
        packet.u32(self.channel);
        self.connection.request(packet)?;
        // The samples that come before the reply are discarded too.
        loop {
            match self.process(true)? {
                Some(Incoming::Reply { tag, .. }) if tag == self.connection.tag() => break,
                _ => {}
            }
        }
        self.partial_len = 0;
        Ok(())
    }
}

#[rustfmt::skip]
mod impl_traits {
    use super::*;
    use crate::{PcmLayout, PcmSource, PcmSourcePlanar, PcmStream};

    impl PcmStream for PulseWireCapture {
        type Error = PulseWireError;
        fn pcm_spec(&self) -> Option<PcmSpec> { Some(self.spec) }
        fn pcm_layout(&self) -> Option<PcmLayout> { Some(PcmLayout::Interleaved) }
    }
    impl<T: PcmSampleType> PcmSource<T> for PulseWireCapture {
        fn read(&mut self, pcm: PcmBuf<T, &mut [T]>) -> Result<usize, PulseWireError> {
            self.read(pcm)
        }
        fn read_all(&mut self, pcm: PcmBuf<T, &mut [T]>) -> Result<(), PulseWireError> {
            self.read_all(pcm)
        }
    }
    impl<T: PcmSampleType> PcmSourcePlanar<T> for PulseWireCapture {
        fn read_planar(&mut self, pcm: PcmBuf<T, &mut [&mut [T]]>)
            -> Result<usize, PulseWireError> {
            self.read_planar(pcm)
        }
        fn read_all_planar(&mut self, pcm: PcmBuf<T, &mut [&mut [T]]>)
            -> Result<(), PulseWireError> {
            self.read_all_planar(pcm)
        }
    }
}

/* opening */

impl PulseWireCapture {
    pub(super) fn open(
        source: Option<&CStr>,
        spec: PcmSpec,
        config: PulseConfig,
    ) -> Result<Self, PulseWireError> {
        let format = checked_format(spec)?;
        let socket = Connection::find()?;
        Self::connect(socket, source, spec, format, config)
    }
    /// Creates the stream through a socket already connected to the server.
    pub(super) fn connect(
        socket: LinuxFd,
        source: Option<&CStr>,
        spec: PcmSpec,
        format: u8,
        config: PulseConfig,
    ) -> Result<Self, PulseWireError> {
        let mut stream = Self {
            connection: Connection::open(socket, config.app_name)?,
            spec,
            channel: CONTROL,
            paused: false,
            partial: [0; MAX_FRAME],
            partial_len: 0,
        };
        stream.create(source, format, config)?;
        Ok(stream)
    }
    fn create(
        &mut self,
        source: Option<&CStr>,
        format: u8,
        config: PulseConfig,
    ) -> Result<(), PulseWireError> {
        let spec = self.spec;
        let channels = spec.channel_count();
        let fragment = target_bytes(spec, config.latency_ms.unwrap_or(DEFAULT_LATENCY_MS));
        let mut packet = self.connection.command(CREATE_RECORD_STREAM);
        packet.sample_spec(format, channels as u8, spec.sample_rate);
        packet.channel_map(&channel_map(spec.channels)[..channels]);
        packet.u32(CONTROL); // the source, by index
        packet.string(source.map(CStr::to_bytes)); // and by name, or the default one
        packet.u32(u32::MAX); // maximum length
        packet.bool(false); // corked
        packet.u32(fragment);
        // don't remap nor remix, fix the format, rate or channels, move, or vary the rate
        whilst! { _i in 0..7; { packet.bool(false); }}
        packet.bool(false); // peak detection
        packet.bool(true); // adjust the latency of the source
        packet.properties(&[(b"media.name", config.stream_name.to_bytes())]);
        packet.u32(CONTROL); // not from a single playback stream
        packet.bool(false); // early requests
        let reply = self.connection.call(packet)?;
        self.channel = reply.u32(0).ok_or(PulseWireError::Protocol)?;
        Ok(())
    }
}

/* receiving */

impl PulseWireCapture {
    /// Handles the next packet of the server, if there's one or if asked to wait.
    fn process(&mut self, wait: bool) -> Result<Option<Incoming>, PulseWireError> {
        let incoming = self.connection.next(wait)?;
        match incoming {
            Some(Incoming::Killed { channel }) if channel == self.channel => {
                Err(PulseWireError::Closed)
            }
            _ => Ok(incoming),
        }
    }
    /// Reads whole frames into the samples, all of them if asked to wait.
    fn read_frames<T: PcmSampleType>(
        &mut self,
        data: &mut [T],
        wait: bool,
    ) -> Result<usize, PulseWireError> {
        is! { T::SAMPLE != self.spec.sample,
        return Err(PulseWireError::SampleMismatch { pcm: self.spec.sample, ty: T::SAMPLE }) }
        is! { !data.len().is_multiple_of(self.spec.channel_count()),
        return Err(PulseWireError::IncompleteFrames) }
        is! { data.is_empty(), return Ok(0) }
        // SAFETY: the sample types are plain numbers, without padding,
        // for which any bytes are a value.
        let bytes = unsafe {
            core::slice::from_raw_parts_mut(data.as_mut_ptr().cast::<u8>(), size_of_val(data))
        };
        let frame = self.spec.frame_bytes();
        let mut done = self.partial_len;
        bytes[..done].copy_from_slice(&self.partial[..done]);
        let result = self.receive(bytes, &mut done, wait);
        // Keeping the incomplete frame, also after an error, so none gets split.
        self.partial_len = done % frame;
        self.partial[..self.partial_len].copy_from_slice(&bytes[done - self.partial_len..done]);
        result.map(|()| done / frame)
    }
    /// Fills the bytes from `done`, until the end or until there's nothing left.
    fn receive(
        &mut self,
        out: &mut [u8],
        done: &mut usize,
        wait: bool,
    ) -> Result<(), PulseWireError> {
        while *done < out.len() {
            if self.connection.data_left(self.channel) == 0 {
                is! { self.process(wait)?.is_none(), break }
                continue;
            }
            match self.connection.read_data(&mut out[*done..])? {
                Some(read) => *done += read,
                None if wait => self.connection.wait()?,
                None => break,
            }
        }
        Ok(())
    }
}
