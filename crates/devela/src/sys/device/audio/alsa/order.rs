//
//! Channel order translation between devela buffers and ALSA devices.
//

use super::_raw;
use crate::{AudioChannel, AudioChannels, PcmSampleType, c_uint, is};

const COUNT: usize = AudioChannels::MAX_COUNT;

/// Records which buffer channel each device channel carries.
///
/// Buffers follow [`AudioChannels::channels_expanded`],
/// while ALSA devices have their own order, reported by their channel map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct AlsaChannelOrder {
    /// The buffer channel index, for each device channel index.
    source: [u8; COUNT],
}

impl AlsaChannelOrder {
    /// The device takes the channels in buffer order.
    pub(super) const IDENTITY: Self = Self { source: [0, 1, 2, 3, 4, 5, 6, 7] };

    /// Chooses the order from the device's channel map, or from ALSA's conventional one.
    ///
    /// Keeps the buffer order for mono and stereo, and when neither map has all the channels.
    pub(super) fn new(channels: AudioChannels, device_map: Option<&[c_uint]>) -> Self {
        let wanted = channels.channels_expanded();
        is![wanted.len() <= 2, return Self::IDENTITY];
        device_map
            .and_then(|map| Self::matching(wanted, map))
            .or_else(|| Self::matching(wanted, Self::conventional_map(wanted.len())))
            .unwrap_or(Self::IDENTITY)
    }

    /// Returns the order used by ALSA's `surround40` to `surround71` devices.
    const fn conventional_map(channel_count: usize) -> &'static [c_uint] {
        use _raw::{SND_CHMAP_FC as FC, SND_CHMAP_FL as FL, SND_CHMAP_FR as FR};
        use _raw::{SND_CHMAP_LFE as LFE, SND_CHMAP_RL as RL, SND_CHMAP_RR as RR};
        use _raw::{SND_CHMAP_SL as SL, SND_CHMAP_SR as SR};
        match channel_count {
            4 => &[FL, FR, RL, RR],
            5 => &[FL, FR, RL, RR, FC],
            6 => &[FL, FR, RL, RR, FC, LFE],
            8 => &[FL, FR, RL, RR, FC, LFE, SL, SR],
            _ => &[],
        }
    }

    /// Finds a device channel for every wanted channel.
    fn matching(wanted: &[AudioChannel], map: &[c_uint]) -> Option<Self> {
        is![map.len() != wanted.len(), return None];
        // with back channels present, the surrounds are the side speakers
        let has_back = wanted.contains(&AudioChannel::Lb);
        let mut order = Self::IDENTITY;
        let mut taken = [false; COUNT];
        for (index, &channel) in wanted.iter().enumerate() {
            let device = Self::positions(channel, has_back).iter().find_map(|&position| {
                (0..map.len())
                    .find(|&d| !taken[d] && map[d] & _raw::SND_CHMAP_POSITION_MASK == position)
            })?;
            taken[device] = true;
            order.source[device] = index as u8;
        }
        Some(order)
    }

    /// Returns the ALSA positions that can play a channel, the preferred one first.
    const fn positions(channel: AudioChannel, has_back: bool) -> &'static [c_uint] {
        use _raw::{SND_CHMAP_RL as RL, SND_CHMAP_RR as RR};
        use _raw::{SND_CHMAP_SL as SL, SND_CHMAP_SR as SR};
        match channel {
            AudioChannel::L => &[_raw::SND_CHMAP_FL],
            AudioChannel::R => &[_raw::SND_CHMAP_FR],
            AudioChannel::C => &[_raw::SND_CHMAP_FC],
            AudioChannel::LFE => &[_raw::SND_CHMAP_LFE],
            AudioChannel::Ls if has_back => &[SL, RL],
            AudioChannel::Rs if has_back => &[SR, RR],
            AudioChannel::Ls => &[RL, SL],
            AudioChannel::Rs => &[RR, SR],
            AudioChannel::Lb => &[RL, _raw::SND_CHMAP_RLC],
            AudioChannel::Rb => &[RR, _raw::SND_CHMAP_RRC],
        }
    }

    /// Whether no channel needs to move.
    pub(super) fn is_identity(self) -> bool {
        self == Self::IDENTITY
    }

    /// Returns the buffer channel index carried by the given device channel.
    pub(super) const fn source(self, device_channel: usize) -> usize {
        self.source[device_channel] as usize
    }

    /// Copies interleaved buffer frames into device order.
    pub(super) fn to_device<T: PcmSampleType>(self, from: &[T], to: &mut [T], channels: usize) {
        for (from, to) in from.chunks_exact(channels).zip(to.chunks_exact_mut(channels)) {
            for (device, sample) in to.iter_mut().enumerate() {
                *sample = from[self.source(device)];
            }
        }
    }

    /// Reorders in place the interleaved frames read from the device.
    pub(super) fn to_buffer<T: PcmSampleType>(self, frames: &mut [T], channels: usize) {
        is![self.is_identity(), return];
        for frame in frames.chunks_exact_mut(channels) {
            let mut device_frame = [T::SILENCE; COUNT];
            device_frame[..channels].copy_from_slice(frame);
            for (device, &sample) in device_frame[..channels].iter().enumerate() {
                frame[self.source(device)] = sample;
            }
        }
    }
}
