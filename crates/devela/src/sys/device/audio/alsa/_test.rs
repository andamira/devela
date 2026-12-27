use super::{_raw, order::AlsaChannelOrder};
use crate::{Alsa, AlsaConfig, AlsaError, AlsaPcmHandle};
use crate::{AudioChannels, AudioStreamDir, PcmSample, PcmSpec};

#[test]
#[cfg(ffi_alsa··)]
fn alsa_null_playback_configure_drain() -> Result<(), AlsaError> {
    playback_configure_drain(Alsa::open_pcm(c"null", AudioStreamDir::Playback)?)
}
#[test]
#[cfg(ffi_alsa··)]
#[ignore = "requires a configured default ALSA playback device"]
fn alsa_default_playback_configure_drain() -> Result<(), AlsaError> {
    playback_configure_drain(Alsa::open_default_playback()?)
}
#[cfg(ffi_alsa··)]
fn playback_configure_drain(mut pcm: AlsaPcmHandle) -> Result<(), AlsaError> {
    let spec =
        pcm.configure_interleaved(PcmSpec::new(PcmSample::I16, AudioChannels::Stereo, 48_000))?;
    assert_eq!(spec.sample, PcmSample::I16);
    assert_eq!(spec.channels, AudioChannels::Stereo);
    assert!(spec.sample_rate > 0);
    pcm.drain()?;
    Ok(())
}
#[test]
#[cfg(ffi_alsa··)]
fn alsa_null_transfers_after_drain_and_discard() -> Result<(), AlsaError> {
    let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Stereo, 48_000);
    let mut out = Alsa::open_pcm(c"null", AudioStreamDir::Playback)?;
    out.configure_interleaved(spec)?;
    out.write_all_from(&[0i16; 64])?;
    out.drain()?;
    out.write_all_from(&[0i16; 64])?;
    out.discard()?;
    out.write_all_from(&[0i16; 64])?;

    let mut input = Alsa::open_pcm(c"null", AudioStreamDir::Capture)?;
    input.configure_interleaved(spec)?;
    input.discard()?;
    input.read_all_into(&mut [0i16; 64])?;
    input.drain()?;
    input.read_all_into(&mut [0i16; 64])
}
#[test]
#[cfg(ffi_alsa··)]
fn alsa_null_latency() -> Result<(), AlsaError> {
    let config = AlsaConfig { latency_ms: Some(50) };
    let mut out = Alsa::open_pcm_with(Some(c"null"), AudioStreamDir::Playback, config)?;
    assert_eq!(out.latency_micros(), Err(AlsaError::Unconfigured));
    out.configure_interleaved(PcmSpec::new(PcmSample::I16, AudioChannels::Stereo, 48_000))?;
    assert_eq!(out.latency_micros()?, 0);
    out.write_all_from(&[0i16; 64])?;
    out.latency_micros()?;
    out.drain()?;
    assert_eq!(out.latency_micros()?, 0);
    Ok(())
}
#[test]
#[cfg(ffi_alsa··)]
fn alsa_list_pcm_devices() -> Result<(), AlsaError> {
    let mut count = 0;
    Alsa::for_each_pcm_device(|dev| {
        assert!(!dev.id.is_empty());
        count += 1;
        Ok(())
    })?;
    assert!(count > 0);
    Ok(())
}

/// Returns the buffer channel indices in the order the device receives them.
fn device_frame<const N: usize>(order: AlsaChannelOrder) -> [i16; N] {
    let buffer: [i16; N] = core::array::from_fn(|i| i as i16);
    let mut device = [0; N];
    order.to_device(&buffer, &mut device, N);
    let mut back = device;
    order.to_buffer(&mut back, N);
    assert_eq!(back, buffer);
    device
}
#[test]
fn alsa_channel_order_conventional() {
    let stereo = AlsaChannelOrder::new(AudioChannels::Stereo, None);
    assert!(stereo.is_identity());
    let quad = AlsaChannelOrder::new(AudioChannels::Surround4_0, None);
    assert!(quad.is_identity());

    // from L C R Ls Rs LFE to FL FR RL RR FC LFE
    let order = AlsaChannelOrder::new(AudioChannels::Surround5_1, None);
    assert_eq!(device_frame::<6>(order), [0, 2, 3, 4, 1, 5]);

    // from L C R Ls Rs Lb Rb LFE to FL FR RL RR FC LFE SL SR
    let order = AlsaChannelOrder::new(AudioChannels::Surround7_1, None);
    assert_eq!(device_frame::<8>(order), [0, 2, 5, 6, 1, 7, 3, 4]);
}
#[test]
fn alsa_channel_order_from_device_map() {
    use _raw::{SND_CHMAP_FC as FC, SND_CHMAP_FL as FL, SND_CHMAP_FR as FR};
    use _raw::{SND_CHMAP_LFE as LFE, SND_CHMAP_SL as SL, SND_CHMAP_SR as SR};

    // a 5.1 device with side speakers
    let map = [FL, FR, FC, LFE, SL, SR];
    let order = AlsaChannelOrder::new(AudioChannels::Surround5_1, Some(&map));
    assert_eq!(device_frame::<6>(order), [0, 2, 1, 5, 3, 4]);

    // a map that doesn't name the positions falls back to the conventional one
    let order = AlsaChannelOrder::new(AudioChannels::Surround5_1, Some(&[0; 6]));
    assert_eq!(order, AlsaChannelOrder::new(AudioChannels::Surround5_1, None));
}
