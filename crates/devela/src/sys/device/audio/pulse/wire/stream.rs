//
//! Defines [`PulseWireStream`].
//

use super::{codec::*, places};
use crate::{AudioChannel, AudioChannels, PcmBuf, PcmSample, PcmSampleType, PcmSpec};
use crate::{Duration, Linux, LinuxFd, LinuxInstant, LinuxPollFd, TimeSource};
use crate::{PulseConfig, PulseWireError, is, whilst};

/// The volume that leaves the samples as they are.
const NORMAL_VOLUME: u32 = 0x10000;
/// The loudest volume of the protocol.
const MOST_VOLUME: u32 = u32::MAX / 2;
/// The most channels of a stream of this client.
const CHANNELS: usize = 8;
/// The samples interleaved per transfer of a planar buffer.
const PLANAR_SAMPLES: usize = 1024;
/// How long the server can take to say something that's awaited, in nanoseconds.
///
/// It's more than what the longest buffers take to be played.
const TIMEOUT: u64 = 30_000_000_000;

#[doc = crate::_tags!(audio linux guard)]
/// Owned playback stream, over its own connection to the server.
#[doc = crate::_doc_meta!{
    location("sys/device/audio/pulse", struct PulseWireStream),
}]
/// It is opened by [`PulseWire`][crate::PulseWire], with a fixed spec.
/// Its frames travel interleaved, so planar buffers are converted on the way.
///
/// The server asks for samples as it needs them. [`write_from`](Self::write_from)
/// waits for it, while [`try_write_from`](Self::try_write_from) never waits,
/// so that a program with a single thread can feed it from its own loop.
///
/// A call that waits fails with [`PulseWireError::Timeout`]
/// if the server says nothing for 30 seconds.
///
/// Dropping it closes the connection, discarding what is still queued,
/// so call [`drain`](Self::drain) to hear the end.
#[derive(Debug)]
pub struct PulseWireStream {
    socket: LinuxFd,
    spec: PcmSpec,
    /// The channel of the packets with its samples.
    channel: u32,
    /// Its index among what plays in the sinks, as mixers know it.
    index: u32,
    /// The bytes that the server has asked for, and haven't been sent.
    requested: usize,
    underflows: u32,
    paused: bool,
    /// The tag of the last command.
    tag: u32,
    inbox: Inbox,
}

impl PulseWireStream {
    /// Returns the spec of the stream.
    pub const fn spec(&self) -> PcmSpec {
        self.spec
    }
    /// Returns how many times it has run out of samples.
    pub const fn underflows(&self) -> u32 {
        self.underflows
    }

    /// Returns whether it has been paused with [`set_paused`](Self::set_paused).
    pub const fn is_paused(&self) -> bool {
        self.paused
    }
    /// Pauses or resumes the playback, keeping what is queued.
    /// It doesn't wait for the server to answer.
    ///
    /// While paused the server stops asking for samples once its buffer is full,
    /// so a call that waits to write more than that fails with a timeout.
    ///
    /// # Errors
    /// The same as [`set_latency_ms`](Self::set_latency_ms).
    pub fn set_paused(&mut self, paused: bool) -> Result<(), PulseWireError> {
        let mut packet = self.command(CORK_PLAYBACK_STREAM);
        packet.u32(self.channel);
        packet.bool(paused);
        self.request(packet)?;
        self.paused = paused;
        Ok(())
    }

    /// Sets the volume of the stream, in the percentage that mixers show.
    /// It doesn't wait for the server to answer.
    ///
    /// The samples are left as they are with 100, and the server may remember
    /// the volume for the next streams of the application.
    ///
    /// # Errors
    /// The same as [`set_latency_ms`](Self::set_latency_ms).
    pub fn set_volume_percent(&mut self, percent: u32) -> Result<(), PulseWireError> {
        let volume = u64::from(percent) * u64::from(NORMAL_VOLUME) / 100;
        let mut packet = self.command(SET_SINK_INPUT_VOLUME);
        packet.u32(self.index);
        let volume = volume.min(u64::from(MOST_VOLUME)) as u32;
        packet.volume(self.spec.channel_count() as u8, volume);
        self.request(packet)
    }

