//! Preview up to five seconds. Decode before starting the device.
use devela_extend::devela::{CpalHost, IoError, IoResult, PcmBuf, PcmSource, PcmSymphonia};
use std::{sync::mpsc, time::Duration};

fn main() -> IoResult<()> {
    let mut args = std::env::args_os().skip(1);
    let mut source =
        PcmSymphonia::open(args.next().ok_or_else(|| IoError::other("expected a file"))?)?;
    let host = match args.next() {
        Some(name) => CpalHost::named(&name.to_string_lossy())?,
        None => CpalHost::open(),
    };
    let spec = source.spec();
    let rate = spec.sample_rate as usize;
    if !(1..=384000).contains(&rate) {
        return Err(IoError::other("unsupported preview rate"));
    }
    let channels = spec.channel_count();
    let mut clip = vec![0.0; 5 * rate * channels];
    let frames = source.read(PcmBuf::from_interleaved_mut(&mut clip, spec))?;
    let mut phase = 0u64;
    let (tx, rx) = mpsc::sync_channel(1);
    let stream = host.output(
        move |mut buf| {
            let out_rate = u64::from(buf.sample_rate());
            let width = buf.channel_count();
            for dst in buf.data_mut().chunks_exact_mut(width) {
                let i = (phase / out_rate) as usize;
                if i >= frames {
                    break;
                }
                // Linear interpolation for this preview only.
                let t = (phase % out_rate) as f32 / out_rate as f32;
                let sample = |channel| {
                    let a = clip[i * channels + channel];
                    let b = clip[(i + 1).min(frames - 1) * channels + channel];
                    (a + t * (b - a)) * 0.2
                };
                let (left, right) = (sample(0), sample(channels - 1));
                if width == 1 {
                    dst[0] = (left + right) * 0.5;
                } else {
                    dst.copy_from_slice(&[left, right]);
                }
                phase += rate as u64;
            }
        },
        move |e| {
            let _ = tx.try_send(e);
        },
    )?;
    println!("{spec} → {} · {}", host.name(), stream.spec());
    stream.play()?;
    let wait = Duration::from_secs_f64(frames as f64 / rate as f64 + 0.3);
    if let Ok(e) = rx.recv_timeout(wait) {
        return Err(e);
    }
    Ok(())
}
