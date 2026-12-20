use std::sync::atomic::{AtomicI32, AtomicU64, AtomicUsize, Ordering::Relaxed};

#[derive(Default)]
pub(super) struct Timing {
    count: AtomicU64,
    total: AtomicU64,
    min: AtomicU64,
    max: AtomicU64,
}

#[derive(Debug)]
pub struct DurationUs {
    pub min: f64,
    pub avg: f64,
    pub max: f64,
}

impl Timing {
    pub(super) fn record(&self, start: u64) {
        let ticks = counter().saturating_sub(start);
        // One writer per callback. Store the complement so the initial min is MAX.
        self.min.fetch_max(!ticks, Relaxed);
        self.max.fetch_max(ticks, Relaxed);
        self.total.fetch_add(ticks, Relaxed);
        self.count.fetch_add(1, Relaxed);
    }

    fn read(&self, scale: f64) -> Option<DurationUs> {
        let count = self.count.load(Relaxed);
        if count == 0 || scale == 0. {
            return None;
        }
        Some(DurationUs {
            min: (!self.min.load(Relaxed)) as f64 * scale,
            avg: self.total.load(Relaxed) as f64 * scale / count as f64,
            max: self.max.load(Relaxed) as f64 * scale,
        })
    }
}

// Never fall back to a system clock in an audio callback.
#[cfg(target_arch = "x86_64")]
pub(super) fn counter() -> u64 {
    use std::arch::x86_64::{_mm_lfence, _rdtsc};
    // SAFETY: SSE2 and RDTSC are baseline features on x86-64. Fences keep
    // sample processing inside the measured interval.
    unsafe {
        _mm_lfence();
        let ticks = _rdtsc();
        _mm_lfence();
        ticks
    }
}

#[cfg(not(target_arch = "x86_64"))]
pub(super) fn counter() -> u64 {
    0
}

#[derive(Default)]
pub(super) struct Stats {
    pub input: Timing,
    pub output: Timing,
    pub underruns: AtomicU64,
    pub overruns: AtomicU64,
    pub fill: AtomicUsize,
    pub drift_ppm: AtomicI32,
}

#[derive(Debug)]
pub struct Diagnostics {
    pub input_us: Option<DurationUs>,
    pub output_us: Option<DurationUs>,
    pub underruns: u64,
    pub overruns: u64,
    pub fill: usize,
    /// Positive values mean faster input consumption.
    pub drift_ppm: i32,
}

impl Stats {
    pub(super) fn read(&self, scale: f64) -> Diagnostics {
        Diagnostics {
            input_us: self.input.read(scale),
            output_us: self.output.read(scale),
            underruns: self.underruns.load(Relaxed),
            overruns: self.overruns.load(Relaxed),
            fill: self.fill.load(Relaxed),
            drift_ppm: self.drift_ppm.load(Relaxed),
        }
    }
}

pub(super) fn calibrate() -> f64 {
    let time = std::time::Instant::now();
    let start = counter();
    std::thread::sleep(std::time::Duration::from_millis(25));
    let ticks = counter().saturating_sub(start);
    if ticks == 0 {
        return 0.;
    }
    time.elapsed().as_secs_f64() * 1e6 / ticks as f64
}
