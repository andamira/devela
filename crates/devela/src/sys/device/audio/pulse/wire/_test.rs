use super::{codec::*, list::list, places::unix_server, stream::*};
use crate::{AudioChannels, AudioDeviceDir, ConstInit, LinuxFd, PcmSample, PcmSpec, PulseConfig};
use crate::{PcmBuf, PulseWire, PulseWireCapture, PulseWireError, PulseWireStream, is};
extern crate std;
use std::io::{Read, Write};
use std::os::{fd::IntoRawFd, unix::net::UnixStream};
use std::{string::String, vec, vec::Vec};

const SPEC: PcmSpec = PcmSpec::new(PcmSample::I16, AudioChannels::Stereo, 48_000);

#[test]
fn pulse_wire_packet() {
    let mut packet = Packet::new(AUTH, 7);
    packet.bool(true);
    packet.string(Some(b"ab"));
    packet.string(None);
    packet.sample_spec(3, 2, 48_000);
    let bytes = packet.finish().unwrap();
    assert_eq!(bytes[..HEADER], header(bytes.len() as u32 - 20, CONTROL));
    assert_eq!(&bytes[HEADER..], b"L\0\0\0\x08L\0\0\0\x071tab\0Na\x03\x02\0\0\xbb\x80");

    let mut packet = Packet::new(SET_CLIENT_NAME, 1);
    packet.properties(&[(b"k", b"v")]);
    assert_eq!(&packet.finish().unwrap()[HEADER + 10..], b"Ptk\0L\0\0\0\x02x\0\0\0\x02v\0N");

    let mut packet = Packet::new(AUTH, 0);
    packet.arbitrary(&[0; 2000]);
    assert!(packet.finish().is_none());
}

#[test]
fn pulse_wire_inbox() {
    let mut data = [0; 1000];
    let mut len = 0;
    let mut push = |bytes: &[u8]| {
        data[len..len + bytes.len()].copy_from_slice(bytes);
        len += bytes.len();
    };
    let mut request = Packet::new(REQUEST, CONTROL);
    request.u32(2);
    request.u32(960);
    push(request.finish().unwrap());
    // a long reply, of which only the start is needed
    let mut reply = Packet::new(REPLY, 3);
    reply.u32(5);
    reply.u32(6);
    reply.arbitrary(&[1; 500]);
    push(reply.finish().unwrap());
    let mut underflow = Packet::new(UNDERFLOW, CONTROL);
    underflow.u32(2);
    push(underflow.finish().unwrap());

    // arriving in small pieces, with pauses between them
    let (mut inbox, mut read, mut ready) = (Inbox::new(), 0, false);
    let mut next = || {
        inbox
            .next(|buf| {
                ready = !ready;
                if !ready || read == len {
                    return Ok::<_, ()>(None);
                }
                let n = buf.len().min(7).min(len - read);
                buf[..n].copy_from_slice(&data[read..read + n]);
                read += n;
                Ok(Some(n))
            })
            .unwrap()
    };
    let mut got = [Incoming::Other; 3];
    let mut count = 0;
    for _ in 0..1000 {
        if let Some(incoming) = next() {
            got[count] = incoming;
            count += 1;
        }
    }
    assert_eq!(count, 3);
    assert_eq!(got[0], Incoming::Request { channel: 2, bytes: 960 });
    let Incoming::Reply { tag: 3, values } = got[1] else { panic!("{:?}", got[1]) };
    assert_eq!((values.u32(0), values.u32(1), values.u32(2)), (Some(5), Some(6), None));
    assert_eq!(got[2], Incoming::Underflow { channel: 2 });
}

#[test]
fn pulse_wire_latency_reply() {
    let mut values = [0; 55];
    let mut put = |at: usize, tag: u8, number: u64| {
        values[at] = tag;
        values[at + 1..at + 9].copy_from_slice(&number.to_be_bytes());
    };
    put(0, b'U', 7);
    put(37, b'r', 100);
    put(46, b'r', 40);
    let reply = Reply::new(&values);
    assert_eq!((reply.usec(0), reply.i64(37), reply.i64(46)), (Some(7), Some(100), Some(40)));
    assert_eq!((reply.u32(0), reply.i64(0), reply.usec(50)), (None, None, None));
}