    /// Returns how many frames the server is waiting for, without waiting for it.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if the connection fails.
    pub fn writable_frames(&mut self) -> Result<usize, PulseWireError> {
        while self.process(false)?.is_some() {}
        Ok(self.requested / self.spec.frame_bytes())
    }

    /// Writes as many frames as the server is waiting for, without waiting for it.
    /// Returns their number, which can be 0.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if the samples don't match the stream,
    /// or if the connection fails.
    pub fn try_write_from<T: PcmSampleType>(
        &mut self,
        data: &[T],
    ) -> Result<usize, PulseWireError> {
        self.validate(data)?;
        let channels = self.spec.channel_count();
        let frames = self.writable_frames()?.min(data.len() / channels);
        self.send(&data[..frames * channels])?;
        Ok(frames)
    }

    /// Writes all the frames, waiting for the server to ask for them.
    /// Returns their number.
    ///
    /// # Errors
    /// The same as [`try_write_from`](Self::try_write_from).
    pub fn write_from<T: PcmSampleType>(&mut self, data: &[T]) -> Result<usize, PulseWireError> {
        self.validate(data)?;
        let channels = self.spec.channel_count();
        let mut rest = data;
        while !rest.is_empty() {
            let written = self.try_write_from(rest)?;
            rest = &rest[written * channels..];
            is! { written == 0, { self.process(true)?; } }
        }
        Ok(data.len() / channels)
    }

    /// Writes all the interleaved frames of the buffer. Returns their number.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if the buffer doesn't match the stream,
    /// or if the connection fails.
    pub fn write<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &[T]>,
    ) -> Result<usize, PulseWireError> {
        is! { pcm.spec != self.spec, return Err(PulseWireError::SpecMismatch {
        buffer: pcm.spec, stream: self.spec }) }
        self.write_from(pcm.data())
    }

    /// Writes all the planar frames, waiting for the server to ask for them.
    /// Returns their number.
    ///
    /// # Errors
    /// The same as [`write`](Self::write).
    pub fn write_planar<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &[&[T]]>,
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
            for (offset, frame) in chunk.chunks_exact_mut(channels).enumerate() {
                for (sample, plane) in frame.iter_mut().zip(pcm.data) {
                    *sample = plane[done + offset];
                }
            }
            self.write_from(chunk)?;
            done += count;
        }
        Ok(frames)
    }
    /// Writes all the planar frames.
    ///
    /// # Errors
    /// The same as [`write`](Self::write).
    pub fn write_all_planar<T: PcmSampleType>(
        &mut self,
        pcm: PcmBuf<T, &[&[T]]>,
    ) -> Result<(), PulseWireError> {
        self.write_planar(pcm).map(|_| ())
    }

    /// Returns how long it is until a frame written now is heard, in microseconds.
    ///
    /// It's an estimate, of what the server has queued plus the latency of the sink.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if the connection fails.
    pub fn latency_micros(&mut self) -> Result<u64, PulseWireError> {
        let mut packet = self.command(GET_PLAYBACK_LATENCY);
        packet.u32(self.channel);
        packet.timeval(0, 0); // it comes back in the reply, and isn't needed
        let reply = self.call(packet)?;
        // The sink and source times, whether it runs, two clock times and two indices.
        let (Some(sink), Some(written), Some(read)) = (reply.usec(0), reply.i64(37), reply.i64(46))
        else {
            return Err(PulseWireError::Protocol);
        };
        let queued = written.saturating_sub(read).max(0) as u64;
        let frames = queued / self.spec.frame_bytes() as u64;
        Ok(sink + frames * 1_000_000 / u64::from(self.spec.sample_rate))
    }

    /// Changes how much the server keeps, like [`PulseConfig::latency_ms`] when opening.
    ///
    /// More of it takes longer to be heard, and runs out less often.
    ///
    /// It doesn't wait for the server to answer.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if the connection fails.
    /// If the server rejects the change, a later call returns its error.
    pub fn set_latency_ms(&mut self, latency_ms: u32) -> Result<(), PulseWireError> {
        let target = target_bytes(self.spec, latency_ms);
        let mut packet = self.command(SET_PLAYBACK_STREAM_BUFFER_ATTR);
        packet.u32(self.channel);
        packet.u32(u32::MAX); // maximum length
        packet.u32(target);
        packet.u32(u32::MAX); // prebuffering
        packet.u32(u32::MAX); // minimum request
        packet.bool(true); // adjust the latency of the sink
        packet.bool(false); // early requests
        self.request(packet)
    }

    /// Discards the queued frames.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if the connection fails.
    pub fn discard(&mut self) -> Result<(), PulseWireError> {
        let mut packet = self.command(FLUSH_PLAYBACK_STREAM);
        packet.u32(self.channel);
        self.call(packet).map(|_| ())
    }

    /// Waits until the written frames have been played,
    /// resuming the playback if it was paused.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if the connection fails.
    pub fn drain(&mut self) -> Result<(), PulseWireError> {
        is! { self.paused, self.set_paused(false)? }
        let mut packet = self.command(DRAIN_PLAYBACK_STREAM);
        packet.u32(self.channel);
        // Running out of samples is expected now, so it isn't counted.
        let underflows = self.underflows;
        let done = self.call(packet).map(|_| ());
        self.underflows = underflows;
        done
    }
}

