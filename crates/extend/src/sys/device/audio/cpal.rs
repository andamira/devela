//
//! Callback-driven audio playback.
//

use ::cpal::{
    BufferSize, FromSample, SampleFormat, SizedSample, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use devela::{AudioChannels, IoError, IoResult, PcmBuf, PcmLayout, PcmSample, PcmSpec, PcmStream};

#[doc = crate::_tags!(audio platform)]
/// A selected [CPAL host](https://docs.rs/cpal/0.18/cpal/struct.Host.html).
#[doc = crate::_doc_meta!{
    location("sys/device/audio", struct CpalHost),
    #[cfg(target_pointer_width = "32")]
    test_size_of(CpalHost = 4|32; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(CpalHost = 8|64; niche Option),
}]
/// Enable `cpal_pipewire` and `cpal_pulseaudio` for direct Linux host selection.
/// For older PipeWire installations with pipewire-pulse, enable only `cpal_pulseaudio`.
pub struct CpalHost(::cpal::Host);

impl CpalHost {
    /// Selects CPAL's preferred host for this platform and build.
    pub fn open() -> Self {
        Self(::cpal::default_host())
    }

    /// Lists compiled hosts, including those whose server may be offline.
    pub fn names() -> impl Iterator<Item = &'static str> {
        ::cpal::ALL_HOSTS.iter().map(|id| id.name())
    }

    /// Opens exactly the named host, ignoring ASCII case.
    pub fn named(name: &str) -> IoResult<Self> {
        let id = ::cpal::ALL_HOSTS
            .iter()
            .find(|id| id.name().eq_ignore_ascii_case(name))
            .ok_or_else(|| IoError::other("CPAL host not compiled in"))?;
        ::cpal::host_from_id(*id).map(Self).map_err(IoError::other)
    }

    /// Returns the selected host name.
    pub fn name(&self) -> &'static str {
        self.0.id().name()
    }

    /// Builds a paused stream on the default output device.
    ///
    /// The callback receives zeroed, interleaved mono or stereo f32 frames at the
    /// device rate. Keep samples in -1..=1. Avoid blocking, allocation and I/O in
    /// both callbacks. Block lengths may vary. Start with [`CpalStream::play`].
    ///
    /// The latency is the default of the host, that can be of seconds with PulseAudio.
    /// See [`output_with`][Self::output_with].
    pub fn output<F, E>(&self, render: F, error: E) -> IoResult<CpalStream>
    where
        F: FnMut(PcmBuf<f32, &mut [f32]>) + Send + 'static,
        E: FnMut(IoError) + Send + 'static,
    {
        self.output_with(None, render, error)
    }

    /// Builds a paused stream like [`output`][Self::output], asking for a number of
    /// frames in each period of the device. The fewer they are, the less the latency.
    ///
    /// # Errors
    /// Not every host accepts any number, and some don't accept any.
    pub fn output_with<F, E>(
        &self,
        period: Option<u32>,
        render: F,
        error: E,
    ) -> IoResult<CpalStream>
    where
        F: FnMut(PcmBuf<f32, &mut [f32]>) + Send + 'static,
        E: FnMut(IoError) + Send + 'static,
    {
        let device =
            self.0.default_output_device().ok_or_else(|| IoError::other("no output device"))?;
        let config = device.default_output_config().map_err(IoError::other)?;
        let channels = match config.channels() {
            1 => AudioChannels::Mono,
            2 => AudioChannels::Stereo,
            _ => return Err(IoError::other("expected mono or stereo output")),
        };
        let spec = PcmSpec::new(PcmSample::F32, channels, config.sample_rate());
        let mut stream_config: StreamConfig = config.into();
        stream_config.buffer_size = period.map_or(BufferSize::Default, BufferSize::Fixed);
        macro_rules! build {
            ($t:ty) => {{
                let mut render = render;
                let mut error = error;
                device.build_output_stream(
                    stream_config,
                    move |data: &mut [$t], _| fill(data, spec, &mut render),
                    move |e| error(IoError::other(e)),
                    None,
                )
            }};
        }
        let stream = match config.sample_format() {
            SampleFormat::F32 => build!(f32),
            SampleFormat::I16 => build!(i16),
            SampleFormat::U16 => build!(u16),
            SampleFormat::I32 => build!(i32),
            SampleFormat::F64 => build!(f64),
            _ => return Err(IoError::other("unsupported output sample type")),
        }
        .map_err(IoError::other)?;
        Ok(CpalStream { stream, spec })
    }
}

// Bounded scratch. Both supported channel counts divide 512.
fn fill<T: SizedSample + FromSample<f32>>(
    data: &mut [T],
    spec: PcmSpec,
    render: &mut impl FnMut(PcmBuf<f32, &mut [f32]>),
) {
    let mut scratch = [0.0; 512];
    for block in data.chunks_mut(scratch.len()) {
        let samples = &mut scratch[..block.len()];
        samples.fill(0.0);
        render(PcmBuf::from_interleaved_mut(samples, spec));
        for (dst, src) in block.iter_mut().zip(samples) {
            *dst = T::from_sample(src.clamp(-1.0, 1.0));
        }
    }
}

#[doc = crate::_tags!(audio runtime)]
/// A [CPAL stream](https://docs.rs/cpal/0.18/cpal/struct.Stream.html) owning its callbacks.
#[doc = crate::_doc_meta!{
    location("sys/device/audio", struct CpalStream),
    #[cfg(target_pointer_width = "32")]
    test_size_of(CpalStream = 48|384; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(CpalStream = 88|704; niche Option),
}]
/// Dropping the stream stops playback. The PCM spec describes the callback side.
#[must_use]
pub struct CpalStream {
    stream: ::cpal::Stream,
    spec: PcmSpec,
}
impl CpalStream {
    /// Returns the negotiated callback specification.
    pub const fn spec(&self) -> PcmSpec {
        self.spec
    }
    /// Starts or resumes playback.
    pub fn play(&self) -> IoResult<()> {
        self.stream.play().map_err(IoError::other)
    }
    /// Pauses playback when supported by the host.
    pub fn pause(&self) -> IoResult<()> {
        self.stream.pause().map_err(IoError::other)
    }
}
impl PcmStream for CpalStream {
    type Error = IoError;
    fn pcm_spec(&self) -> Option<PcmSpec> {
        Some(self.spec)
    }
    fn pcm_layout(&self) -> Option<PcmLayout> {
        Some(PcmLayout::Interleaved)
    }
}

#[cfg(test)]
#[test]
fn stereo_blocks_preserve_frames_and_silence() {
    let mut data = [1i16; 514];
    let spec = PcmSpec::new(PcmSample::F32, AudioChannels::Stereo, 48000);
    let mut frames = 0;
    fill(&mut data, spec, &mut |mut buf| {
        frames += buf.frames().unwrap();
        if frames == 256 {
            buf.data_mut().fill(0.5);
        }
    });
    assert_eq!(frames, 257);
    assert_eq!(data[511], 16384);
    assert_eq!(&data[512..], &[0, 0]);
}