#[test]
fn pulse_wire_values() {
    assert_eq!(channel_map(AudioChannels::Mono)[0], 0);
    // FL FC FR RL RR LFE
    assert_eq!(channel_map(AudioChannels::Surround5_1)[..6], [1, 3, 2, 5, 6, 7]);
    // FL FC FR SL SR RL RR LFE
    assert_eq!(channel_map(AudioChannels::Surround7_1), [1, 3, 2, 10, 11, 5, 6, 7]);
    assert_eq!(target_bytes(SPEC, 100), 19_200);
    assert_eq!(target_bytes(SPEC, 0), 4);
    assert_eq!(target_bytes(SPEC, u32::MAX), u32::MAX - 1);
    assert_eq!(sample_format(PcmSample::I24), None);
}

#[test]
fn pulse_wire_server_addresses() {
    assert_eq!(unix_server(b"unix:/a/native"), Some(&b"/a/native"[..]));
    assert_eq!(unix_server(b"/a/native"), Some(&b"/a/native"[..]));
    assert_eq!(unix_server(b"{id}unix:/a tcp:b"), Some(&b"/a"[..]));
    assert_eq!(unix_server(b"tcp:host:4713 unix:/c"), Some(&b"/c"[..]));
    assert_eq!(unix_server(b"tcp:host"), None);
    assert_eq!(unix_server(b"{broken"), None);
}

#[test]
fn pulse_wire_rejects_before_connecting() {
    let spec = PcmSpec { sample_rate: 0, ..SPEC };
    let error = PulseWire::open_default_playback(spec).err();
    assert_eq!(error, Some(PulseWireError::InvalidSpec(spec)));
    let spec = PcmSpec { sample: PcmSample::F64, ..SPEC };
    let error = PulseWire::open_default_playback(spec).err();
    assert_eq!(error, Some(PulseWireError::UnsupportedSample(PcmSample::F64)));
}

/* the stream, with the other end of a socket pair as the server */

/// The channel that the fake server gives to the stream.
const CHANNEL: u32 = 7;

/// The server side of a connection. What it says is sent before it's read by the client.
struct Server(UnixStream);
impl Server {
    fn pair() -> (Self, LinuxFd) {
        let (server, client) = UnixStream::pair().unwrap();
        // SAFETY: a descriptor that nothing else owns.
        (Self(server), unsafe { LinuxFd::from_raw(client.into_raw_fd()) })
    }
    fn say(&mut self, command: u32, tag: u32, values: &[u32]) {
        let mut packet = Packet::new(command, tag);
        values.iter().for_each(|&value| packet.u32(value));
        self.0.write_all(packet.finish().unwrap()).unwrap();
    }
    /// Returns the channel and the payload of each packet that the client has sent.
    fn heard(&mut self) -> Vec<(u32, Vec<u8>)> {
        let mut bytes = Vec::new();
        self.0.set_nonblocking(true).unwrap();
        // it stops with an error when there isn't more for now
        let _ = self.0.read_to_end(&mut bytes);
        let mut packets = Vec::new();
        let mut rest = &bytes[..];
        while !rest.is_empty() {
            let word = |i: usize| u32::from_be_bytes(rest[i * 4..i * 4 + 4].try_into().unwrap());
            let end = HEADER + word(0) as usize;
            packets.push((word(1), rest[HEADER..end].to_vec()));
            rest = &rest[end..];
        }
        packets
    }
}

/// Returns the command and the tag of a payload.
fn command(payload: &[u8]) -> (u32, u32) {
    let word = |i: usize| u32::from_be_bytes(payload[i..i + 4].try_into().unwrap());
    (word(1), word(6))
}

/// Opens a stream that has been asked for 100 frames, forgetting what was said to do it.
fn opened() -> (Server, PulseWireStream) {
    let (mut server, socket) = Server::pair();
    server.say(REPLY, 1, &[35]);
    server.say(REPLY, 2, &[0]);
    server.say(REPLY, 3, &[CHANNEL, 9, 400]);
    let format = sample_format(SPEC.sample).unwrap();
    let stream = PulseWireStream::connect(socket, None, SPEC, format, PulseConfig::INIT).unwrap();
    let commands: Vec<_> = server.heard().iter().map(|(_, payload)| command(payload)).collect();
    assert_eq!(commands, [(AUTH, 1), (SET_CLIENT_NAME, 2), (CREATE_PLAYBACK_STREAM, 3)]);
    (server, stream)
}

#[test]
fn pulse_wire_stream_leaves_the_volume() {
    let (mut server, socket) = Server::pair();
    server.say(REPLY, 1, &[35]);
    server.say(REPLY, 2, &[0]);
    server.say(REPLY, 3, &[CHANNEL, 9, 400]);
    let format = sample_format(SPEC.sample).unwrap();
    let _stream = PulseWireStream::connect(socket, None, SPEC, format, PulseConfig::INIT).unwrap();
    // it ends without setting it, nor asking for early requests
    assert!(server.heard()[2].1.ends_with(b"00"));
}

