use astral_io::shm::{AstralShmClient, CAPACITY, CHANNELS, CLIENT, SERVER, ShmSnapshot, probe};
use std::error::Error;
use std::thread;
use std::time::{Duration, Instant};

fn print_snapshot(label: &str, snapshot: &ShmSnapshot) {
    println!(
        "{label}: active_flags={} render_write_pos={} render_read_pos={} heartbeat={} xrun_count={}",
        snapshot.active_flags,
        snapshot.render_write_pos,
        snapshot.render_read_pos,
        snapshot.heartbeat,
        snapshot.xrun_count,
    );
}

fn main() -> Result<(), Box<dyn Error>> {
    println!(r"Opening Global\AstralAudio_Shm_v1 for a 5-second render probe");
    let mut client = AstralShmClient::open()?;
    let initial = probe()?;
    print_snapshot("Initial", &initial);
    if initial.active_flags != (SERVER | CLIENT) {
        return Err("expected active_flags=3 (ASTRAL_SERVER | ASTRAL_CLIENT)".into());
    }

    let mut samples = [0.0; CAPACITY * CHANNELS];
    let mut total_frames = 0_u64;
    let mut peak = 0.0_f32;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        let frames = client.read_render_frames(&mut samples);
        if frames == 0 {
            thread::sleep(Duration::from_millis(1));
            continue;
        }
        total_frames += frames as u64;
        for sample in &samples[..frames * CHANNELS] {
            peak = peak.max(sample.abs());
        }
    }

    let end = probe()?;
    drop(client);
    let released = probe();
    print_snapshot("Final", &end);
    println!(
        "Deltas: heartbeat={} xrun_count={}",
        end.heartbeat.wrapping_sub(initial.heartbeat),
        end.xrun_count.wrapping_sub(initial.xrun_count),
    );
    println!("Total received PCM frames: {total_frames}");
    println!("Peak amplitude: {peak} ({:.1} dBFS)", 20.0 * peak.log10());

    let flags = released?.active_flags;
    println!("After drop (read-only): active_flags={flags}");
    if flags != SERVER {
        return Err("expected active_flags=1 (ASTRAL_SERVER) after drop".into());
    }
    if total_frames == 0 || end.render_write_pos == initial.render_write_pos {
        return Err("no live render frames detected".into());
    }
    if peak == 0.0 {
        eprintln!("Received silent PCM. Check the playback device and volume.");
    }
    Ok(())
}
