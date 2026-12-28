use super::{_raw, convert::latency_attr};
use crate::{AudioChannels, ConstInit, PcmBuf, PcmSample, PcmSpec, Pulse, PulseConfig, PulseError};

const SPEC: PcmSpec = PcmSpec::new(PcmSample::I16, AudioChannels::Stereo, 48_000);

#[test]
fn pulse_channel_maps() {
    use AudioChannels as C;
    let map = C::Mono.to_pulse_map();
    assert_eq!((map.channels, map.map[0]), (1, _raw::PA_CHANNEL_POSITION_MONO));
    // FL FC FR RL RR LFE
    let map = C::Surround5_1.to_pulse_map();
    assert_eq!(map.channels, 6);
    assert_eq!(map.map[..6], [1, 3, 2, 5, 6, 7]);
    // FL FC FR SL SR RL RR LFE
    let map = C::Surround7_1.to_pulse_map();
    assert_eq!(map.channels, 8);
    assert_eq!(map.map[..8], [1, 3, 2, 10, 11, 5, 6, 7]);
}
#[test]
fn pulse_latency_attr() {
    assert_eq!(latency_attr(SPEC, 100).tlength, 19_200);
    assert_eq!(latency_attr(SPEC, 100).fragsize, 19_200);
    assert_eq!(latency_attr(SPEC, 0).tlength, 4);
    assert_eq!(latency_attr(SPEC, u32::MAX).tlength, u32::MAX - 1);
}
#[test]
fn pulse_rejects_before_connecting() {
    let spec = PcmSpec { sample_rate: 0, ..SPEC };
    assert_eq!(Pulse::open_default_playback(spec).err(), Some(PulseError::InvalidSpec(spec)));
    let spec = PcmSpec { sample: PcmSample::F64, ..SPEC };
    let error = PulseError::UnsupportedSample(PcmSample::F64);
    assert_eq!(Pulse::open_default_playback(spec).err(), Some(error));
}

#[test]
#[cfg(ffi_pulse··)]
#[ignore = "requires a running PulseAudio server"]
fn pulse_playback_drain() -> Result<(), PulseError> {
    // every layout, since the server has no default map for 7 or 8 channels
    for total in 1..=8 {
        let lfe = matches!(total, 6 | 8);
        let channels = AudioChannels::from_total_lfe(total, lfe).unwrap();
        let mut pcm = Pulse::open_default_playback(PcmSpec { channels, ..SPEC })?;
        pcm.write_all_from(&[0i16; 0])?;
        pcm.write_all_from(&[0i16; 480 * 8][..480 * usize::from(total)])?;
        pcm.drain()?;
    }
    Ok(())
}
#[test]
#[cfg(ffi_pulse··)]
#[ignore = "requires a running PulseAudio server"]
fn pulse_list_pcm_devices() -> Result<(), PulseError> {
    let (mut sinks, mut sources) = (0, 0);
    Pulse::for_each_pcm_device(|dev| {
        assert!(!dev.id.is_empty());
        sinks += usize::from(dev.dir.has_playback());
        sources += usize::from(dev.dir.has_capture());
        Ok(())
    })?;
    assert!(sinks > 0 && sources > 0);

    // an error of the callback stops the listing and is returned
    let mut calls = 0;
    let result = Pulse::for_each_pcm_device(|_| {
        calls += 1;
        Err(PulseError::IncompleteFrames)
    });
    assert_eq!((result, calls), (Err(PulseError::IncompleteFrames), 1));
    Ok(())
}
#[test]
#[cfg(ffi_pulse··)]
#[ignore = "requires a running PulseAudio server"]
fn pulse_capture() -> Result<(), PulseError> {
    let mut pcm = Pulse::open_default_capture(SPEC)?;
    let mut data = [0i16; 960];
    assert_eq!(pcm.read_into(&mut data)?, 480);
    assert_eq!(pcm.read_into(&mut data[..1]), Err(PulseError::IncompleteFrames));
    assert!(pcm.drain().is_err());
    Ok(())
}
#[test]
#[cfg(ffi_pulse··)]
#[ignore = "requires a running PulseAudio server"]
fn pulse_planar() -> Result<(), PulseError> {
    // longer than a chunk
    let (mut left, mut right) = ([0i16; 1_500], [0i16; 1_500]);
    let mut pcm = Pulse::open_default_playback(SPEC)?;
    let planes: &[&[i16]] = &[&left, &right];
    assert_eq!(pcm.write_planar(PcmBuf::from_planar(planes, SPEC))?, 1_500);
    let planes: &[&[i16]] = &[&left];
    let missing = PcmBuf::from_planar(planes, SPEC);
    assert_eq!(pcm.write_planar(missing), Err(PulseError::IncompleteFrames));
    pcm.drain()?;

    let mut pcm = Pulse::open_default_capture(SPEC)?;
    let mut planes: [&mut [i16]; 2] = [&mut left, &mut right];
    assert_eq!(pcm.read_planar(PcmBuf::from_planar_mut(&mut planes[..], SPEC))?, 1_500);
    Ok(())
}
#[test]
#[cfg(feature = "alloc")]
fn pulse_callback_rejects_before_connecting() {
    let error =
        Pulse::open_playback_callback(None, SPEC, Default::default(), |_: &mut [f32]| {}, drop);
    let mismatch = PulseError::SampleMismatch { pcm: PcmSample::I16, ty: PcmSample::F32 };
    assert_eq!(error.err(), Some(mismatch));
}

#[test]
#[cfg(all(ffi_pulse··, feature = "alloc"))]
#[ignore = "requires a running PulseAudio server"]
fn pulse_callback_playback() -> Result<(), PulseError> {
    use crate::{Arc, AtomicOrdering, AtomicUsize, is};

    let asked = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&asked);
    let config = PulseConfig { latency_ms: Some(30), ..PulseConfig::INIT };
    let data = move |samples: &mut [i16]| {
        assert!(samples.len().is_multiple_of(2) && samples.iter().all(|&s| s == 0));
        count.fetch_add(samples.len() / 2, AtomicOrdering::Relaxed);
        samples.fill(1);
    };
    let stream = Pulse::open_playback_callback(None, SPEC, config, data, |e| panic!("{e}"))?;
    // 100 ms of frames, after a start that can take a while
    for _ in 0..500 {
        is! { asked.load(AtomicOrdering::Relaxed) > 4_800, break }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    drop(stream);
    // and none after closing
    let frames = asked.load(AtomicOrdering::Relaxed);
    assert!(frames > 4_800, "{frames}");
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_eq!(asked.load(AtomicOrdering::Relaxed), frames);

    let unknown =
        Pulse::open_playback_callback(Some(c"devela-none"), SPEC, config, |_: &mut [i16]| {}, drop);
    assert!(matches!(unknown.err(), Some(PulseError::Code(_))));
    Ok(())
}