#[test]
fn pulse_wire_stream_opening_fails() {
    let format = sample_format(SPEC.sample).unwrap();
    let open = |answer: &dyn Fn(&mut Server)| {
        let (mut server, socket) = Server::pair();
        answer(&mut server);
        PulseWireStream::connect(socket, None, SPEC, format, PulseConfig::INIT).map(|_| ())
    };
    // too old, with the flags of its high bits
    assert_eq!(open(&|s| s.say(REPLY, 1, &[0x8000_000c])), Err(PulseWireError::Protocol));
    assert_eq!(open(&|s| s.say(ERROR, 1, &[1])), Err(PulseWireError::Server(1)));
    // a reply without what's needed
    let short = |s: &mut Server| (1..=3).for_each(|tag| s.say(REPLY, tag, &[35]));
    assert_eq!(open(&short), Err(PulseWireError::Protocol));
}

#[test]
fn pulse_wire_stream_requests() {
    let (mut server, mut stream) = opened();
    assert_eq!(stream.writable_frames(), Ok(100));
    server.say(REQUEST, u32::MAX, &[CHANNEL, 80]);
    server.say(REQUEST, u32::MAX, &[CHANNEL + 1, 4000]); // of another stream
    server.say(UNDERFLOW, u32::MAX, &[CHANNEL, 0]);
    assert_eq!((stream.writable_frames(), stream.underflows()), (Ok(120), 1));

    // only what it has asked for is sent, in whole frames, without tags
    assert_eq!(stream.try_write_from(&[1i16; 250]), Ok(120));
    assert_eq!(stream.try_write_from(&[1i16; 250]), Ok(0));
    let heard = server.heard();
    assert_eq!(heard.len(), 1);
    assert_eq!(heard[0], (CHANNEL, 1i16.to_ne_bytes().repeat(240)));
}

#[test]
fn pulse_wire_stream_latency_change() {
    let (mut server, mut stream) = opened();
    // it returns without an answer
    assert_eq!(stream.set_latency_ms(60), Ok(()));
    assert_eq!(command(&server.heard()[0].1), (SET_PLAYBACK_STREAM_BUFFER_ATTR, 4));
    // which is skipped when it arrives, also while waiting for another one
    server.say(REPLY, 4, &[0, 0, 0, 0]);
    server.say(REPLY, 5, &[]);
    assert_eq!(stream.discard(), Ok(()));
    // and a rejection is told later
    assert_eq!(stream.set_latency_ms(90), Ok(()));
    server.say(ERROR, 6, &[3]);
    assert_eq!(stream.writable_frames(), Err(PulseWireError::Server(3)));
}

#[test]
fn pulse_wire_stream_planar() {
    let (mut server, mut stream) = opened();
    server.say(REQUEST, u32::MAX, &[CHANNEL, 4000]);
    // more than what is interleaved at once
    let (left, right) = ([1i16; 600], [2i16; 600]);
    let planes: [&[i16]; 2] = [&left, &right];
    assert_eq!(stream.write_planar(PcmBuf::new(&planes[..], SPEC)), Ok(600));
    let sent: Vec<u8> = server.heard().into_iter().flat_map(|(_, payload)| payload).collect();
    let frame = [1i16.to_ne_bytes(), 2i16.to_ne_bytes()].concat();
    assert_eq!(sent, frame.repeat(600));

    // planes of different lengths don't make frames
    let uneven: [&[i16]; 2] = [&left, &right[1..]];
    assert_eq!(
        stream.write_planar(PcmBuf::new(&uneven[..], SPEC)),
        Err(PulseWireError::IncompleteFrames)
    );
}

#[test]
fn pulse_wire_stream_pause() {
    let (mut server, mut stream) = opened();
    let corks = |server: &mut Server| {
        // the last byte of each command tells whether to pause
        let heard = server.heard().into_iter();
        heard
            .map(|(_, payload)| (command(&payload).0, *payload.last().unwrap()))
            .collect::<Vec<_>>()
    };
    assert_eq!((stream.set_paused(true), stream.is_paused()), (Ok(()), true));
    assert_eq!(corks(&mut server), [(CORK_PLAYBACK_STREAM, b'1')]);
    // draining resumes it, or it would never end
    server.say(REPLY, 6, &[]);
    assert_eq!((stream.drain(), stream.is_paused()), (Ok(()), false));
    let heard = corks(&mut server);
    assert_eq!(heard[0], (CORK_PLAYBACK_STREAM, b'0'));
    assert_eq!(heard[1].0, DRAIN_PLAYBACK_STREAM);
}

