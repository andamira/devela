use super::{codec::*, places::unix_server, stream::*};
use crate::{AudioChannels, PcmSample, PcmSpec, PulseWire, PulseWireError};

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
