//
//! The connection of a stream with the server.
//

use super::{codec::*, places};
use crate::{CStr, Duration, Linux, LinuxFd, LinuxInstant, LinuxPollFd, TimeSource};
use crate::{PulseWireError, is};

/// A socket connected to the server, and what's needed to talk through it.
#[derive(Debug)]
pub(super) struct Connection {
    socket: LinuxFd,
    /// The tag of the last command.
    tag: u32,
    inbox: Inbox,
}
impl Connection {
    /// Connects to the socket of the server.
    pub(super) fn find() -> Result<LinuxFd, PulseWireError> {
        places::find_server(|path| Linux::connect_unix(path).ok()).ok_or(PulseWireError::NoServer)
    }
    /// Introduces the application to the server, through a connected socket.
    pub(super) fn open(socket: LinuxFd, app_name: &CStr) -> Result<Self, PulseWireError> {
        let mut this = Self { socket, tag: 0, inbox: Inbox::new() };
        let mut packet = this.command(AUTH);
        packet.u32(VERSION);
        packet.arbitrary(&places::cookie());
        let version = this.call(packet)?.u32(0).ok_or(PulseWireError::Protocol)?;
        // The high bits of the reply are flags.
        is! { version & 0xFFFF < VERSION, return Err(PulseWireError::Protocol) }
        let mut packet = this.command(SET_CLIENT_NAME);
        packet.properties(&[(b"application.name", app_name.to_bytes())]);
        this.call(packet)?;
        Ok(this)
    }

    /// Starts a command, with a tag of its own.
    pub(super) fn command(&mut self, command: u32) -> Packet {
        self.tag = self.tag.wrapping_add(1);
        Packet::new(command, self.tag)
    }
    /// Returns the tag of the last command.
    pub(super) const fn tag(&self) -> u32 {
        self.tag
    }
    /// Sends a command, whose reply is ignored unless it's awaited.
    pub(super) fn request(&mut self, mut packet: Packet) -> Result<(), PulseWireError> {
        let bytes = packet.finish().ok_or(PulseWireError::NameTooLong)?;
        self.send(bytes)
    }
    /// Sends a command and waits for its reply, ignoring anything else.
    /// It's only for when there's no stream yet.
    pub(super) fn call(&mut self, packet: Packet) -> Result<Reply, PulseWireError> {
        self.request(packet)?;
        loop {
            match self.next(true)? {
                Some(Incoming::Reply { tag, values }) if tag == self.tag => return Ok(values),
                _ => {}
            }
        }
    }
    /// Sends all the bytes.
    pub(super) fn send(&self, bytes: &[u8]) -> Result<(), PulseWireError> {
        Ok(Linux::send_socket_all(self.socket.as_raw(), bytes)?)
    }

    /// Returns the next packet of the server, if there's one or if asked to wait.
    /// What's left of the samples of the previous one is discarded.
    ///
    /// An error of the server, to any command, is returned as such.
    pub(super) fn next(&mut self, wait: bool) -> Result<Option<Incoming>, PulseWireError> {
        let socket = self.socket.as_raw();
        let mut deadline: Option<u64> = None;
        let incoming = self.inbox.next(|buf| {
            loop {
                match Linux::recv_socket(socket, buf, false)? {
                    Some(0) => return Err(PulseWireError::Closed),
                    None if wait => wait_until(socket, &mut deadline)?,
                    received => return Ok(received),
                }
            }
        })?;
        is! { let Some(Incoming::Error { code, .. }) = incoming,
        return Err(PulseWireError::Server(code)) }
        Ok(incoming)
    }
    /// Returns how many bytes of samples of the last packet haven't been read.
    pub(super) const fn data_left(&self, channel: u32) -> usize {
        self.inbox.data_left(channel)
    }
    /// Reads samples of the last packet, without waiting.
    /// Returns how many bytes, or `None` if they haven't arrived yet.
    pub(super) fn read_data(&mut self, out: &mut [u8]) -> Result<Option<usize>, PulseWireError> {
        let socket = self.socket.as_raw();
        self.inbox.read_data(out, |buf| match Linux::recv_socket(socket, buf, false)? {
            Some(0) => Err(PulseWireError::Closed),
            received => Ok(received),
        })
    }
    /// Waits until there's something to read.
    pub(super) fn wait(&self) -> Result<(), PulseWireError> {
        wait_until(self.socket.as_raw(), &mut None)
    }
}

/// Waits for something to read, until the deadline that's set the first time.
/// It can return early, like after a signal.
fn wait_until(socket: i32, deadline: &mut Option<u64>) -> Result<(), PulseWireError> {
    let now: u64 = LinuxInstant::time_now();
    let end = *deadline.get_or_insert(now + TIMEOUT);
    is! { now >= end, return Err(PulseWireError::Timeout) }
    let mut fds = [LinuxPollFd::new(socket, LinuxPollFd::IN)];
    Linux::poll_fds(&mut fds, Some(Duration::from_nanos(end - now)))?;
    Ok(())
}
