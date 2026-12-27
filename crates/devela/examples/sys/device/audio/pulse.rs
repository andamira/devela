#!/usr/bin/env -S rust-script -c
//! ```cargo
//! [package]
//! name = "pulse"
//! [dependencies.devela]
//! path = "../../../.."
//! # git = "https://github.com/andamira/devela"
//! features = ["pulse", "std"]
//! ```

use devela::{
    AudioChannels, AudioStreamDir, ConstInit, Error, FloatConst, PcmBuf, PcmDrain, PcmRaw,
    PcmSample, PcmSampleType, PcmSink, PcmSource, PcmSpec, PcmWav, PcmWavFmt, Pulse, PulseConfig,
    PulseError, PulsePcmHandle, sleep4,
};

const RATE: u32 = 48_000;
const SECONDS: usize = 3;
const CHUNK_FRAMES: usize = 512;
const CAPTURE_WAV: &str = "capture.wav";

fn main() {
    if let Err(err) = try_main() {
        eprintln!("pulse_lab: {err}");
        std::process::exit(1);
    }
}
fn try_main() -> Result<(), Box<dyn Error>> {
    Pulse::require_available()?;

    let action = std::env::args().nth(1).unwrap_or_else(|| "roundtrip".into());
    match action.as_str() {
        "devices" => list_devices()?,
        "beep" => {
            play_beep(880.0, 160)?;
            sleep4![0.5];
            play_beep(440.0, 160)?;
        }
        "roundtrip" => run_roundtrip(true, true)?,
        "planar" => run_planar_roundtrip(true)?,
        "all" => {
            list_devices()?;
            run_roundtrip(true, true)?;
            run_planar_roundtrip(true)?;
        }
        _ => {
            eprintln!("usage: pulse_lab [devices|beep|roundtrip|planar|all]");
            eprintln!("unknown action: {action}");
        }
    }
    Ok(())
}

/* actions */

fn list_devices() -> Result<(), PulseError> {
    Pulse::for_each_pcm_device(|dev| {
        println!("{dev:?}");
        Ok(())
    })
}
fn run_roundtrip(save: bool, cue: bool) -> Result<(), Box<dyn Error>> {
    let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Mono, RATE);
    cue_recording_start(cue)?;
    let mut ain = open(AudioStreamDir::Capture, spec)?;
    eprintln!("Recording {SECONDS}s of {spec}...");
    let samples = record::<_, i16>(&mut ain, spec, SECONDS)?;
    drop(ain);
    cue_recording_stop(cue)?;
    report_captured(spec, &samples);
    let mut aout = open(AudioStreamDir::Playback, spec)?;
    println!("Playing back...");
    play::<_, i16>(&mut aout, spec, &samples)?;
    if save {
        save_wav_i16(CAPTURE_WAV, spec, &samples)?;
        println!("Saved {CAPTURE_WAV}");
    }
    Ok(())
}

fn run_planar_roundtrip(cue: bool) -> Result<(), Box<dyn Error>> {
    let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Stereo, RATE);
    let frames = spec.sample_rate as usize * SECONDS;
    let (mut left, mut right) = (vec![0i16; frames], vec![0i16; frames]);
    cue_recording_start(cue)?;
    let mut ain = open(AudioStreamDir::Capture, spec)?;
    eprintln!("Recording {SECONDS}s of planar {spec}...");
    let mut capture_planes: [&mut [i16]; 2] = [&mut left, &mut right];
    ain.read_all_planar(PcmBuf::from_planar_mut(&mut capture_planes[..], spec))?;
    drop(ain);
    cue_recording_stop(cue)?;
    let mut aout = open(AudioStreamDir::Playback, spec)?;
    println!("Playing back...");
    let playback_planes: &[&[i16]] = &[&left, &right];
    aout.write_all_planar(PcmBuf::from_planar(playback_planes, spec))?;
    aout.drain()?;
    Ok(())
}

/// Opens the default sink or source, asking for a short latency.
fn open(dir: AudioStreamDir, spec: PcmSpec) -> Result<PulsePcmHandle, PulseError> {
    let config = PulseConfig {
        app_name: c"devela pulse example",
        latency_ms: Some(50),
        ..PulseConfig::INIT
    };
    Pulse::open_pcm_with(None, dir, spec, config)
}

/* generic path, the same for any backend */

fn record<I, T>(input: &mut I, spec: PcmSpec, seconds: usize) -> Result<Vec<T>, Box<dyn Error>>
where
    T: PcmSampleType,
    I: PcmSource<T>,
    I::Error: Error + 'static,
{
    let frames = spec.sample_rate as usize * seconds;
    let mut samples = vec![T::SILENCE; frames * spec.channel_count()];
    input.read_all(PcmBuf::from_interleaved_mut(&mut samples[..], spec))?;
    Ok(samples)
}

fn play<O, T>(output: &mut O, spec: PcmSpec, samples: &[T]) -> Result<(), Box<dyn Error>>
where
    T: PcmSampleType,
    O: PcmSink<T> + PcmDrain,
    O::Error: Error + 'static,
{
    output.write_all_drain(PcmBuf::from_interleaved(samples, spec))?;
    Ok(())
}

/* cues / reports / files */

fn cue_recording_start(enabled: bool) -> Result<(), PulseError> {
    if enabled {
        eprintln!("cue: recording starts after beep");
        sleep4![0.9];
        play_beep(880.0, 500)?;
        sleep4![0.1];
    }
    Ok(())
}
fn cue_recording_stop(enabled: bool) -> Result<(), PulseError> {
    if enabled {
        eprintln!("cue: recording stopped");
        play_beep(440.0, 160)?;
        sleep4![0.5];
    }
    Ok(())
}
fn report_captured(spec: PcmSpec, samples: &[i16]) {
    let frames = samples.len() / spec.channel_count();
    let peak = samples.iter().map(|&s| i32::from(s).abs()).max().unwrap_or(0);
    println!("Captured {frames} frames, peak amplitude: {peak}");
}

/* small local synth cue */

fn play_beep(freq: f32, millis: usize) -> Result<(), PulseError> {
    let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Stereo, RATE);
    let mut pcm = open(AudioStreamDir::Playback, spec)?;
    let channels = spec.channel_count();
    let mut phase = 0.0f32;
    let step = f32::TAU * freq / spec.sample_rate as f32;
    let mut data = vec![0i16; CHUNK_FRAMES * channels];
    let mut remaining = spec.sample_rate as usize * millis / 1000;
    while remaining > 0 {
        let frames = remaining.min(CHUNK_FRAMES);
        for frame in data[..frames * channels].chunks_exact_mut(channels) {
            frame.fill((phase.sin() * i16::MAX as f32 * 0.18) as i16);
            phase += step;
            if phase >= f32::TAU {
                phase -= f32::TAU;
            }
        }
        pcm.write_all_from(&data[..frames * channels])?;
        remaining -= frames;
    }
    pcm.drain()?;
    Ok(())
}

/* files */

fn save_wav_i16(path: &str, spec: PcmSpec, samples: &[i16]) -> Result<(), Box<dyn Error>> {
    let mut bytes = vec![0u8; samples.len() * 2];
    let written = PcmRaw::encode_i16_le_into(&mut bytes, spec, samples)?;
    PcmWav::to_file(path, PcmWavFmt::from_spec(spec)?, &bytes[..written])?;
    Ok(())
}
