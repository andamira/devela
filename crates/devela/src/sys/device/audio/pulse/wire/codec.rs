//
//! The packets of the protocol, and their tagged values.
//!
//! Every packet has a descriptor of five big-endian words: the length of its payload,
//! its channel, two for an offset, and flags. The commands use the channel [`CONTROL`],
//! and their payload is a list of values, each one preceded by a tag of one byte.
//! The samples of a stream use its channel, without tags.
//

use crate::{is, whilst};

/// The version that's announced, so that the server only expects the fields of it.
///
/// It's the first one that can open a stream without saying its volume.
pub(super) const VERSION: u32 = 14;
/// The channel of the commands, also meaning "none" in some fields.
pub(super) const CONTROL: u32 = u32::MAX;
/// The size of a descriptor.
pub(super) const HEADER: usize = 20;
/// The size of the cookie that authenticates a client.
pub(super) const COOKIE: usize = 256;

/// How long the server can take to say something that's awaited, in nanoseconds.
///
/// It's more than what the longest buffers take to be played.
pub(super) const TIMEOUT: u64 = 30_000_000_000;

/* commands */

pub(super) const ERROR: u32 = 0;
pub(super) const REPLY: u32 = 2;
pub(super) const CREATE_PLAYBACK_STREAM: u32 = 3;
pub(super) const CREATE_RECORD_STREAM: u32 = 5;
pub(super) const AUTH: u32 = 8;
pub(super) const SET_CLIENT_NAME: u32 = 9;
pub(super) const DRAIN_PLAYBACK_STREAM: u32 = 12;
pub(super) const GET_PLAYBACK_LATENCY: u32 = 14;
pub(super) const GET_SINK_INFO_LIST: u32 = 22;
pub(super) const GET_SOURCE_INFO_LIST: u32 = 24;
pub(super) const SET_SINK_INPUT_VOLUME: u32 = 37;
pub(super) const CORK_PLAYBACK_STREAM: u32 = 41;
pub(super) const FLUSH_PLAYBACK_STREAM: u32 = 42;
pub(super) const SET_PLAYBACK_STREAM_BUFFER_ATTR: u32 = 72;
pub(super) const REQUEST: u32 = 61;
pub(super) const CORK_RECORD_STREAM: u32 = 58;
pub(super) const FLUSH_RECORD_STREAM: u32 = 59;
pub(super) const UNDERFLOW: u32 = 63;
pub(super) const PLAYBACK_STREAM_KILLED: u32 = 64;
pub(super) const RECORD_STREAM_KILLED: u32 = 65;

/// The descriptor of a packet with `len` bytes of payload.
pub(super) const fn header(len: u32, channel: u32) -> [u8; HEADER] {
    let (len, channel) = (len.to_be_bytes(), channel.to_be_bytes());
    let mut header = [0; HEADER];
    whilst! { i in 0..4; { (header[i], header[4 + i]) = (len[i], channel[i]); }}
    header
}

/// A command being written, which is sent with its descriptor.
pub(super) struct Packet {
    buf: [u8; Self::CAPACITY],
    len: usize,
    overflow: bool,
}
impl Packet {
    const CAPACITY: usize = 1024;

    /// Starts a command, with the `tag` that its reply will have.
    pub(super) fn new(command: u32, tag: u32) -> Self {
        let mut packet = Self {
            buf: [0; Self::CAPACITY],
            len: HEADER,
            overflow: false,
        };
        packet.u32(command);
        packet.u32(tag);
        packet
    }
    /// Returns all the bytes to send, or `None` if they didn't fit.
    pub(super) fn finish(&mut self) -> Option<&[u8]> {
        is! { self.overflow, return None }
        let header = header((self.len - HEADER) as u32, CONTROL);
        self.buf[..HEADER].copy_from_slice(&header);
        Some(&self.buf[..self.len])
    }
    fn bytes(&mut self, bytes: &[u8]) {
        match self.buf.get_mut(self.len..self.len + bytes.len()) {
            Some(dest) if !self.overflow => {
                dest.copy_from_slice(bytes);
                self.len += bytes.len();
            }
            _ => self.overflow = true,
        }
    }

    /* values */

