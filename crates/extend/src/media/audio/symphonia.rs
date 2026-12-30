//
//! Streaming audio file decoding.
//

use ::symphonia::core::{
    codecs::{audio::AudioDecoder, registry::CodecRegistry},
    formats::{FormatReader, TrackType, probe::Hint},
    io::MediaSourceStream,
};
use devela::{AudioChannels, PcmBuf, PcmLayout, PcmSample, PcmSource, PcmSpec, PcmStream};
use devela::{File, IoError, IoErrorKind, IoResult, Path};

#[doc = crate::_tags!(audio codec)]
/// An interleaved f32 source for the default audio track of a file.
#[doc = crate::_doc_meta!{
    location("media/audio", struct PcmSymphonia),
    #[cfg(target_pointer_width = "32")]
    test_size_of(PcmSymphonia = 44|352; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(PcmSymphonia = 80|640; niche Option),
}]
/// Enable one or more of `symphonia_mp3`, `symphonia_flac`, `symphonia_ogg`
/// (Vorbis), `symphonia_m4a` (AAC or ALAC) and `symphonia_opus` (Ogg Opus).
///
/// [Symphonia](https://docs.rs/symphonia/0.6/symphonia/) handles probing and decoding.
/// Reads may block and allocate. Keep them outside the audio output callback.
pub struct PcmSymphonia {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track: u32,
    spec: PcmSpec,
    samples: Vec<f32>,
    pos: usize,
}

impl PcmSymphonia {
    /// Opens a mono or stereo file and buffers its first nonempty packet.
    pub fn open(path: impl AsRef<Path>) -> IoResult<Self> {
        let input = MediaSourceStream::new(Box::new(File::open(path)?), Default::default());
        let format = ::symphonia::default::get_probe()
            .probe(&Hint::new(), input, Default::default(), Default::default())
            .map_err(IoError::other)?;
        let track = format
            .default_track(TrackType::Audio)
            .ok_or_else(|| IoError::other("missing audio track"))?;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|p| p.audio())
            .ok_or_else(|| IoError::other("missing audio parameters"))?;
        let mut codecs = CodecRegistry::new();
        ::symphonia::default::register_enabled_codecs(&mut codecs);
        #[cfg(feature = "symphonia_opus")]
        codecs.register_audio_decoder::<symphonia_adapter_libopus::OpusDecoder>();
        let decoder =
            codecs.make_audio_decoder(params, &Default::default()).map_err(IoError::other)?;
        let mut source = Self {
            track: track.id,
            format,
            decoder,
            spec: PcmSpec::new(PcmSample::F32, AudioChannels::Mono, 0),
            samples: Vec::new(),
            pos: 0,
        };
        source.spec = source.next_block()?.ok_or(IoErrorKind::UnexpectedEof)?;
        Ok(source)
    }

    /// Returns the decoded format at the track's sample rate.
    pub const fn spec(&self) -> PcmSpec {
        self.spec
    }

    fn next_block(&mut self) -> IoResult<Option<PcmSpec>> {
        while let Some(packet) = self.format.next_packet().map_err(IoError::other)? {
            if packet.track_id != self.track {
                continue;
            }
            let buf = self.decoder.decode(&packet).map_err(IoError::other)?;
            if buf.samples_interleaved() == 0 {
                continue;
            }
            let channels = match buf.spec().channels().count() {
                1 => AudioChannels::Mono,
                2 => AudioChannels::Stereo,
                _ => return Err(IoErrorKind::Unsupported.into()),
            };
            let spec = PcmSpec::new(PcmSample::F32, channels, buf.spec().rate());
            if self.spec.sample_rate != 0 && self.spec != spec {
                return Err(IoError::other("audio format changed"));
            }
            self.samples.resize(buf.samples_interleaved(), 0.0);
            buf.copy_to_slice_interleaved(&mut self.samples);
            self.pos = 0;
            return Ok(Some(spec));
        }
        Ok(None)
    }
}

impl PcmStream for PcmSymphonia {
    type Error = IoError;
    fn pcm_spec(&self) -> Option<PcmSpec> {
        Some(self.spec)
    }
    fn pcm_layout(&self) -> Option<PcmLayout> {
        Some(PcmLayout::Interleaved)
    }
}

impl PcmSource<f32> for PcmSymphonia {
    fn read(&mut self, pcm: PcmBuf<f32, &mut [f32]>) -> IoResult<usize> {
        if pcm.spec != self.spec || pcm.frames().is_none() {
            return Err(IoErrorKind::InvalidInput.into());
        }
        let mut written = 0;
        while written < pcm.data.len() {
            if self.pos == self.samples.len() && self.next_block()?.is_none() {
                break;
            }
            let src = &self.samples[self.pos..];
            let dst = &mut pcm.data[written..];
            let n = src.len().min(dst.len());
            dst[..n].copy_from_slice(&src[..n]);
            self.pos += n;
            written += n;
        }
        Ok(written / self.spec.channel_count())
    }

    fn read_all(&mut self, pcm: PcmBuf<f32, &mut [f32]>) -> IoResult<()> {
        let frames = pcm.frames();
        if Some(self.read(pcm)?) != frames {
            return Err(IoErrorKind::UnexpectedEof.into());
        }
        Ok(())
    }
}
