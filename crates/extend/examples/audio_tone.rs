//! Play a quiet 440 Hz tone for one second on the selected host.
use devela_extend::devela::{CpalHost, IoResult};
use std::{sync::mpsc, time::Duration};

fn main() -> IoResult<()> {
    let arg = std::env::args().nth(1);
    let host = match arg.as_deref() {
        Some("--list") => {
            for name in CpalHost::names() {
                println!("{name}");
            }
            return Ok(());
        }
        Some(name) => CpalHost::named(name)?,
        None => CpalHost::open(),
    };
    let (tx, rx) = mpsc::sync_channel(1);
    let mut frame = 0u64;
    let stream = host.output(
        move |mut buf| {
            let rate = buf.sample_rate() as f32;
            let channels = buf.channel_count();
            for dst in buf.data_mut().chunks_exact_mut(channels) {
                let t = frame as f32 / rate;
                let gain = (t.min(1.0 - t) * 100.0).clamp(0.0, 1.0);
                dst.fill(0.06 * gain * (t * 440.0 * std::f32::consts::TAU).sin());
                frame += 1;
            }
        },
        move |e| {
            let _ = tx.try_send(e);
        },
    )?;
    println!("{} · {}", host.name(), stream.spec());
    stream.play()?;
    if let Ok(e) = rx.recv_timeout(Duration::from_millis(1300)) {
        return Err(e);
    }
    Ok(())
}