#[rustfmt::skip]
mod impl_traits {
    use super::*;
    use crate::{PcmDrain, PcmLayout, PcmSink, PcmSinkPlanar, PcmStream};

    impl PcmStream for PulseWireStream {
        type Error = PulseWireError;
        fn pcm_spec(&self) -> Option<PcmSpec> { Some(self.spec) }
        fn pcm_layout(&self) -> Option<PcmLayout> { Some(PcmLayout::Interleaved) }
    }
    impl PcmDrain for PulseWireStream {
        fn drain(&mut self) -> Result<(), PulseWireError> { self.drain() }
    }
    impl<T: PcmSampleType> PcmSink<T> for PulseWireStream {
        fn write(&mut self, pcm: PcmBuf<T, &[T]>) -> Result<usize, PulseWireError> {
            self.write(pcm)
        }
        fn write_all(&mut self, pcm: PcmBuf<T, &[T]>) -> Result<(), PulseWireError> {
            self.write(pcm).map(|_| ())
        }
    }
    impl<T: PcmSampleType> PcmSinkPlanar<T> for PulseWireStream {
        fn write_planar(&mut self, pcm: PcmBuf<T, &[&[T]]>) -> Result<usize, PulseWireError> {
            self.write_planar(pcm)
        }
        fn write_all_planar(&mut self, pcm: PcmBuf<T, &[&[T]]>) -> Result<(), PulseWireError> {
            self.write_all_planar(pcm)
        }
    }
}

/* opening */

