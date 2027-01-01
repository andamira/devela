//
//! Borrowed MIDI 1.0 System Exclusive packets.
//

use crate::{is, whilst};

#[doc = crate::_tags!(audio event)]
/// The identifier at the start of a System Exclusive payload.
#[doc = crate::_doc_meta!{
    location("sys/device/midi", enum MidiSysExId),
    test_size_of(MidiSysExId = 3|24; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MidiSysExId {
    /// One-byte manufacturer ID (0x01..=0x7C).
    Manufacturer(u8),
    /// Three-byte manufacturer ID, omitting the leading zero.
    Extended([u8; 2]),
    /// Non-commercial use (0x7D).
    NonCommercial,
    /// Universal non-real-time (0x7E).
    UniversalNonRealTime,
    /// Universal real-time (0x7F).
    UniversalRealTime,
}

#[doc = crate::_tags!(audio event)]
/// A borrowed System Exclusive payload with a validated identifier.
#[doc = crate::_doc_meta!{
    location("sys/device/midi", struct MidiSysExRef),
    #[cfg(target_pointer_width = "32")]
    test_size_of(MidiSysExRef = 8|64; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(MidiSysExRef = 16|128; niche Option),
}]
/// Checks seven-bit data and header structure. Manufacturer assignments,
/// message-specific lengths and checksums remain the caller's responsibility.
/// For interleaved wire input, use [`MidiDecoder::push_stream`][crate::MidiDecoder::push_stream].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MidiSysExRef<'a> {
    payload: &'a [u8],
}

impl<'a> MidiSysExRef<'a> {
    /// Borrows exactly one packet including the F0 and F7 delimiters.
    #[must_use]
    pub const fn decode(packet: &'a [u8]) -> Option<Self> {
        match packet {
            [0xf0, payload @ .., 0xf7] => Self::from_payload(payload),
            _ => None,
        }
    }

    /// Borrows the bytes between delimiters, including the identifier.
    /// Universal messages require a device ID and at least the first sub-ID.
    #[must_use]
    pub const fn from_payload(payload: &'a [u8]) -> Option<Self> {
        match payload {
            [] | [0] | [0, _] | [0x7e..=0x7f] | [0x7e..=0x7f, _] => return None,
            _ => {}
        }
        whilst! { i in 0..payload.len(); {
            is! { payload[i] >= 0x80, return None }
        }}
        Some(Self { payload })
    }

    /// Returns the identifier without looking up a manufacturer name.
    #[must_use]
    pub const fn id(self) -> MidiSysExId {
        use MidiSysExId as Id;
        match self.payload[0] {
            0 => Id::Extended([self.payload[1], self.payload[2]]),
            0x7d => Id::NonCommercial,
            0x7e => Id::UniversalNonRealTime,
            0x7f => Id::UniversalRealTime,
            id => Id::Manufacturer(id),
        }
    }

    /// Returns the full payload, excluding both delimiters.
    #[must_use]
    pub const fn payload(self) -> &'a [u8] {
        self.payload
    }

    /// Returns all bytes after the identifier, including any universal device ID.
    #[must_use]
    pub const fn data(self) -> &'a [u8] {
        let n = if self.payload[0] == 0 { 3 } else { 1 };
        self.payload.split_at(n).1
    }

    /// Returns the universal device ID, first sub-ID and remaining bytes.
    /// A device ID of 0x7F addresses all devices. Further fields depend on the sub-ID.
    #[must_use]
    pub const fn universal(self) -> Option<(u8, u8, &'a [u8])> {
        match self.payload {
            [0x7e..=0x7f, device, sub, rest @ ..] => Some((*device, *sub, rest)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod _test {
    use super::{MidiSysExId as Id, MidiSysExRef as S};

    #[test]
    fn midi_sysex_ids() {
        const PACKET: &[u8] = &[0xf0, 0, 1, 2, 3, 4, 0xf7];
        const VIEW: S<'static> = S::decode(PACKET).unwrap();
        assert_eq![VIEW.id(), Id::Extended([1, 2])];
        assert_eq![VIEW.payload(), &PACKET[1..6]];
        assert![core::ptr::eq(VIEW.data(), &PACKET[4..6])];
        assert_eq![VIEW.universal(), None];
        assert_eq![S::from_payload(&[0x41]).unwrap().id(), Id::Manufacturer(0x41)];
        assert_eq![S::from_payload(&[0x7d]).unwrap().id(), Id::NonCommercial];
    }
    #[test]
    fn midi_sysex_universal() {
        let request = S::decode(&[0xf0, 0x7e, 0x7f, 6, 1, 0xf7]).unwrap();
        assert_eq![request.id(), Id::UniversalNonRealTime];
        assert_eq![request.universal(), Some((127, 6, &[1][..]))];
        let volume = S::from_payload(&[0x7f, 3, 4, 1, 0, 64]).unwrap();
        assert_eq![volume.id(), Id::UniversalRealTime];
        assert_eq![volume.universal(), Some((3, 4, &[1, 0, 64][..]))];
    }
    #[test]
    fn midi_sysex_invalid() {
        for p in [&[][..], &[0], &[0, 1], &[0x7e], &[0x7f, 1], &[1, 0x80], &[0xff]] {
            assert![S::from_payload(p).is_none()];
        }
        for p in [&[0xf0, 0xf7][..], &[0xf0, 1], &[1, 0xf7], &[0xf0, 1, 0xf8, 0xf7]] {
            assert![S::decode(p).is_none()];
        }
    }
}
