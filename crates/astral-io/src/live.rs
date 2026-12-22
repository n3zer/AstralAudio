//! Default-device monitoring. Capture and playback may use independent clocks.
#[cfg(feature = "asio")]
mod asio;
mod cables;
pub use cables::{CableError, CableRoutes, cable_status};
mod diagnostics;
use crate::AudioBackend;
use astral_engine::{
    ChainError, FxChain, FxSlot,
    mixer::{MixerControl, MixerGraph, Route, RoutingError},
    resample::{InvalidRate, StereoResampler},
};
use cpal::{
    BufferSize, SampleFormat, StreamConfig, SupportedStreamConfigRange as Range,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
pub use diagnostics::{Diagnostics, DurationUs};
use diagnostics::{Stats, counter};
use rtrb::{Consumer, Producer, RingBuffer};
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering::{Acquire, Relaxed, Release},
    },
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LiveError {
    #[error(transparent)]
    Cable(#[from] CableError),
    #[error("no default {0} device")]
    Missing(&'static str),
    #[error("buffer size must be 1..=65536 frames")]
    Buffer,
    #[error("no usable f32 configuration for default {0} device")]
    NoFormat(&'static str),
    #[error(transparent)]
    Rate(#[from] InvalidRate),
    #[error(transparent)]
    Formats(#[from] cpal::SupportedStreamConfigsError),
    #[error(transparent)]
    Build(#[from] cpal::BuildStreamError),
    #[error(transparent)]
    Play(#[from] cpal::PlayStreamError),
    #[error("ASIO support is not enabled in this build (rebuild with --features asio)")]
    AsioUnsupported,
    #[error("ASIO driver not found: {0}")]
    AsioDriverNotFound(String),
    #[error("ASIO backend error: {0}")]
    Asio(String),
    #[error("failed to start fallback audio clock: {0}")]
    Clock(#[from] std::io::Error),
    #[error(transparent)]
    Chain(#[from] ChainError),
    #[error(transparent)]
    Routing(#[from] RoutingError),
}

type Frame = [f32; 2];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputSource {
    /// Follow the OS default input device.
    Default,
    /// Intentionally unassigned; always outputs silence.
    None,
    /// Capture from the named physical input device.
    Device(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutputSource {
    /// Follow the OS default output device.
    Default,
    /// Intentionally unassigned; the bus renders but reaches no hardware.
    None,
    /// Play through the named physical output device.
    Device(String),
}

/// Output buses grouped by physical device so shared devices open once.
#[derive(Debug, Default, PartialEq, Eq)]
struct OutputPlan {
    /// Unique device names in first-use order.
    devices: Vec<String>,
    /// Per output bus: index into `devices`, or `None` when silent or missing.
    targets: Vec<Option<usize>>,
    /// Output buses whose default device does not exist.
    missing: Vec<usize>,
}

fn plan_outputs(sources: &[OutputSource], default_name: Option<&str>) -> OutputPlan {
    let mut plan = OutputPlan::default();
    for (bus, source) in sources.iter().enumerate() {
        let name = match source {
            OutputSource::None => None,
            OutputSource::Default => {
                if default_name.is_none() {
                    plan.missing.push(bus);
                }
                default_name
            }
            OutputSource::Device(name) => Some(name.as_str()),
        };
        let target = name.map(|name| {
            plan.devices
                .iter()
                .position(|d| d == name)
                .unwrap_or_else(|| {
                    plan.devices.push(name.to_owned());
                    plan.devices.len() - 1
                })
        });
        plan.targets.push(target);
    }
    plan
}

/// Feed for a secondary output device, written by the mixer callback.
struct OutputSink {
    buses: Vec<usize>,
    tx: Producer<Frame>,
    scratch: Vec<Frame>,
}

/// Secondary device callback state. Converts mixer-rate frames to the device clock.
struct SinkPlayback {
    rx: Consumer<Frame>,
    converter: StereoResampler,
    channels: usize,
}

impl SinkPlayback {
    fn render(&mut self, data: &mut [f32]) {
        self.converter
            .update_fill(self.rx.slots(), self.rx.buffer().capacity());
        for frame in data.chunks_exact_mut(self.channels) {
            let [l, r] = self
                .converter
                .next_frame(|| Some(self.rx.pop().unwrap_or([0.; 2])))
                .unwrap_or_default();
            if self.channels == 1 {
                frame[0] = (l + r) * 0.5;
            } else {
                frame[0] = l;
                frame[1] = r;
                frame[2..].fill(0.);
            }
        }
    }
}

struct CaptureSlot {
    rx: Consumer<Frame>,
    converter: StereoResampler,
    scratch: Vec<Frame>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FeedTarget {
    Input(usize),
    Group(usize),
}

struct StripFeed {
    target: FeedTarget,
    /// Index into `Playback::captures`, or `None` for silent/missing strips.
    capture: Option<usize>,
}

fn capture(data: &[f32], channels: usize, tx: &mut Producer<Frame>, stats: &Stats) {
    let start = counter();
    for frame in data.chunks_exact(channels) {
        let right = if channels == 1 { frame[0] } else { frame[1] };
        if tx.push([frame[0], right]).is_err() {
            // Count callbacks affected, not the number of lost samples.
            stats.overruns.fetch_add(1, Relaxed);
            break;
        }
    }
    stats
        .fill
        .store(tx.buffer().capacity() - tx.slots(), Relaxed);
    stats.input.record(start);
}

struct VirtualAsioBridge {
    endpoint: astral_virtual_asio::shm::HostEndpoint,
    from: [Vec<f32>; astral_virtual_asio::shm::CHANNELS],
    to: [Vec<f32>; astral_virtual_asio::shm::CHANNELS],
}

impl VirtualAsioBridge {
    fn try_open(sample_rate: u32, block: usize) -> Option<Self> {
        let endpoint =
            astral_virtual_asio::shm::HostEndpoint::create(sample_rate, block as u32).ok()?;
        Some(Self {
            endpoint,
            from: std::array::from_fn(|_| vec![0.0_f32; block]),
            to: std::array::from_fn(|_| vec![0.0_f32; block]),
        })
    }

    fn exchange(&mut self, graph: &MixerGraph, n: usize) -> bool {
        let copy_bus = |bus: usize, l_dst: &mut [f32], r_dst: &mut [f32]| {
            if let Some((l, r)) = graph.output(bus) {
                l_dst[..n].copy_from_slice(&l[..n]);
                r_dst[..n].copy_from_slice(&r[..n]);
            } else {
                l_dst[..n].fill(0.0);
                r_dst[..n].fill(0.0);
            }
        };
        let [f0, f1, f2, f3] = &mut self.from;
        copy_bus(0, f0, f1);
        copy_bus(1, f2, f3);
        let from_refs: [&[f32]; 4] = [&f0[..n], &f1[..n], &f2[..n], &f3[..n]];
        let [t0, t1, t2, t3] = &mut self.to;
        let mut to_refs: [&mut [f32]; 4] = [&mut t0[..n], &mut t1[..n], &mut t2[..n], &mut t3[..n]];
        self.endpoint.exchange(&from_refs, &mut to_refs, n)
    }
}

struct Playback {
    cables: cables::PlaybackPool,
    cues: crate::cues::CuePlayer,
    cue_scratch: Vec<Frame>,
    virtual_asio: Option<VirtualAsioBridge>,
    captures: Vec<CaptureSlot>,
    feeds: Vec<StripFeed>,
    graph: MixerGraph,
    /// Output buses summed into this (clock-driving) device.
    outputs: Vec<usize>,
    sinks: Vec<OutputSink>,
    channels: usize,
    block: usize,
}

impl Playback {
    fn render(&mut self, data: &mut [f32], stats: &Stats) {
        let start = counter();
        data.fill(0.);
        let mut underrun = false;
        for slot in &mut self.captures {
            slot.converter
                .update_fill(slot.rx.slots(), slot.rx.buffer().capacity());
        }
        // Backends may deliver larger blocks than the requested period.
        for chunk in data.chunks_mut(self.block * self.channels) {
            let n = chunk.len() / self.channels;
            // Pull each active hardware ring buffer once per block so strips
            // sharing a device read identical samples lock-free.
            for slot in &mut self.captures {
                for frame in &mut slot.scratch[..n] {
                    *frame = slot
                        .converter
                        .next_frame(|| {
                            Some(slot.rx.pop().unwrap_or_else(|_| {
                                underrun = true;
                                [0.; 2]
                            }))
                        })
                        .unwrap_or_default();
                }
            }
            let mut input_count = 0usize;
            for feed in &self.feeds {
                match feed.target {
                    FeedTarget::Input(strip) => {
                        input_count = input_count.max(strip + 1);
                        let Some((left, right)) = self.graph.input(strip) else {
                            continue;
                        };
                        if let Some(cap_idx) = feed.capture {
                            let src = &self.captures[cap_idx].scratch[..n];
                            for ((l, r), frame) in
                                left[..n].iter_mut().zip(&mut right[..n]).zip(src)
                            {
                                *l = frame[0];
                                *r = frame[1];
                            }
                        } else {
                            left[..n].fill(0.);
                            right[..n].fill(0.);
                        }
                    }
                    FeedTarget::Group(group) => {
                        if let Some(cap_idx) = feed.capture {
                            let Some((left, right)) = self.graph.group_input(group) else {
                                continue;
                            };
                            let src = &self.captures[cap_idx].scratch[..n];
                            for ((l, r), frame) in
                                left[..n].iter_mut().zip(&mut right[..n]).zip(src)
                            {
                                *l = frame[0];
                                *r = frame[1];
                            }
                        }
                    }
                }
            }
            // Extra inputs not bound to a feed may receive sends and must not
            // recirculate the previous block.
            let mut strip = input_count;
            while let Some((left, right)) = self.graph.input(strip) {
                left[..n].fill(0.);
                right[..n].fill(0.);
                strip += 1;
            }
            self.cables.read(&mut self.graph, n);
            if self.graph.process(n).is_err() {
                break;
            }
            self.cables.write(&self.graph, n);
            // Exchange clean mixer audio with AstralAudio Virtual ASIO before mixing
            // local keybind cues so cues never leak into DAW capture.
            let daw_active = self
                .virtual_asio
                .as_mut()
                .is_some_and(|bridge| bridge.exchange(&self.graph, n));
            // Mix local keybind cues after virtual-cable capture so cues never leak
            // into virtual microphones, sends, or FX chains.
            let has_monitor_outputs = !self.outputs.is_empty() || !self.sinks.is_empty();
            if has_monitor_outputs {
                self.cues.render_block(&mut self.cue_scratch[..n]);
            }
            // `chunk` starts zeroed, so buses sharing this device sum.
            if !self.outputs.is_empty() {
                for &bus in &self.outputs {
                    let Some((left, right)) = self.graph.output(bus) else {
                        continue;
                    };
                    for ((frame, l), r) in
                        chunk.chunks_exact_mut(self.channels).zip(left).zip(right)
                    {
                        if self.channels == 1 {
                            frame[0] += (l + r) * 0.5;
                        } else {
                            frame[0] += *l;
                            frame[1] += *r;
                        }
                    }
                }
                if daw_active && let Some(ref bridge) = self.virtual_asio {
                    let [tl, tr, ..] = &bridge.to;
                    for ((frame, &l), &r) in chunk
                        .chunks_exact_mut(self.channels)
                        .zip(&tl[..n])
                        .zip(&tr[..n])
                    {
                        if self.channels == 1 {
                            frame[0] += (l + r) * 0.5;
                        } else {
                            frame[0] += l;
                            frame[1] += r;
                        }
                    }
                }
                for (frame, &[cl, cr]) in chunk
                    .chunks_exact_mut(self.channels)
                    .zip(&self.cue_scratch[..n])
                {
                    if self.channels == 1 {
                        frame[0] += (cl + cr) * 0.5;
                    } else {
                        frame[0] += cl;
                        frame[1] += cr;
                    }
                }
            }
            for sink in &mut self.sinks {
                let mix = &mut sink.scratch[..n];
                mix.fill([0.; 2]);
                for &bus in &sink.buses {
                    let Some((left, right)) = self.graph.output(bus) else {
                        continue;
                    };
                    for ((frame, l), r) in mix.iter_mut().zip(left).zip(right) {
                        frame[0] += *l;
                        frame[1] += *r;
                    }
                }
                if !sink.buses.is_empty() {
                    if daw_active && let Some(ref bridge) = self.virtual_asio {
                        let [tl, tr, ..] = &bridge.to;
                        for ((frame, &l), &r) in mix.iter_mut().zip(&tl[..n]).zip(&tr[..n]) {
                            frame[0] += l;
                            frame[1] += r;
                        }
                    }
                    for (frame, &[cl, cr]) in mix.iter_mut().zip(&self.cue_scratch[..n]) {
                        frame[0] += cl;
                        frame[1] += cr;
                    }
                }
                // A full ring means the device stalled or vanished: drop, never block.
                for frame in &sink.scratch[..n] {
                    if sink.tx.push(*frame).is_err() {
                        break;
                    }
                }
            }
        }
        if underrun {
            stats.underruns.fetch_add(1, Relaxed);
        }
        if let Some(primary) = self.captures.first() {
            stats.fill.store(primary.rx.slots(), Relaxed);
            stats
                .drift_ppm
                .store(primary.converter.drift_ppm().round() as i32, Relaxed);
        } else {
            stats.fill.store(0, Relaxed);
            stats.drift_ppm.store(0, Relaxed);
        }
        stats.output.record(start);
    }
}

type Sink = (cpal::Stream, Producer<Frame>, Consumer<cpal::StreamError>);

/// Open a secondary output device fed from the mixer at `mixer_rate`.
fn open_sink(
    device: &cpal::Device,
    config: &StreamConfig,
    buffer: BufferSize,
    preferred: u32,
    mixer_rate: u32,
    block: usize,
) -> Result<Sink, LiveError> {
    let device_rate = config.sample_rate.0;
    // Ring capacity is in mixer frames, including when the device rate differs.
    let period = (u64::from(preferred) * u64::from(mixer_rate)).div_ceil(u64::from(device_rate));
    let eight_periods = block.max(period as usize) * 8;
    let open = |buf: BufferSize| -> Result<Sink, LiveError> {
        let mut cfg = config.clone();
        cfg.buffer_size = buf;
        let capacity = eight_periods.max(match buf {
            BufferSize::Fixed(_) => 2048,
            BufferSize::Default => 8192,
        });
        let (mut tx, rx) = RingBuffer::new(capacity);
        // Start at the controller midpoint with headroom in both directions.
        for _ in 0..capacity / 2 {
            let _ = tx.push([0.; 2]);
        }
        let (mut se, sink_errors) = RingBuffer::new(8);
        let mut sink = SinkPlayback {
            rx,
            converter: StereoResampler::new(mixer_rate, device_rate)?,
            channels: usize::from(cfg.channels),
        };
        let stream = device.build_output_stream(
            &cfg,
            move |data: &mut [f32], _| sink.render(data),
            move |err| {
                let _ = se.push(err);
            },
            None,
        )?;
        stream.play()?;
        Ok((stream, tx, sink_errors))
    };
    match open(buffer) {
        Err(_) if !matches!(buffer, BufferSize::Default) => open(BufferSize::Default),
        result => result,
    }
}

pub(crate) fn best_config(ranges: impl Iterator<Item = Range>) -> Option<StreamConfig> {
    configuration(ranges)
}

fn configuration(ranges: impl Iterator<Item = Range>) -> Option<StreamConfig> {
    ranges
        .filter(|r| {
            r.sample_format() == SampleFormat::F32
                && r.channels() > 0
                && r.max_sample_rate().0 > 0
                && r.min_sample_rate() <= r.max_sample_rate()
        })
        .map(|r| {
            let rate = cpal::SampleRate(48000).clamp(r.min_sample_rate(), r.max_sample_rate());
            r.with_sample_rate(rate).config()
        })
        .min_by_key(|c| (c.channels.abs_diff(2), c.sample_rate.0.abs_diff(48000)))
}

#[derive(Debug, PartialEq, Eq)]
enum ClockChoice {
    /// Use the bound device at `devices[index]` directly as the primary output stream.
    Bound(usize),
    /// Drive the mixer silently from the OS default output device.
    Default,
    /// Drive the mixer silently from the AstralAudio Virtual Audio Device playback endpoint.
    VirtualDevice,
    /// Drive the mixer from a host-side monotonic drift-compensated timer thread at `rate` Hz.
    Timer(u32),
}

fn select_clock(
    device_rates: &[Option<u32>],
    default_output_rate: Option<u32>,
    has_48k_virtual_device: bool,
    needs_48k: bool,
) -> ClockChoice {
    let target = crate::shm::v2::SAMPLE_RATE;
    let compatible = |rate: u32| !needs_48k || rate == target;
    if let Some(index) = device_rates
        .iter()
        .position(|rate| rate.is_some_and(compatible))
    {
        return ClockChoice::Bound(index);
    }
    if needs_48k {
        if default_output_rate.is_some_and(compatible) {
            ClockChoice::Default
        } else if has_48k_virtual_device {
            ClockChoice::VirtualDevice
        } else {
            ClockChoice::Timer(target)
        }
    } else if default_output_rate.is_some() {
        ClockChoice::Default
    } else {
        // Cable-only or headless setups without a physical output still run at 48 kHz.
        ClockChoice::Timer(target)
    }
}

#[cfg(windows)]
struct WinClockSleeper {
    timer: windows_sys::Win32::Foundation::HANDLE,
    stop_event: windows_sys::Win32::Foundation::HANDLE,
}

#[cfg(windows)]
unsafe impl Send for WinClockSleeper {}

#[cfg(windows)]
impl WinClockSleeper {
    fn new() -> Option<Self> {
        use windows_sys::Win32::System::Threading::{
            CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateEventW, CreateWaitableTimerExW,
            TIMER_ALL_ACCESS,
        };
        let timer = unsafe {
            CreateWaitableTimerExW(
                std::ptr::null(),
                std::ptr::null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS,
            )
        };
        if timer.is_null() {
            return None;
        }
        let stop_event = unsafe { CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()) };
        if stop_event.is_null() {
            unsafe { windows_sys::Win32::Foundation::CloseHandle(timer) };
            return None;
        }
        Some(Self { timer, stop_event })
    }

    fn wait_for(&self, duration: std::time::Duration) {
        use windows_sys::Win32::System::Threading::{
            INFINITE, SetWaitableTimer, WaitForMultipleObjects,
        };
        let ticks = duration.as_nanos().div_ceil(100).clamp(1, i64::MAX as u128) as i64;
        let due = -ticks;
        let armed = unsafe { SetWaitableTimer(self.timer, &due, 0, None, std::ptr::null(), 0) };
        if armed == 0 {
            std::thread::park_timeout(duration);
            return;
        }
        let handles = [self.stop_event, self.timer];
        unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, INFINITE) };
    }
}

#[cfg(windows)]
impl Drop for WinClockSleeper {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.stop_event);
            windows_sys::Win32::Foundation::CloseHandle(self.timer);
        }
    }
}

#[cfg(windows)]
struct StopSignal(windows_sys::Win32::Foundation::HANDLE);

#[cfg(windows)]
unsafe impl Send for StopSignal {}

#[cfg(windows)]
impl StopSignal {
    fn from_sleeper(sleeper: &WinClockSleeper) -> Option<Self> {
        use windows_sys::Win32::Foundation::{DUPLICATE_SAME_ACCESS, DuplicateHandle};
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        let mut dup = std::ptr::null_mut();
        let proc = unsafe { GetCurrentProcess() };
        let ok = unsafe {
            DuplicateHandle(
                proc,
                sleeper.stop_event,
                proc,
                &mut dup,
                0,
                0,
                DUPLICATE_SAME_ACCESS,
            )
        };
        (ok != 0 && !dup.is_null()).then_some(Self(dup))
    }

    fn signal(&self) {
        unsafe {
            windows_sys::Win32::System::Threading::SetEvent(self.0);
        }
    }
}

#[cfg(windows)]
impl Drop for StopSignal {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

struct ClockThread {
    stop: Arc<AtomicBool>,
    #[cfg(windows)]
    signal: Option<StopSignal>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl ClockThread {
    fn start(
        mut playback: Playback,
        stats: Arc<Stats>,
        sample_rate: u32,
        block: usize,
        channels: usize,
    ) -> Result<Self, std::io::Error> {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        #[cfg(windows)]
        let sleeper = WinClockSleeper::new();
        #[cfg(windows)]
        let signal = sleeper.as_ref().and_then(StopSignal::from_sleeper);
        let period = std::time::Duration::from_secs_f64(block as f64 / f64::from(sample_rate));
        let handle = std::thread::Builder::new()
            .name("astral-clock".into())
            .spawn(move || {
                // Allocate once before entering the audio render loop.
                let mut buffer = vec![0_f32; block * channels];
                let mut next = std::time::Instant::now() + period;
                while !flag.load(Acquire) {
                    playback.render(&mut buffer, &stats);
                    let now = std::time::Instant::now();
                    if next > now {
                        let remaining = next - now;
                        #[cfg(windows)]
                        if let Some(ref s) = sleeper {
                            s.wait_for(remaining);
                        } else {
                            std::thread::park_timeout(remaining);
                        }
                        #[cfg(not(windows))]
                        std::thread::park_timeout(remaining);
                    } else if now - next > period * 4 {
                        // Resync after sleep/stall instead of bursting catch-up blocks.
                        next = now;
                    }
                    next += period;
                }
            })?;
        Ok(Self {
            stop,
            #[cfg(windows)]
            signal,
            handle: Some(handle),
        })
    }

    fn shutdown(&mut self) {
        self.stop.store(true, Release);
        #[cfg(windows)]
        if let Some(ref signal) = self.signal {
            signal.signal();
        }
        if let Some(handle) = self.handle.take() {
            handle.thread().unpark();
            let _ = handle.join();
        }
    }

    fn stop(mut self) {
        self.shutdown();
    }
}

impl Drop for ClockThread {
    fn drop(&mut self) {
        self.shutdown();
    }
}

enum OutputDriver {
    Stream(cpal::Stream),
    Timer(ClockThread),
}

pub struct LiveStream {
    pub backend: AudioBackend,
    pub asio_device: Option<String>,
    #[cfg(feature = "asio")]
    asio_watch: Option<asio::AsioWatch>,
    cables: cables::PoolControl,
    cues: crate::cues::CueControl,
    output: OutputDriver,
    inputs: Vec<cpal::Stream>,
    sinks: Vec<cpal::Stream>,
    pub control: MixerControl,
    pub input_sample_rate: u32,
    /// Playback and mixer rate.
    pub sample_rate: u32,
    /// Active mixer block size in frames.
    pub block_size: u32,
    pub buffer: BufferSize,
    pub capacity: usize,
    /// Input strip indices whose requested device could not be opened.
    pub missing_inputs: Vec<usize>,
    /// Group bus indices whose requested device could not be opened.
    pub missing_groups: Vec<usize>,
    /// Output bus indices whose device is missing or failed while running.
    pub missing_outputs: Vec<usize>,
    stats: Arc<Stats>,
    scale: f64,
    errors: Vec<Consumer<cpal::StreamError>>,
    /// Secondary device errors with the buses they feed; emptied once reported.
    sink_errors: Vec<(Vec<usize>, Consumer<cpal::StreamError>)>,
}

fn with_fallback<T>(
    preferred: u32,
    mut build: impl FnMut(BufferSize) -> Result<T, LiveError>,
) -> Result<T, LiveError> {
    match build(BufferSize::Fixed(preferred)) {
        Err(LiveError::Build(_) | LiveError::Play(_)) => build(BufferSize::Default),
        result => result,
    }
}

impl LiveStream {
    pub fn start(preferred: u32, plugins: impl Fn() -> Vec<FxSlot>) -> Result<Self, LiveError> {
        Self::start_with_graph(preferred, |sample_rate, block| {
            let (mut control, graph) = MixerGraph::new(
                vec![FxChain::new(plugins(), sample_rate, block)?],
                vec![FxChain::new(vec![], sample_rate, block)?],
            )?;
            control.route(vec![Route::new(0, 0)])?;

            Ok((control, graph))
        })
    }
    /// Build the mixer on the control thread at the negotiated playback rate.
    pub fn start_with_graph(
        preferred: u32,
        build: impl FnMut(u32, usize) -> Result<(MixerControl, MixerGraph), LiveError>,
    ) -> Result<Self, LiveError> {
        let stream = Self::start_with_inputs(preferred, vec![InputSource::Default], build)?;
        if !stream.missing_inputs.is_empty() {
            let _ = stream.stop();
            return Err(LiveError::Missing("input"));
        }
        Ok(stream)
    }

    /// Build the mixer with per-strip input bindings. Missing devices feed silence
    /// and are reported in `missing_inputs` rather than failing the stream.
    pub fn start_with_inputs(
        preferred: u32,
        sources: Vec<InputSource>,
        build: impl FnMut(u32, usize) -> Result<(MixerControl, MixerGraph), LiveError>,
    ) -> Result<Self, LiveError> {
        Self::start_with_groups(preferred, sources, vec![], build)
    }

    /// Build the mixer with per-input and per-group hardware input bindings.
    /// Physical devices shared across strips and buses reuse a single capture stream.
    pub fn start_with_groups(
        preferred: u32,
        sources: Vec<InputSource>,
        group_sources: Vec<InputSource>,
        build: impl FnMut(u32, usize) -> Result<(MixerControl, MixerGraph), LiveError>,
    ) -> Result<Self, LiveError> {
        Self::start_with_outputs(
            preferred,
            sources,
            group_sources,
            vec![OutputSource::Default],
            build,
        )
    }

    /// Build the mixer with input and per-output-bus device bindings. The first
    /// available output device drives the mixer clock; other devices are fed
    /// through resampling rings. Missing devices are reported, never fatal.
    pub fn start_with_outputs(
        preferred: u32,
        sources: Vec<InputSource>,
        group_sources: Vec<InputSource>,
        output_sources: Vec<OutputSource>,
        build: impl FnMut(u32, usize) -> Result<(MixerControl, MixerGraph), LiveError>,
    ) -> Result<Self, LiveError> {
        Self::start_with_cables(
            preferred,
            sources,
            group_sources,
            output_sources,
            CableRoutes::default(),
            build,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn start_with_backend(
        preferred: u32,
        backend: AudioBackend,
        asio_device: Option<&str>,
        sources: Vec<InputSource>,
        group_sources: Vec<InputSource>,
        output_sources: Vec<OutputSource>,
        routes: CableRoutes,
        build: impl FnMut(u32, usize) -> Result<(MixerControl, MixerGraph), LiveError>,
    ) -> Result<Self, LiveError> {
        if !(1..=65536).contains(&preferred) {
            return Err(LiveError::Buffer);
        }
        match backend {
            AudioBackend::Wasapi => Self::start_with_cables(
                preferred,
                sources,
                group_sources,
                output_sources,
                routes,
                build,
            ),
            AudioBackend::Asio => {
                #[cfg(feature = "asio")]
                {
                    asio::start(
                        preferred,
                        asio_device,
                        sources,
                        group_sources,
                        output_sources,
                        routes,
                        build,
                    )
                }
                #[cfg(not(feature = "asio"))]
                {
                    let _ = asio_device;
                    Err(LiveError::AsioUnsupported)
                }
            }
        }
    }

    pub fn start_with_cables(
        preferred: u32,
        sources: Vec<InputSource>,
        group_sources: Vec<InputSource>,
        output_sources: Vec<OutputSource>,
        routes: CableRoutes,
        mut build: impl FnMut(u32, usize) -> Result<(MixerControl, MixerGraph), LiveError>,
    ) -> Result<Self, LiveError> {
        if !(1..=65536).contains(&preferred) {
            return Err(LiveError::Buffer);
        }
        let host = cpal::default_host();
        let default_output = host.default_output_device();
        let default_output_name = default_output.as_ref().and_then(|d| d.name().ok());
        let plan = plan_outputs(&output_sources, default_output_name.as_deref());
        let devices: Vec<Option<(cpal::Device, StreamConfig)>> = plan
            .devices
            .iter()
            .map(|name| {
                let device = crate::find_output_device(name).or_else(|| {
                    (default_output_name.as_deref() == Some(name.as_str()))
                        .then(|| default_output.clone())
                        .flatten()
                })?;
                let config = device
                    .supported_output_configs()
                    .ok()
                    .and_then(configuration)?;
                Some((device, config))
            })
            .collect();
        let needs_48k = routes != CableRoutes::default();
        let device_rates: Vec<Option<u32>> = devices
            .iter()
            .map(|entry| entry.as_ref().map(|(_, config)| config.sample_rate.0))
            .collect();
        let default_clock = default_output.as_ref().and_then(|device| {
            let config = configuration(device.supported_output_configs().ok()?)?;
            Some((device.clone(), config))
        });
        let default_output_rate = default_clock
            .as_ref()
            .map(|(_, config)| config.sample_rate.0);
        let need_virtual_probe = needs_48k
            && !device_rates.contains(&Some(crate::shm::v2::SAMPLE_RATE))
            && default_output_rate != Some(crate::shm::v2::SAMPLE_RATE);
        let virtual_clock = if need_virtual_probe {
            host.output_devices().ok().and_then(|mut list| {
                list.find_map(|device| {
                    if !device
                        .name()
                        .is_ok_and(|n| n.contains("AstralAudio Virtual Audio Device"))
                    {
                        return None;
                    }
                    let config = configuration(device.supported_output_configs().ok()?)?;
                    (config.sample_rate.0 == crate::shm::v2::SAMPLE_RATE)
                        .then_some((device, config))
                })
            })
        } else {
            None
        };
        let clock_choice = select_clock(
            &device_rates,
            default_output_rate,
            virtual_clock.is_some(),
            needs_48k,
        );
        let timer_config = |rate| StreamConfig {
            channels: 2,
            sample_rate: cpal::SampleRate(rate),
            buffer_size: BufferSize::Fixed(preferred),
        };
        let (primary, clock_device, mut oc) = match clock_choice {
            ClockChoice::Bound(p) => {
                if let Some((device, config)) = devices[p].clone() {
                    (Some(p), Some(device), config)
                } else {
                    (None, None, timer_config(crate::shm::v2::SAMPLE_RATE))
                }
            }
            ClockChoice::Default => {
                if let Some((device, config)) = default_clock {
                    (None, Some(device), config)
                } else {
                    (None, None, timer_config(crate::shm::v2::SAMPLE_RATE))
                }
            }
            ClockChoice::VirtualDevice => {
                if let Some((device, config)) = virtual_clock {
                    (None, Some(device), config)
                } else {
                    (None, None, timer_config(crate::shm::v2::SAMPLE_RATE))
                }
            }
            // No compatible 48 kHz endpoint (or no physical output): run the
            // mixer on a monotonic timer and resample all physical endpoints.
            ClockChoice::Timer(rate) => (None, None, timer_config(rate)),
        };
        let sample_rate = oc.sample_rate.0;
        let block = preferred as usize;
        let scale = diagnostics::calibrate();
        let mut build_stream = |buffer: BufferSize| -> Result<Self, LiveError> {
            oc.buffer_size = buffer;
            let (control, graph) = build(sample_rate, block)?;
            let stats = Arc::new(Stats::default());
            let mut input_streams = Vec::new();
            let mut captures = Vec::new();
            let mut feeds = Vec::with_capacity(sources.len() + group_sources.len());
            let mut missing_inputs = Vec::new();
            let mut missing_groups = Vec::new();
            let mut errors = Vec::new();
            let mut opened: Vec<(String, usize)> = Vec::new();
            let mut first_input_rate = 0u32;
            let mut first_capacity = 0usize;
            let default_name = host.default_input_device().and_then(|d| d.name().ok());

            let bindings = sources
                .iter()
                .enumerate()
                .map(|(i, s)| (FeedTarget::Input(i), s))
                .chain(
                    group_sources
                        .iter()
                        .enumerate()
                        .map(|(i, s)| (FeedTarget::Group(i), s)),
                );

            for (target, source) in bindings {
                let mark_missing = |mi: &mut Vec<usize>, mg: &mut Vec<usize>| match target {
                    FeedTarget::Input(i) => mi.push(i),
                    FeedTarget::Group(i) => mg.push(i),
                };
                let target_name = match source {
                    InputSource::None => {
                        feeds.push(StripFeed {
                            target,
                            capture: None,
                        });
                        continue;
                    }
                    InputSource::Default => default_name.as_deref(),
                    InputSource::Device(name) => Some(name.as_str()),
                };
                let Some(name) = target_name else {
                    mark_missing(&mut missing_inputs, &mut missing_groups);
                    feeds.push(StripFeed {
                        target,
                        capture: None,
                    });
                    continue;
                };
                if let Some(&(_, cap_idx)) = opened.iter().find(|(n, _)| n == name) {
                    feeds.push(StripFeed {
                        target,
                        capture: Some(cap_idx),
                    });
                    continue;
                }
                let device = match source {
                    InputSource::Default => host.default_input_device(),
                    InputSource::Device(n) => crate::find_input_device(n),
                    InputSource::None => None,
                };
                let Some(device) = device else {
                    mark_missing(&mut missing_inputs, &mut missing_groups);
                    feeds.push(StripFeed {
                        target,
                        capture: None,
                    });
                    continue;
                };
                let Some(ic) = device
                    .supported_input_configs()
                    .ok()
                    .and_then(configuration)
                else {
                    mark_missing(&mut missing_inputs, &mut missing_groups);
                    feeds.push(StripFeed {
                        target,
                        capture: None,
                    });
                    continue;
                };
                let input_rate = ic.sample_rate.0;
                // Ring capacity is in capture frames, including when downsampling.
                let period =
                    (u64::from(preferred) * u64::from(input_rate)).div_ceil(u64::from(sample_rate));
                let eight_periods = block.max(period as usize) * 8;
                let open_for = |buf: BufferSize| -> Result<_, LiveError> {
                    let mut cfg = ic.clone();
                    cfg.buffer_size = buf;
                    let capacity = eight_periods.max(match buf {
                        BufferSize::Fixed(_) => 2048,
                        BufferSize::Default => 8192,
                    });
                    let (mut tx, rx) = RingBuffer::new(capacity);
                    // Start at the controller midpoint with headroom in both directions.
                    for _ in 0..capacity / 2 {
                        let _ = tx.push([0.; 2]);
                    }
                    let (mut ie, input_errors) = RingBuffer::new(8);
                    let channels = usize::from(cfg.channels);
                    let capture_stats = Arc::clone(&stats);
                    let stream = device.build_input_stream(
                        &cfg,
                        move |data: &[f32], _| capture(data, channels, &mut tx, &capture_stats),
                        move |err| {
                            let _ = ie.push(err);
                        },
                        None,
                    )?;
                    stream.play()?;
                    Ok((stream, rx, input_errors, capacity))
                };
                let Ok(converter) = StereoResampler::new(input_rate, sample_rate) else {
                    mark_missing(&mut missing_inputs, &mut missing_groups);
                    feeds.push(StripFeed {
                        target,
                        capture: None,
                    });
                    continue;
                };
                let (stream, rx, input_errors, capacity) = match open_for(buffer) {
                    Ok(ok) => ok,
                    Err(_) if !matches!(buffer, BufferSize::Default) => {
                        match open_for(BufferSize::Default) {
                            Ok(ok) => ok,
                            Err(_) => {
                                mark_missing(&mut missing_inputs, &mut missing_groups);
                                feeds.push(StripFeed {
                                    target,
                                    capture: None,
                                });
                                continue;
                            }
                        }
                    }
                    Err(_) => {
                        mark_missing(&mut missing_inputs, &mut missing_groups);
                        feeds.push(StripFeed {
                            target,
                            capture: None,
                        });
                        continue;
                    }
                };
                if first_input_rate == 0 {
                    first_input_rate = input_rate;
                    first_capacity = capacity;
                }
                let cap_idx = captures.len();
                captures.push(CaptureSlot {
                    rx,
                    converter,
                    scratch: vec![[0.; 2]; block],
                });
                errors.push(input_errors);
                input_streams.push(stream);
                opened.push((name.to_owned(), cap_idx));
                feeds.push(StripFeed {
                    target,
                    capture: Some(cap_idx),
                });
            }

            let mut missing_outputs = plan.missing.clone();
            let mut outputs = Vec::new();
            let mut sinks = Vec::new();
            let mut sink_streams = Vec::new();
            let mut sink_errors = Vec::new();
            for (index, entry) in devices.iter().enumerate() {
                let buses: Vec<usize> = plan
                    .targets
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| **t == Some(index))
                    .map(|(bus, _)| bus)
                    .collect();
                if Some(index) == primary {
                    outputs = buses;
                    continue;
                }
                let Some((device, config)) = entry else {
                    missing_outputs.extend(buses);
                    continue;
                };
                match open_sink(device, config, buffer, preferred, sample_rate, block) {
                    Ok((stream, tx, sink_rx)) => {
                        sinks.push(OutputSink {
                            buses: buses.clone(),
                            tx,
                            scratch: vec![[0.; 2]; block],
                        });
                        sink_streams.push(stream);
                        sink_errors.push((buses, sink_rx));
                    }
                    Err(_) => missing_outputs.extend(buses),
                }
            }
            missing_outputs.sort_unstable();

            let playback_stats = Arc::clone(&stats);
            let (mut cables, pool) = cables::pool(block);
            cables.publish(routes, sample_rate)?;
            let (cue_ctrl, cue_player) = crate::cues::pair(sample_rate)?;
            let mut playback = Playback {
                cables: pool,
                cues: cue_player,
                cue_scratch: vec![[0.; 2]; block],
                virtual_asio: VirtualAsioBridge::try_open(sample_rate, block),
                captures,
                feeds,
                graph,
                outputs,
                sinks,
                channels: usize::from(oc.channels),
                block,
            };
            let output_driver = if let Some(ref output) = clock_device {
                // WASAPI stops its stream on the first backend error. Transfer the
                // owned error to the control thread separately from audio frames.
                let (mut oe, output_errors) = RingBuffer::new(8);
                errors.push(output_errors);
                let stream = output.build_output_stream(
                    &oc,
                    move |data: &mut [f32], _| playback.render(data, &playback_stats),
                    move |err| {
                        let _ = oe.push(err);
                    },
                    None,
                )?;
                stream.play()?;
                OutputDriver::Stream(stream)
            } else {
                OutputDriver::Timer(ClockThread::start(
                    playback,
                    playback_stats,
                    sample_rate,
                    block,
                    usize::from(oc.channels),
                )?)
            };
            Ok(Self {
                backend: AudioBackend::Wasapi,
                asio_device: None,
                #[cfg(feature = "asio")]
                asio_watch: None,
                cables,
                cues: cue_ctrl,
                inputs: input_streams,
                output: output_driver,
                sinks: sink_streams,
                control,
                input_sample_rate: if first_input_rate == 0 {
                    sample_rate
                } else {
                    first_input_rate
                },
                sample_rate,
                block_size: match oc.buffer_size {
                    BufferSize::Fixed(n) => n,
                    BufferSize::Default => preferred,
                },
                buffer: oc.buffer_size,
                capacity: first_capacity,
                missing_inputs,
                missing_groups,
                missing_outputs,
                stats,
                scale,
                errors,
                sink_errors,
            })
        };
        if clock_device.is_some() {
            with_fallback(preferred, build_stream)
        } else {
            build_stream(BufferSize::Fixed(preferred))
        }
    }

    /// Stop all devices and release callback state before returning.
    pub fn stop(self) -> Result<(), cpal::PauseStreamError> {
        let mut result = match self.output {
            OutputDriver::Stream(stream) => stream.pause(),
            OutputDriver::Timer(clock) => {
                clock.stop();
                Ok(())
            }
        };
        for stream in self.inputs.iter().chain(&self.sinks) {
            result = result.and(stream.pause());
        }
        result
    }

    /// Poll secondary output devices on the control thread. Returns output bus
    /// indices that failed since the last call; their feeds are already silent.
    pub fn take_failed_outputs(&mut self) -> Vec<usize> {
        let mut failed = Vec::new();
        for (buses, errors) in &mut self.sink_errors {
            if buses.is_empty() || errors.pop().is_err() {
                continue;
            }
            failed.append(buses);
        }
        self.missing_outputs.extend_from_slice(&failed);
        failed
    }

    /// Configure local monitor cue playback (enabled flag + gain in dB).
    pub fn set_cue_config(&self, enabled: bool, volume_db: f32) {
        self.cues.set_config(enabled, volume_db);
    }

    /// Reclaim finished cue buffers on the control thread.
    pub fn service_cues(&mut self) {
        self.cues.service();
    }

    /// Trigger a pre-decoded 48 kHz stereo cue on the local monitor output only.
    pub fn trigger_cue(&mut self, clip: crate::cues::CueClip) -> Result<(), crate::cues::CueError> {
        self.cues.trigger(clip)
    }

    /// Poll whether the active backend requires a full stream restart (e.g. ASIO rate/buffer change).
    pub fn take_restart_needed(&mut self) -> Option<String> {
        #[cfg(feature = "asio")]
        if let Some(ref watch) = self.asio_watch {
            return watch.poll_restart();
        }
        None
    }

    pub fn diagnostics(&mut self) -> Result<Diagnostics, cpal::StreamError> {
        self.control.service();
        self.cues.service();
        for errors in &mut self.errors {
            if let Ok(error) = errors.pop() {
                return Err(error);
            }
        }
        Ok(self.stats.read(self.scale))
    }
}

#[cfg(test)]
mod tests;