impl PulseWireStream {
    pub(super) fn open(spec: PcmSpec, config: PulseConfig) -> Result<Self, PulseWireError> {
        is! { !spec.is_valid() || spec.channel_count() > CHANNELS,
        return Err(PulseWireError::InvalidSpec(spec)) }
        let Some(format) = sample_format(spec.sample) else {
            return Err(PulseWireError::UnsupportedSample(spec.sample));
        };
        let socket = places::find_server(|path| Linux::connect_unix(path).ok())
            .ok_or(PulseWireError::NoServer)?;
        Self::connect(socket, spec, format, config)
    }
    /// Creates the stream through a socket already connected to the server.
    pub(super) fn connect(
        socket: LinuxFd,
        spec: PcmSpec,
        format: u8,
        config: PulseConfig,
    ) -> Result<Self, PulseWireError> {
        let inbox = Inbox::new();
        let mut stream = Self {
            socket,
            spec,
            channel: CONTROL,
            index: CONTROL,
            requested: 0,
            underflows: 0,
            paused: false,
            tag: 0,
            inbox,
        };
        stream.authenticate()?;
        stream.set_name(config)?;
        stream.create(format, config)?;
        Ok(stream)
    }
    fn authenticate(&mut self) -> Result<(), PulseWireError> {
        let mut packet = self.command(AUTH);
        packet.u32(VERSION);
        packet.arbitrary(&places::cookie());
        let version = self.call(packet)?.u32(0).ok_or(PulseWireError::Protocol)?;
        // The high bits of the reply are flags.
        is! { version & 0xFFFF < VERSION, return Err(PulseWireError::Protocol) }
        Ok(())
    }
    fn set_name(&mut self, config: PulseConfig) -> Result<(), PulseWireError> {
        let mut packet = self.command(SET_CLIENT_NAME);
        packet.properties(&[(b"application.name", config.app_name.to_bytes())]);
        self.call(packet).map(|_| ())
    }
    fn create(&mut self, format: u8, config: PulseConfig) -> Result<(), PulseWireError> {
        let spec = self.spec;
        let channels = spec.channel_count();
        let target = config.latency_ms.map_or(u32::MAX, |ms| target_bytes(spec, ms));
        let mut packet = self.command(CREATE_PLAYBACK_STREAM);
        packet.sample_spec(format, channels as u8, spec.sample_rate);
        packet.channel_map(&channel_map(spec.channels)[..channels]);
        packet.u32(CONTROL); // the sink, by index
        packet.string(None); // and by name: the default one
        packet.u32(u32::MAX); // maximum length
        packet.bool(false); // corked
        packet.u32(target);
        packet.u32(u32::MAX); // prebuffering
        packet.u32(u32::MAX); // minimum request
        packet.u32(0); // synchronization group
        packet.volume(channels as u8, NORMAL_VOLUME);
        // don't remap nor remix, fix the format, rate or channels, move, or vary the rate
        whilst! { _i in 0..7; { packet.bool(false); }}
        packet.bool(false); // muted
        packet.bool(config.latency_ms.is_some()); // adjust the latency of the sink
        packet.properties(&[(b"media.name", config.stream_name.to_bytes())]);
        // Leaving the volume unset, the server uses the one it remembers.
        packet.bool(false); // set the volume above
        packet.bool(false); // early requests
        let reply = self.call(packet)?;
        let (Some(channel), Some(index), Some(requested)) =
            (reply.u32(0), reply.u32(1), reply.u32(2))
        else {
            return Err(PulseWireError::Protocol);
        };
        (self.channel, self.index, self.requested) = (channel, index, requested as usize);
        Ok(())
    }
}

/* the connection */

