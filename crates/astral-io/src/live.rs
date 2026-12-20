//! Default-device monitoring. Capture and playback may use independent clocks.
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
    rx: Consumer<Frame>,
    converter: StereoResampler,
    graph: MixerGraph,
    channels: usize,
    block: usize,
}

impl Playback {
    fn render(&mut self, data: &mut [f32], stats: &Stats) {
        let start = counter();
        data.fill(0.);
        let mut underrun = false;
        self.converter
            .update_fill(self.rx.slots(), self.rx.buffer().capacity());
        // Backends may deliver larger blocks than the requested period.
        for chunk in data.chunks_mut(self.block * self.channels) {
            let n = chunk.len() / self.channels;
            let Some((left, right)) = self.graph.input(0) else {
                break;
            };
            for (l, r) in left.iter_mut().zip(right).take(n) {
                let [a, b] = self
                    .converter
                    .next_frame(|| {
                        Some(self.rx.pop().unwrap_or_else(|_| {
                            underrun = true;
                            [0.; 2]
                        }))
                    })
                    .unwrap_or_default();
                *l = a;
                *r = b;
            }
            // The default capture device feeds only strip zero. Other inputs may
            // receive sends and must not recirculate the previous block.
            let mut strip = 1;
            while let Some((left, right)) = self.graph.input(strip) {
                left.fill(0.);
                right.fill(0.);
                strip += 1;
            }
            if self.graph.process(n).is_err() {
                break;
            }
            let Some((left, right)) = self.graph.output(0) else {
                break;
            };
            for ((frame, l), r) in chunk.chunks_exact_mut(self.channels).zip(left).zip(right) {
                if self.channels == 1 {
                    frame[0] = (l + r) * 0.5;
                } else {
                    frame[0] = *l;
                    frame[1] = *r;
                }
            }
        }
        if underrun {
            stats.underruns.fetch_add(1, Relaxed);
        }
        stats.fill.store(self.rx.slots(), Relaxed);
        stats
            .drift_ppm
            .store(self.converter.drift_ppm().round() as i32, Relaxed);
        stats.output.record(start);
    }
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
    output: cpal::Stream,
    input: cpal::Stream,
    pub control: MixerControl,
    pub input_sample_rate: u32,
    /// Playback and mixer rate.
    pub sample_rate: u32,
    pub buffer: BufferSize,
    pub capacity: usize,
    stats: Arc<Stats>,
    scale: f64,
    errors: [Consumer<cpal::StreamError>; 2],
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
        mut build: impl FnMut(u32, usize) -> Result<(MixerControl, MixerGraph), LiveError>,
    ) -> Result<Self, LiveError> {
        if !(1..=65536).contains(&preferred) {
            return Err(LiveError::Buffer);
        }
        let host = cpal::default_host();
        let input = host
            .default_input_device()
            .ok_or(LiveError::Missing("input"))?;
        let output = host
            .default_output_device()
            .ok_or(LiveError::Missing("output"))?;
        let mut ic =
            configuration(input.supported_input_configs()?).ok_or(LiveError::NoFormat("input"))?;
        let mut oc = configuration(output.supported_output_configs()?)
            .ok_or(LiveError::NoFormat("output"))?;
        let input_sample_rate = ic.sample_rate.0;
        let sample_rate = oc.sample_rate.0;
        let block = preferred as usize;
        // Ring capacity is in capture frames, including when downsampling.
        let period =
            (u64::from(preferred) * u64::from(input_sample_rate)).div_ceil(u64::from(sample_rate));
        let eight_periods = block.max(period as usize) * 8;
        let scale = diagnostics::calibrate();
        with_fallback(preferred, |buffer| {
            // Unknown backend periods need extra headroom. Avoid that latency
            // when the device accepts a small fixed period.
            let capacity = eight_periods.max(match buffer {
                BufferSize::Fixed(_) => 2048,
                BufferSize::Default => 8192,
            });
            ic.buffer_size = buffer;
            oc.buffer_size = buffer;
            let (control, graph) = build(sample_rate, block)?;
            let stats = Arc::new(Stats::default());
            let (mut tx, rx) = RingBuffer::new(capacity);
            // Start at the controller midpoint with headroom in both directions.
            for _ in 0..capacity / 2 {
                let _ = tx.push([0.; 2]);
            }
            // WASAPI stops its stream on the first backend error. Transfer the
            // owned error to the control thread separately from audio frames.
            let (mut ie, input_errors) = RingBuffer::new(8);
            let (mut oe, output_errors) = RingBuffer::new(8);
            let channels = usize::from(ic.channels);
            let capture_stats = Arc::clone(&stats);
            let playback_stats = Arc::clone(&stats);
            let mut playback = Playback {
                rx,
                converter: StereoResampler::new(input_sample_rate, sample_rate)?,
                graph,
                channels: usize::from(oc.channels),
                block,
            };
            let input_stream = input.build_input_stream(
                &ic,
                move |data: &[f32], _| capture(data, channels, &mut tx, &capture_stats),
                move |err| {
                    let _ = ie.push(err);
                },
                None,
            )?;
            let output_stream = output.build_output_stream(
                &oc,
                move |data: &mut [f32], _| playback.render(data, &playback_stats),
                move |err| {
                    let _ = oe.push(err);
                },
                None,
            )?;
            input_stream.play()?;
            output_stream.play()?;
            Ok(Self {
                input: input_stream,
                output: output_stream,
                control,
                input_sample_rate,
                sample_rate,
                buffer: ic.buffer_size,
                capacity,
                stats,
                scale,
                errors: [input_errors, output_errors],
            })
        })
    }

    /// Stop both devices and release callback state before returning.
    pub fn stop(self) -> Result<(), cpal::PauseStreamError> {
        let output = self.output.pause();
        let input = self.input.pause();
        output.and(input)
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
