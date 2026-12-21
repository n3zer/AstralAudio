//! Default-device monitoring. Capture and playback may use independent clocks.
mod cables;
pub use cables::{CableError, CableRoutes, cable_status};
mod diagnostics;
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
use std::sync::{Arc, atomic::Ordering::Relaxed};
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

struct Playback {
    cables: cables::PlaybackPool,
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
            // `chunk` starts zeroed, so buses sharing this device sum.
            for &bus in &self.outputs {
                let Some((left, right)) = self.graph.output(bus) else {
                    continue;
                };
                for ((frame, l), r) in chunk.chunks_exact_mut(self.channels).zip(left).zip(right) {
                    if self.channels == 1 {
                        frame[0] += (l + r) * 0.5;
                    } else {
                        frame[0] += *l;
                        frame[1] += *r;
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

pub struct LiveStream {
    cables: cables::PoolControl,
    output: cpal::Stream,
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
        let compatible = |config: &StreamConfig| {
            !needs_48k || config.sample_rate.0 == crate::shm::v2::SAMPLE_RATE
        };
        let primary = devices
            .iter()
            .position(|entry| entry.as_ref().is_some_and(|(_, config)| compatible(config)));
        let (output, mut oc) = match primary.and_then(|p| devices[p].clone()) {
            Some(found) => found,
            // A shared-mode hardware endpoint can be fixed at 44.1 kHz. Drive
            // the graph silently at the ABI rate and resample bound sinks below.
            None if needs_48k => {
                let clock = |device: cpal::Device| {
                    let config = configuration(device.supported_output_configs().ok()?)?;
                    compatible(&config).then_some((device, config))
                };
                default_output
                    .and_then(clock)
                    .or_else(|| {
                        host.output_devices()
                            .ok()?
                            .filter(|device| {
                                device
                                    .name()
                                    .is_ok_and(|n| n.contains("AstralAudio Virtual Audio Device"))
                            })
                            .find_map(clock)
                    })
                    .ok_or(CableError::Rate)?
            }
            // No bound device is usable: clock the mixer from the default device silently.
            None => {
                let device = default_output.ok_or(LiveError::Missing("output"))?;
                let config = configuration(device.supported_output_configs()?)
                    .ok_or(LiveError::NoFormat("output"))?;
                (device, config)
            }
        };
        let sample_rate = oc.sample_rate.0;
        let block = preferred as usize;
        let scale = diagnostics::calibrate();
        with_fallback(preferred, |buffer| {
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

            // WASAPI stops its stream on the first backend error. Transfer the
            // owned error to the control thread separately from audio frames.
            let (mut oe, output_errors) = RingBuffer::new(8);
            errors.push(output_errors);
            let playback_stats = Arc::clone(&stats);
            let (mut cables, pool) = cables::pool(block);
            cables.publish(routes, sample_rate)?;
            let mut playback = Playback {
                cables: pool,
                captures,
                feeds,
                graph,
                outputs,
                sinks,
                channels: usize::from(oc.channels),
                block,
            };
            let output_stream = output.build_output_stream(
                &oc,
                move |data: &mut [f32], _| playback.render(data, &playback_stats),
                move |err| {
                    let _ = oe.push(err);
                },
                None,
            )?;
            output_stream.play()?;
            Ok(Self {
                cables,
                inputs: input_streams,
                output: output_stream,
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
        })
    }

    /// Stop all devices and release callback state before returning.
    pub fn stop(self) -> Result<(), cpal::PauseStreamError> {
        let mut result = self.output.pause();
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

    pub fn diagnostics(&mut self) -> Result<Diagnostics, cpal::StreamError> {
        self.control.service();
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
