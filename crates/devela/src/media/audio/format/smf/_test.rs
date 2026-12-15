use super::{file::*, track::*};
use crate::MidiMessage;

#[test]
fn smf_const() {
    const DATA: &[u8] =
        b"MThd\0\0\0\x06\0\0\0\x01\x01\xe0MTrk\0\0\0\x0c\0\x90\x3c\x40\x83\x60\x3c\0\0\xff\x2f\0";
    const FILE: MidiFile<'static> = MidiFile::decode(DATA).unwrap();
    const SECOND: MidiTrackEvent<'static> = {
        let mut track = FILE.tracks().next_track().unwrap();
        let _ = track.next_event();
        match track.next_event() {
            Some(Ok(e)) => e,
            _ => panic!(),
        }
    };
    assert_eq![FILE.division(), MidiDivision::Metrical(480)];
    assert_eq![SECOND.tick, 480];
    assert_eq![
        SECOND.kind,
        MidiTrackKind::Channel(MidiMessage::NoteOn { channel: 0, note: 60, velocity: 0 })
    ];
    for i in 0..DATA.len() {
        assert![MidiFile::decode(&DATA[..i]).is_none()]
    }
}

#[test]
fn smf_tracks() {
    let f=MidiFile::decode(b"MThd\0\0\0\x07\0\x01\0\x02\xe3\x50Xjunk\0\0\0\0MTrk\0\0\0\x0b\0\xff\x51\x03\x07\xa1\x20\0\xff\x2f\0MTrk\0\0\0\x04\0\xff\x2f\0").unwrap();
    assert_eq![f.division(), MidiDivision::Smpte(-29, 80)];
    assert_eq![f.tracks().count(), 2];
    assert_eq![f.tracks().next().unwrap().next().unwrap().unwrap().kind.tempo_us(), Some(500000)];
}

#[test]
fn smf_packets() {
    let mut t = MidiTrack::new(&[0, 0xf0, 1, 0x7d, 0, 0xf7, 2, 1, 0xf7, 0, 0xff, 47, 0]);
    assert_eq![t.next().unwrap().unwrap().kind, MidiTrackKind::SysEx(&[0x7d])];
    assert_eq![t.next().unwrap().unwrap().kind, MidiTrackKind::Escape(&[1, 0xf7])];
    assert_eq![t.next().unwrap().unwrap().kind, MidiTrackKind::Meta(47, &[])];
    assert![t.next().is_none()];
}

#[test]
fn smf_invalid() {
    for bytes in [
        &[][..],
        &[0, 60, 1],
        &[0, 0xff, 47, 0, 0],
        &[0, 0xf0, 2, 1],
        &[128, 128, 128, 128, 0],
        &[0, 0x90, 60, 128],
    ] {
        let mut t = MidiTrack::new(bytes);
        assert_eq![t.next(), Some(Err(0))];
        assert![t.next().is_none()];
    }
    let mut t = MidiTrack::new(&[0, 0xc0, 1, 0, 0xff, 1, 0, 0, 1]);
    assert_eq![t.nth(2), Some(Err(7))];
}

#[test]
fn smf_writer_limits() {
    use super::writer::{MidiFileWriter as W, MidiWriteError as E};
    use MidiTrackKind as K;
    let mut buf = [0; 26];
    assert_eq![W::new(&mut buf[..13], 0, MidiDivision::Metrical(1)).unwrap_err(), E::Capacity];
    assert_eq![W::new(&mut buf, 0, MidiDivision::Metrical(0)).unwrap_err(), E::Header];
    let mut w = W::new(&mut buf, 0, MidiDivision::Metrical(1)).unwrap();
    assert_eq![w.end_track(0), Err(E::Track)];
    w.begin_track().unwrap();
    assert_eq![w.begin_track(), Err(E::Track)];
    assert_eq![w.event(0, K::Channel(MidiMessage::Clock)), Err(E::Event)];
    assert_eq![w.event(0, K::Meta(47, &[0])), Err(E::Event)];
    assert_eq![w.end_track(1 << 28), Err(E::Event)];
    assert_eq![w.end_track(128), Err(E::Capacity)];
    w.end_track(0).unwrap();
    assert_eq![w.begin_track(), Err(E::Track)];
    assert_eq![w.finish().unwrap(), b"MThd\0\0\0\x06\0\0\0\x01\0\x01MTrk\0\0\0\x04\0\xff\x2f\0"];
}

#[test]
fn smf_writer_round_trip() {
    use super::writer::MidiFileWriter;
    use MidiTrackKind as K;
    let mut buf = [0; 512];
    let div = MidiDivision::Smpte(-25, 40);
    let mut w = MidiFileWriter::new(&mut buf, 2, div).unwrap();
    let events = [
        (127, K::Channel(MidiMessage::ProgramChange { channel: 15, program: 7 })),
        (128, K::SysEx(&[0x7d, 0xf7])),
        (16384, K::Escape(&[0xf8])),
        (0x0fff_ffff, K::Meta(1, &[65; 128])),
        (1, K::Meta(47, &[])),
    ];
    for _ in 0..2 {
        w.begin_track().unwrap();
        for (delta, kind) in events {
            w.event(delta, kind).unwrap();
        }
    }
    let file = MidiFile::decode(w.finish().unwrap()).unwrap();
    assert_eq![file.division(), div];
    assert_eq![file.track_count(), 2];
    for mut track in file.tracks() {
        for expected in events {
            let e = track.next().unwrap().unwrap();
            assert_eq![(e.delta, e.kind), expected];
        }
        assert![track.next().is_none()];
    }
}