    pub(super) fn u32(&mut self, value: u32) {
        self.bytes(b"L");
        self.bytes(&value.to_be_bytes());
    }
    pub(super) fn bool(&mut self, value: bool) {
        self.bytes(is![value, b"1", b"0"]);
    }
    /// A string that can't have a nul byte, or none.
    pub(super) fn string(&mut self, value: Option<&[u8]>) {
        match value {
            Some(value) => {
                self.bytes(b"t");
                self.bytes(value);
                self.bytes(b"\0");
            }
            None => self.bytes(b"N"),
        }
    }
    /// Bytes preceded by their length.
    pub(super) fn arbitrary(&mut self, value: &[u8]) {
        self.bytes(b"x");
        self.bytes(&(value.len() as u32).to_be_bytes());
        self.bytes(value);
    }
    pub(super) fn sample_spec(&mut self, format: u8, channels: u8, rate: u32) {
        self.bytes(&[b'a', format, channels]);
        self.bytes(&rate.to_be_bytes());
    }
    pub(super) fn channel_map(&mut self, positions: &[u8]) {
        self.bytes(&[b'm', positions.len() as u8]);
        self.bytes(positions);
    }
    /// The same volume for every channel.
    pub(super) fn volume(&mut self, channels: u8, volume: u32) {
        self.bytes(&[b'v', channels]);
        whilst! { _i in 0..channels; { self.bytes(&volume.to_be_bytes()); }}
    }
    /// A time of the clock of the client, in seconds and microseconds.
    pub(super) fn timeval(&mut self, secs: u32, micros: u32) {
        self.bytes(b"T");
        self.bytes(&secs.to_be_bytes());
        self.bytes(&micros.to_be_bytes());
    }
    /// A list of properties, whose values are strings.
    pub(super) fn properties(&mut self, list: &[(&[u8], &[u8])]) {
        self.bytes(b"P");
        for &(key, value) in list {
            self.string(Some(key));
            let len = value.len() as u32 + 1;
            self.u32(len);
            self.bytes(b"x");
            self.bytes(&len.to_be_bytes());
            self.bytes(value);
            self.bytes(b"\0");
        }
        self.bytes(b"N");
    }
}

/// The start of the values of a reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Reply([u8; Self::LEN]);
impl Reply {
    /// Enough for the values of the latency of a stream.
    const LEN: usize = 56;

    pub(super) fn new(values: &[u8]) -> Self {
        let mut reply = [0; Self::LEN];
        let len = values.len().min(Self::LEN);
        reply[..len].copy_from_slice(&values[..len]);
        Self(reply)
    }
    /// Returns the number that follows the given tag at the position `at`.
    fn number<const N: usize>(&self, tag: u8, at: usize) -> Option<[u8; N]> {
        is! { *self.0.get(at)? != tag, return None }
        self.0.get(at + 1..at + 1 + N)?.try_into().ok()
    }
    /// Returns the number at the given position among a list of numbers.
    pub(super) fn u32(&self, i: usize) -> Option<u32> {
        self.number(b'L', i * 5).map(u32::from_be_bytes)
    }
    pub(super) fn usec(&self, at: usize) -> Option<u64> {
        self.number(b'U', at).map(u64::from_be_bytes)
    }
    pub(super) fn i64(&self, at: usize) -> Option<i64> {
        self.number(b'r', at).map(i64::from_be_bytes)
    }
}

