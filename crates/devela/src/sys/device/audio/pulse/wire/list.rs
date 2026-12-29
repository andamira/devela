//
//! Device listing for [`PulseWire`].
//!
//! The reply with the devices can be long, so it's read as it arrives.
//

use super::{codec::*, places};
use crate::{AudioDevice, AudioDeviceDir, Duration, Linux, LinuxFd, LinuxInstant, LinuxPollFd};
#[cfg(feature = "alloc")]
use crate::{AudioDeviceCow, Cow, ToString, Vec};
use crate::{PulseWire, PulseWireError, TimeSource, is};

/// The longest identifier of a device. The ones with longer ones are skipped.
const ID: usize = 256;
/// The most that is kept of a description.
const DESC: usize = 256;
/// The values of a device after its description.
const REST: usize = 12;

type DeviceFn<'f> = dyn FnMut(AudioDevice<'_>) -> Result<(), PulseWireError> + 'f;

impl PulseWire {
    /// Returns the sinks and sources of the server as owned device descriptions.
    ///
    /// This is the allocating counterpart to [`for_each_pcm_device`](Self::for_each_pcm_device).
    ///
    /// # Errors
    /// The same as [`for_each_pcm_device`](Self::for_each_pcm_device).
    #[cfg(feature = "alloc")]
    pub fn pcm_devices() -> Result<Vec<AudioDeviceCow<'static>>, PulseWireError> {
        let mut out = Vec::new();
        Self::for_each_pcm_device(|dev| {
            out.push(AudioDeviceCow {
                id: Cow::Owned(dev.id.to_string()),
                name: dev.name.map(|s| Cow::Owned(s.to_string())),
                desc: dev.desc.map(|s| Cow::Owned(s.to_string())),
                dir: dev.dir,
            });
            Ok(())
        })?;
        Ok(out)
    }

    /// Calls `f` for each sink, and then for each source, of the server.
    ///
    /// The `id` of a sink can be passed to [`open_playback_on`](Self::open_playback_on),
    /// and that of a source to [`open_capture_on`](Self::open_capture_on).
    /// The sources include the monitors of the sinks.
    ///
    /// The human-readable description is in `desc`, and `name` is `None`.
    /// Devices whose identifier is not valid UTF-8, or too long, are skipped.
    ///
    /// # Errors
    /// Returns [`PulseWireError`] if there's no server, if the connection fails,
    /// or if the callback returns an error.
    pub fn for_each_pcm_device(
        mut f: impl FnMut(AudioDevice<'_>) -> Result<(), PulseWireError>,
    ) -> Result<(), PulseWireError> {
        let socket = places::find_server(|path| Linux::connect_unix(path).ok())
            .ok_or(PulseWireError::NoServer)?;
        list(socket, &mut f)
    }
}

/// Lists the devices through a socket already connected to the server.
pub(super) fn list(socket: LinuxFd, f: &mut DeviceFn<'_>) -> Result<(), PulseWireError> {
    let mut server = Reader { socket, buf: [0; 512], pos: 0, len: 0, left: 0 };

    let mut packet = Packet::new(AUTH, 1);
    packet.u32(VERSION);
    packet.arbitrary(&places::cookie());
    server.call(packet, 1)?;
    // The high bits of the reply are flags.
    is! { server.u32()? & 0xFFFF < VERSION, return Err(PulseWireError::Protocol) }

    let mut packet = Packet::new(SET_CLIENT_NAME, 2);
    packet.properties(&[(b"application.name", b"devela")]);
    server.call(packet, 2)?;

    let queries = [
        (GET_SINK_INFO_LIST, 3, AudioDeviceDir::Playback),
        (GET_SOURCE_INFO_LIST, 4, AudioDeviceDir::Capture),
    ];
    for (command, tag, dir) in queries {
        server.call(Packet::new(command, tag), tag)?;
        while server.left > 0 {
            server.u32()?; // index
            let (mut id, mut desc) = ([0; ID], [0; DESC]);
            let (id_len, whole) = server.string(&mut id)?;
            let (desc_len, _) = server.string(&mut desc)?;
            for _ in 0..REST {
                server.skip_value()?;
            }
            let id = is! { whole, core::str::from_utf8(&id[..id_len]).ok(), None };
            if let Some(id) = id.filter(|id| !id.is_empty()) {
                // It can have been cut in the middle of a character.
                let desc = match core::str::from_utf8(&desc[..desc_len]) {
                    Ok(desc) => desc,
                    Err(error) => {
                        core::str::from_utf8(&desc[..error.valid_up_to()]).unwrap_or_default()
                    }
                };
                let desc = is! { desc.is_empty(), None, Some(desc) };
                f(AudioDevice { id, name: None, desc, dir })?;
            }
        }
    }
    Ok(())
}