impl PulseWireStream {
    fn command(&mut self, command: u32) -> Packet {
        self.tag = self.tag.wrapping_add(1);
        Packet::new(command, self.tag)
    }
    /// Sends a command, whose reply is ignored unless it's awaited.
    fn request(&mut self, mut packet: Packet) -> Result<(), PulseWireError> {
        let bytes = packet.finish().ok_or(PulseWireError::NameTooLong)?;
        Linux::send_socket_all(self.socket.as_raw(), bytes)?;
        Ok(())
    }
    /// Sends a command and waits for its reply.
    fn call(&mut self, packet: Packet) -> Result<Reply, PulseWireError> {
        self.request(packet)?;
        loop {
            match self.process(true)? {
                Some(Incoming::Reply { tag, values }) if tag == self.tag => return Ok(values),
                _ => {}
            }
        }
    }
    /// Handles the next command of the server, if there's one or if asked to wait.
    fn process(&mut self, wait: bool) -> Result<Option<Incoming>, PulseWireError> {
        let socket = self.socket.as_raw();
        let mut deadline: Option<u64> = None;
        let incoming = self.inbox.next(|buf| {
            loop {
                match Linux::recv_socket(socket, buf, false)? {
                    Some(0) => return Err(PulseWireError::Closed),
                    None if wait => {
                        let now: u64 = LinuxInstant::time_now();
                        let end = *deadline.get_or_insert(now + TIMEOUT);
                        is! { now >= end, return Err(PulseWireError::Timeout) }
                        // It can return early, like after a signal.
                        let mut fds = [LinuxPollFd::new(socket, LinuxPollFd::IN)];
                        Linux::poll_fds(&mut fds, Some(Duration::from_nanos(end - now)))?;
                    }
                    received => return Ok(received),
                }
            }
        })?;
        match incoming {
            Some(Incoming::Request { channel, bytes }) if channel == self.channel => {
                self.requested = self.requested.saturating_add(bytes as usize);
            }
            Some(Incoming::Underflow { channel }) if channel == self.channel => {
                self.underflows = self.underflows.saturating_add(1);
            }
            Some(Incoming::Killed { channel }) if channel == self.channel => {
                return Err(PulseWireError::Closed);
            }
            Some(Incoming::Error { code, .. }) => return Err(PulseWireError::Server(code)),
            _ => {}
        }
        Ok(incoming)
    }
    fn validate<T: PcmSampleType>(&self, data: &[T]) -> Result<(), PulseWireError> {
        is! { T::SAMPLE != self.spec.sample,
        return Err(PulseWireError::SampleMismatch { pcm: self.spec.sample, ty: T::SAMPLE }) }
        is! { !data.len().is_multiple_of(self.spec.channel_count()),
        return Err(PulseWireError::IncompleteFrames) }
        Ok(())
    }
    /// Sends the samples of whole frames.
    fn send<T: PcmSampleType>(&mut self, data: &[T]) -> Result<(), PulseWireError> {
        is! { data.is_empty(), return Ok(()) }
        // SAFETY: the sample types are plain numbers, without padding.
        let bytes =
            unsafe { core::slice::from_raw_parts(data.as_ptr().cast::<u8>(), size_of_val(data)) };
        // In pieces that the server accepts, each one with whole frames.
        let most = 0x10000 / self.spec.frame_bytes() * self.spec.frame_bytes();
        for piece in bytes.chunks(most) {
            let header = header(piece.len() as u32, self.channel);
            Linux::send_socket_all(self.socket.as_raw(), &header)?;
            Linux::send_socket_all(self.socket.as_raw(), piece)?;
            self.requested = self.requested.saturating_sub(piece.len());
        }
        Ok(())
    }
}

/* values of the protocol */

/// Returns the format of native endianness, if there is one.
pub(super) const fn sample_format(sample: PcmSample) -> Option<u8> {
    let big = cfg!(target_endian = "big");
    Some(match sample {
        PcmSample::U8 => 0,
        PcmSample::I16 => is![big, 4, 3],
        PcmSample::F32 => is![big, 6, 5],
        PcmSample::I32 => is![big, 8, 7],
        // `I24` is packed, and no sample type of Rust has its size.
        PcmSample::I8 | PcmSample::I24 | PcmSample::F64 => return None,
    })
}

/// Returns the positions in the order of the channels of the layout.
pub(super) const fn channel_map(layout: AudioChannels) -> [u8; CHANNELS] {
    let mut map = [0; CHANNELS]; // mono
    if !matches!(layout, AudioChannels::Mono) {
        // With back channels the surround pair is at the sides, otherwise at the rear.
        let sides = matches!(layout, AudioChannels::Surround7_0 | AudioChannels::Surround7_1);
        let channels = layout.channels_expanded();
        whilst! { i in 0..channels.len(); {
            map[i] = match channels[i] {
                AudioChannel::L => 1,
                AudioChannel::R => 2,
                AudioChannel::C => 3,
                AudioChannel::LFE => 7,
                AudioChannel::Ls if sides => 10,
                AudioChannel::Rs if sides => 11,
                AudioChannel::Ls | AudioChannel::Lb => 5,
                AudioChannel::Rs | AudioChannel::Rb => 6,
            };
        }}
    }
    map
}

/// Returns the bytes of the buffer that asks for the given latency.
pub(super) const fn target_bytes(spec: PcmSpec, latency_ms: u32) -> u32 {
    let frames = spec.sample_rate as u64 * latency_ms as u64 / 1000;
    let frame = spec.frame_bytes() as u64;
    let bytes = frames.saturating_mul(frame);
    // at least one frame, and never `u32::MAX`, which means the server default
    is! { bytes < frame, return frame as u32 }
    is! { bytes >= u32::MAX as u64, u32::MAX - 1, bytes as u32 }
}