/// What a client needs from a packet of the server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Incoming {
    /// The reply to the command with this tag.
    Reply { tag: u32, values: Reply },
    /// The command with this tag failed.
    Error { tag: u32, code: u32 },
    /// A stream wants more bytes.
    Request { channel: u32, bytes: u32 },
    /// A stream ran out of samples.
    Underflow { channel: u32 },
    /// Samples of a stream follow, to be read with [`Inbox::read_data`].
    Data,
    /// A stream has been removed by the server.
    Killed { channel: u32 },
    /// Anything else, that can be ignored.
    Other,
}
impl Incoming {
    /// Reads the payload of a command, that can be cut after the values it needs.
    pub(super) fn parse(payload: &[u8]) -> Self {
        // Returns the number at the given position among a list of numbers.
        let number = |i: usize| match payload.get(i * 5..i * 5 + 5) {
            Some(&[b'L', a, b, c, d]) => Some(u32::from_be_bytes([a, b, c, d])),
            _ => None,
        };
        let (Some(command), Some(tag)) = (number(0), number(1)) else {
            return Self::Other;
        };
        let first = number(2);
        match (command, first) {
            (REPLY, _) => Self::Reply {
                tag,
                values: Reply::new(payload.get(10..).unwrap_or_default()),
            },
            (ERROR, Some(code)) => Self::Error { tag, code },
            (REQUEST, Some(channel)) => match number(3) {
                Some(bytes) => Self::Request { channel, bytes },
                None => Self::Other,
            },
            (UNDERFLOW, Some(channel)) => Self::Underflow { channel },
            (PLAYBACK_STREAM_KILLED | RECORD_STREAM_KILLED, Some(channel)) => {
                Self::Killed { channel }
            }
            _ => Self::Other,
        }
    }
}

/// Puts together the packets that arrive in pieces.
///
/// Only the start of the long commands is kept, which has all that's needed.
/// The samples aren't kept here, but read straight to where they're wanted.
#[derive(Debug)]
pub(super) struct Inbox {
    buf: [u8; Self::CAPACITY],
    len: usize,
    /// How much of a long packet is still to be discarded.
    skip: usize,
    /// How many bytes of samples haven't been read, and of which channel.
    data: usize,
    channel: u32,
}
impl Inbox {
    const CAPACITY: usize = 256;

    pub(super) const fn new() -> Self {
        Self {
            buf: [0; Self::CAPACITY],
            len: 0,
            skip: 0,
            data: 0,
            channel: CONTROL,
        }
    }
    /// Returns the next packet, reading with `receive` as much as needed.
    /// The samples of the previous one that haven't been read are discarded.
    ///
    /// `receive` returns how many bytes it has put in the buffer, or `None`
    /// if there aren't any yet, which makes this return `None` too.
    pub(super) fn next<E>(
        &mut self,
        mut receive: impl FnMut(&mut [u8]) -> Result<Option<usize>, E>,
    ) -> Result<Option<Incoming>, E> {
        self.skip += core::mem::take(&mut self.data);
        loop {
            if self.skip > 0 {
                let mut discarded = [0; 128];
                let len = self.skip.min(discarded.len());
                let Some(n) = receive(&mut discarded[..len])? else { return Ok(None) };
                self.skip -= n;
                continue;
            }
            let word = |i: usize| {
                u32::from_be_bytes([self.buf[i], self.buf[i + 1], self.buf[i + 2], self.buf[i + 3]])
            };
            // How long the whole packet is, once its descriptor has arrived.
            let total = is! { self.len < HEADER, HEADER, HEADER.saturating_add(word(0) as usize) };
            let kept = total.min(Self::CAPACITY);
            // Its samples are left unread, and only the descriptor has been.
            if self.len >= HEADER && word(4) != CONTROL {
                (self.data, self.channel, self.len) = (total - HEADER, word(4), 0);
                return Ok(Some(Incoming::Data));
            }
            if self.len >= HEADER && self.len >= kept {
                let command = Incoming::parse(&self.buf[HEADER..kept]);
                (self.skip, self.len) = (total - kept, 0);
                return Ok(Some(command));
            }
            let Some(n) = receive(&mut self.buf[self.len..kept])? else { return Ok(None) };
            self.len += n;
        }
    }
    /// Returns how many bytes of samples of the `channel` can be read.
    pub(super) const fn data_left(&self, channel: u32) -> usize {
        is![self.channel == channel, self.data, 0]
    }
    /// Reads samples of the last packet with `receive`, like [`next`](Self::next).
    pub(super) fn read_data<E>(
        &mut self,
        out: &mut [u8],
        mut receive: impl FnMut(&mut [u8]) -> Result<Option<usize>, E>,
    ) -> Result<Option<usize>, E> {
        let len = out.len().min(self.data);
        is! { len == 0, return Ok(Some(0)) }
        let read = receive(&mut out[..len])?;
        self.data -= read.unwrap_or(0);
        Ok(read)
    }
}