/// Reads the values of the packets of the server, without keeping them whole.
struct Reader {
    socket: LinuxFd,
    buf: [u8; 512],
    /// What has been read of the buffer, and what there is in it.
    pos: usize,
    len: usize,
    /// The bytes of the current packet that haven't been read.
    left: usize,
}
impl Reader {
    /// Sends a command, and goes to the values of its reply.
    fn call(&mut self, mut packet: Packet, tag: u32) -> Result<(), PulseWireError> {
        let bytes = packet.finish().ok_or(PulseWireError::NameTooLong)?;
        Linux::send_socket_all(self.socket.as_raw(), bytes)?;
        loop {
            self.skip(self.left)?;
            let mut header = [0; HEADER];
            self.left = HEADER;
            header.iter_mut().try_for_each(|byte| self.byte().map(|b| *byte = b))?;
            let word = |i: usize| {
                u32::from_be_bytes([header[i], header[i + 1], header[i + 2], header[i + 3]])
            };
            self.left = word(0) as usize;
            is! { word(4) != CONTROL, continue } // samples
            let (command, replied) = (self.u32()?, self.u32()?);
            match command {
                REPLY if replied == tag => return Ok(()),
                ERROR if replied == tag => return Err(PulseWireError::Server(self.u32()?)),
                _ => {}
            }
        }
    }

    /// Returns the next byte of the current packet.
    fn byte(&mut self) -> Result<u8, PulseWireError> {
        is! { self.left == 0, return Err(PulseWireError::Protocol) }
        if self.pos == self.len {
            self.receive()?;
        }
        (self.pos, self.left) = (self.pos + 1, self.left - 1);
        Ok(self.buf[self.pos - 1])
    }
    /// Fills the buffer, without going past the end of the current packet.
    fn receive(&mut self) -> Result<(), PulseWireError> {
        let socket = self.socket.as_raw();
        let most = self.left.min(self.buf.len());
        let mut deadline: Option<u64> = None;
        loop {
            match Linux::recv_socket(socket, &mut self.buf[..most], false)? {
                Some(0) => return Err(PulseWireError::Closed),
                Some(n) => {
                    (self.pos, self.len) = (0, n);
                    return Ok(());
                }
                None => {
                    let now: u64 = LinuxInstant::time_now();
                    let end = *deadline.get_or_insert(now + TIMEOUT);
                    is! { now >= end, return Err(PulseWireError::Timeout) }
                    let mut fds = [LinuxPollFd::new(socket, LinuxPollFd::IN)];
                    Linux::poll_fds(&mut fds, Some(Duration::from_nanos(end - now)))?;
                }
            }
        }
    }
    fn skip(&mut self, len: usize) -> Result<(), PulseWireError> {
        (0..len).try_for_each(|_| self.byte().map(|_| ()))
    }

    /* values */

    /// Reads a number without its tag.
    fn number(&mut self) -> Result<u32, PulseWireError> {
        Ok(u32::from_be_bytes([self.byte()?, self.byte()?, self.byte()?, self.byte()?]))
    }
    fn u32(&mut self) -> Result<u32, PulseWireError> {
        is! { self.byte()? != b'L', return Err(PulseWireError::Protocol) }
        self.number()
    }
    /// Reads a string into `out`, returning its length there, and whether it fitted.
    /// Without a string the length is 0.
    fn string(&mut self, out: &mut [u8]) -> Result<(usize, bool), PulseWireError> {
        match self.byte()? {
            b'N' => Ok((0, true)),
            b't' => {
                let (mut len, mut whole) = (0, true);
                loop {
                    let byte = self.byte()?;
                    is! { byte == 0, return Ok((len, whole)) }
                    match out.get_mut(len) {
                        Some(dest) => (*dest, len) = (byte, len + 1),
                        None => whole = false,
                    }
                }
            }
            _ => Err(PulseWireError::Protocol),
        }
    }
    /// Skips the next value, of any of the types of this version of the protocol.
    fn skip_value(&mut self) -> Result<(), PulseWireError> {
        let tag = self.byte()?;
        self.skip_after(tag)
    }
    fn skip_after(&mut self, tag: u8) -> Result<(), PulseWireError> {
        let len = match tag {
            b'N' | b'1' | b'0' => 0,
            b'B' => 1,
            b'L' => 4,
            b'a' => 6, // sample spec
            b'U' | b'R' | b'r' | b'T' => 8,
            b'x' => self.number()? as usize,
            b'm' => usize::from(self.byte()?),     // channel map
            b'v' => usize::from(self.byte()?) * 4, // volume
            b't' => {
                while self.byte()? != 0 {}
                0
            }
            // a list of properties, that ends where a key would be
            b'P' => loop {
                match self.byte()? {
                    b'N' => break 0,
                    b'P' => return Err(PulseWireError::Protocol),
                    tag => self.skip_after(tag)?,
                }
            },
            _ => return Err(PulseWireError::Protocol),
        };
        self.skip(len)
    }
}
