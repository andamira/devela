//
//! Defines [`PulseWireStream`].
//

use super::{codec::*, places};
use crate::{AudioChannel, AudioChannels, Linux, LinuxFd, PcmSample, PcmSampleType, PcmSpec};
use crate::{PulseConfig, PulseWireError, is, whilst};

/// The volume that leaves the samples as they are.
const NORMAL_VOLUME: u32 = 0x10000;
/// The most channels of a stream of this client.
const CHANNELS: usize = 8;

#[doc = crate::_tags!(audio linux guard)]
/// Owned playback stream, over its own connection to the server.
#[doc = crate::_doc_meta!{
    location("sys/device/audio/pulse", struct PulseWireStream),
}]
/// It is opened by [`PulseWire`][crate::PulseWire], with a fixed spec.
/// The frames are interleaved.
///
/// The server asks for samples as it needs them. [`write_from`](Self::write_from)
/// waits for it, while [`try_write_from`](Self::try_write_from) never waits,
/// so that a program with a single thread can feed it from its own loop.
///
/// Dropping it closes the connection, discarding what is still queued,
/// so call [`drain`](Self::drain) to hear the end.
#[derive(Debug)]
pub struct PulseWireStream {
    socket: LinuxFd,
    spec: PcmSpec,
    /// The channel of the packets with its samples.
    channel: u32,
    /// The bytes that the server has asked for, and haven't been sent.
    requested: usize,
    underflows: u32,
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

    /// Waits until the written frames have been played.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if the connection fails.
    pub fn drain(&mut self) -> Result<(), PulseWireError> {
        let mut packet = self.command(DRAIN_PLAYBACK_STREAM);
        packet.u32(self.channel);
        // Running out of samples is expected now, so it isn't counted.
        let underflows = self.underflows;
        let done = self.call(packet).map(|_| ());
        self.underflows = underflows;
        done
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
        let inbox = Inbox::new();
        let mut stream = Self {
            socket,
            spec,
            channel: CONTROL,
            requested: 0,
            underflows: 0,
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
        let [version, ..] = self.call(packet)?;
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
        let [channel, _sink_input, requested] = self.call(packet)?;
        (self.channel, self.requested) = (channel, requested as usize);
        Ok(())
    }
}

/* the connection */

impl PulseWireStream {
    fn command(&mut self, command: u32) -> Packet {
        self.tag = self.tag.wrapping_add(1);
        Packet::new(command, self.tag)
    }
    /// Sends a command and waits for its reply.
    fn call(&mut self, mut packet: Packet) -> Result<[u32; 3], PulseWireError> {
        let bytes = packet.finish().ok_or(PulseWireError::NameTooLong)?;
        Linux::send_socket_all(self.socket.as_raw(), bytes)?;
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
        let incoming = self.inbox.next(|buf| match Linux::recv_socket(socket, buf, wait)? {
            Some(0) => Err(PulseWireError::Closed),
            received => Ok(received),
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