#[test]
fn pulse_wire_stream_volume() {
    let (mut server, mut stream) = opened();
    assert_eq!(stream.set_volume_percent(50), Ok(()));
    assert_eq!(stream.set_volume_percent(u32::MAX), Ok(()));
    let heard = server.heard();
    assert_eq!(command(&heard[0].1), (SET_SINK_INPUT_VOLUME, 4));
    // the index of the stream, and then the same volume for both channels
    assert_eq!(&heard[0].1[10..], b"L\0\0\0\x09v\x02\0\0\x80\0\0\0\x80\0");
    assert!(heard[1].1.ends_with(&[0x7f, 0xff, 0xff, 0xff]));
}

#[test]
fn pulse_wire_stream_drain() {
    let (mut server, mut stream) = opened();
    // running out of samples is expected then
    server.say(UNDERFLOW, u32::MAX, &[CHANNEL, 0]);
    server.say(REPLY, 4, &[]);
    assert_eq!((stream.drain(), stream.underflows()), (Ok(()), 0));
    assert_eq!(command(&server.heard()[0].1), (DRAIN_PLAYBACK_STREAM, 4));
}

#[test]
fn pulse_wire_stream_ends() {
    let (mut server, mut stream) = opened();
    server.say(PLAYBACK_STREAM_KILLED, u32::MAX, &[CHANNEL]);
    assert_eq!(stream.writable_frames(), Err(PulseWireError::Closed));

    let (mut server, mut stream) = opened();
    server.say(ERROR, u32::MAX, &[5]);
    assert_eq!(stream.writable_frames(), Err(PulseWireError::Server(5)));

    let (server, mut stream) = opened();
    drop(server);
    assert_eq!(stream.writable_frames(), Err(PulseWireError::Closed));
    // and writing to it doesn't raise a signal
    let (server, mut stream) = opened();
    drop(server);
    is! { stream.discard().is_ok(), panic!("sent to a closed connection") }
}

#[test]
fn pulse_wire_device_list() {
    /// The values of a device, as a server of the version 14 gives them.
    fn device(packet: &mut Packet, name: &[u8], desc: &[u8], property: &[u8]) {
        packet.u32(0);
        packet.string(Some(name));
        packet.string(Some(desc));
        packet.sample_spec(3, 2, 48_000);
        packet.channel_map(&[1, 2]);
        packet.u32(0); // module
        packet.volume(2, 0x10000);
        packet.bool(false); // muted
        packet.u32(1); // the monitor, by index
        packet.string(None); // and by name
        packet.timeval(0, 0); // as long as a latency
        packet.string(Some(b"driver"));
        packet.u32(0); // flags
        packet.properties(&[(b"key", property)]);
        packet.timeval(0, 0);
    }
    let (mut server, socket) = Server::pair();
    server.say(REPLY, 1, &[35]);
    server.say(REPLY, 2, &[0]);
    // something else in between, that's skipped
    server.say(UNDERFLOW, u32::MAX, &[0; 40]);
    let mut sinks = Packet::new(REPLY, 3);
    device(&mut sinks, b"first", b"The first", &[7; 600]); // longer than the buffer
    device(&mut sinks, b"", b"without name", b"");
    server.0.write_all(sinks.finish().unwrap()).unwrap();
    let mut sources = Packet::new(REPLY, 4);
    device(&mut sources, b"first.monitor", b"", b"");
    server.0.write_all(sources.finish().unwrap()).unwrap();

    let mut found = Vec::new();
    list(socket, &mut |dev| {
        found.push((String::from(dev.id), dev.desc.map(String::from), dev.dir));
        Ok(())
    })
    .unwrap();
    assert_eq!(
        found,
        [
            ("first".into(), Some("The first".into()), AudioDeviceDir::Playback),
            ("first.monitor".into(), None, AudioDeviceDir::Capture),
        ]
    );
}

#[test]
fn pulse_wire_device_list_cut_short() {
    let (mut server, socket) = Server::pair();
    server.say(REPLY, 1, &[35]);
    server.say(REPLY, 2, &[0]);
    server.say(REPLY, 3, &[0]); // only an index
    assert_eq!(list(socket, &mut |_| Ok(())), Err(PulseWireError::Protocol));
}

/// Says the samples of a stream, as a packet of its channel.
fn samples(server: &mut Server, channel: u32, samples: &[i16]) {
    let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_ne_bytes()).collect();
    server.0.write_all(&header(bytes.len() as u32, channel)).unwrap();
    server.0.write_all(&bytes).unwrap();
}

