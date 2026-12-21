use astral_io::shm::{ABI_VERSION, CAPACITY, CHANNELS, MAGIC, SAMPLE_RATE, probe};
use std::process::ExitCode;

fn main() -> ExitCode {
    println!(r"Opening Global\AstralAudio_Shm_v1 (read-only)");
    match probe() {
        Ok(snapshot) => {
            println!("Validated magic={MAGIC:#010X} ABI={ABI_VERSION}");
            println!("sample_rate={SAMPLE_RATE} Hz channels={CHANNELS} capacity={CAPACITY} frames");
            println!("{snapshot:#?}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Shared memory probe failed: {error}");
            ExitCode::FAILURE
        }
    }
}
