//! Inspect an audio file in blocks of 257 frames.
use devela_extend::devela::{IoError, IoResult, PcmBuf, PcmSource, PcmSymphonia};

fn main() -> IoResult<()> {
    let path = std::env::args_os().nth(1).ok_or_else(|| IoError::other("expected a file"))?;
    let mut source = PcmSymphonia::open(path)?;
    let spec = source.spec();
    let mut samples = vec![0.0; 257 * spec.channel_count()];
    let mut frames = 0u64;
    let mut peak = 0.0f32;
    loop {
        let n = source.read(PcmBuf::from_interleaved_mut(&mut samples, spec))?;
        if n == 0 {
            break;
        }
        frames += n as u64;
        for sample in &samples[..n * spec.channel_count()] {
            peak = peak.max(sample.abs());
        }
    }
    println!("{spec} · {frames} frames · peak {peak:.4}");
    Ok(())
}