/// Opens a capture stream, forgetting what was said to do it.
fn capturing() -> (Server, PulseWireCapture) {
    let (mut server, socket) = Server::pair();
    server.say(REPLY, 1, &[35]);
    server.say(REPLY, 2, &[0]);
    server.say(REPLY, 3, &[CHANNEL, 9, 4096, 3840]);
    let format = sample_format(SPEC.sample).unwrap();
    let config = PulseConfig::INIT;
    let stream = PulseWireCapture::connect(socket, None, SPEC, format, config).unwrap();
    let said = server.heard();
    let commands: Vec<_> = said.iter().map(|(_, payload)| command(payload)).collect();
    assert_eq!(commands, [(AUTH, 1), (SET_CLIENT_NAME, 2), (CREATE_RECORD_STREAM, 3)]);
    // 20 ms of latency, and no single playback stream nor early requests
    assert!(said[2].1.windows(5).any(|w| w == [b'L', 0, 0, 0x0f, 0]));
    assert!(said[2].1.ends_with(b"L\xff\xff\xff\xff0"));
    (server, stream)
}

#[test]
fn pulse_wire_capture_reads() {
    let (mut server, mut stream) = capturing();
    let mut data = [0i16; 8];
    assert_eq!(stream.try_read_into(&mut data), Ok(0));
    // only what has arrived, in whole frames
    samples(&mut server, CHANNEL, &[1, 2, 3]);
    assert_eq!(stream.try_read_into(&mut data), Ok(1));
    assert_eq!(data[..2], [1, 2]);
    // the rest of the frame, between other packets, and more than what fits
    server.say(REQUEST, u32::MAX, &[CHANNEL, 80]);
    samples(&mut server, CHANNEL + 1, &[9, 9]); // of another stream
    samples(&mut server, CHANNEL, &[4, 5, 6]);
    samples(&mut server, CHANNEL, &[7, 8, 9, 10]);
    assert_eq!(stream.read_into(&mut data[..4]), Ok(2));
    assert_eq!(data[..4], [3, 4, 5, 6]);
    assert_eq!(stream.try_read_into(&mut data), Ok(2));
    assert_eq!(data[..4], [7, 8, 9, 10]);
}

#[test]
fn pulse_wire_capture_samples_in_pieces() {
    let (mut server, mut stream) = capturing();
    let mut data = [0i16; 4];
    server.0.write_all(&header(8, CHANNEL)).unwrap();
    server.0.write_all(&[1]).unwrap(); // half a sample
    assert_eq!(stream.try_read_into(&mut data), Ok(0));
    server.0.write_all(&[1; 7]).unwrap();
    assert_eq!(stream.try_read_into(&mut data), Ok(2));
    assert_eq!(data, [0x0101; 4]);
}

#[test]
fn pulse_wire_capture_planar() {
    let (mut server, mut stream) = capturing();
    samples(&mut server, CHANNEL, &[1, -1, 2, -2]);
    let (mut left, mut right) = ([0i16; 2], [0i16; 2]);
    let mut planes = [&mut left[..], &mut right[..]];
    let pcm = PcmBuf::from_planar_mut(&mut planes, SPEC);
    assert_eq!(stream.read_planar(pcm), Ok(2));
    assert_eq!((left, right), ([1, 2], [-1, -2]));
}

#[test]
fn pulse_wire_capture_control() {
    let (mut server, mut stream) = capturing();
    stream.set_paused(true).unwrap();
    assert!(stream.is_paused());
    assert_eq!(command(&server.heard()[0].1).0, CORK_RECORD_STREAM);
    // discarding drops an incomplete frame, and what comes before the reply
    let mut data = [0i16; 4];
    samples(&mut server, CHANNEL, &[1]);
    assert_eq!(stream.try_read_into(&mut data), Ok(0));
    samples(&mut server, CHANNEL, &[2, 3, 4]);
    server.say(REPLY, 5, &[]);
    stream.discard().unwrap();
    assert_eq!(command(&server.heard()[0].1).0, FLUSH_RECORD_STREAM);
    samples(&mut server, CHANNEL, &[5, 6]);
    assert_eq!(stream.try_read_into(&mut data), Ok(1));
    assert_eq!(data[..2], [5, 6]);
    server.say(RECORD_STREAM_KILLED, u32::MAX, &[CHANNEL]);
    assert_eq!(stream.try_read_into(&mut data), Err(PulseWireError::Closed));
}
