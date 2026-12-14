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
    clip.truncate(frames * channels);
    let mut start = 0u64;
    let (tx, rx) = mpsc::sync_channel(1);
    let stream = host.output(
        move |mut buf| {
            let src = PcmBuf::from_interleaved(&clip, spec);
            // CPAL zeroes the block, including any tail beyond the clip.
            if let Some(n) = src.render_linear(start, &mut buf) {
                start += n as u64;
                let used = n * buf.channel_count();
                for sample in &mut buf.data_mut()[..used] {
                    *sample *= 0.2;
                }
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
