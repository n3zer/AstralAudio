//! Post-FX sends between inputs, groups and outputs. Construct and retire all graph storage off-thread.
use crate::{ChainError, ChainPublisher, DelayLine, FxChain, swap::Handoff};
use rtrb::{Consumer, Producer};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed},
};
use thiserror::Error;

pub struct Fader {
    gain: AtomicU32,
    mute: AtomicBool,
}

impl Default for Fader {
    fn default() -> Self {
        Self {
            gain: AtomicU32::new(1f32.to_bits()),
            mute: AtomicBool::new(false),
        }
    }
}

// Controls and meter values are independent scalars, not publication barriers.
impl Fader {
    pub fn set_gain(&self, gain: f32) {
        if gain.is_finite() {
            self.gain.store(gain.to_bits(), Relaxed);
        }
    }
    pub fn set_mute(&self, mute: bool) {
        self.mute.store(mute, Relaxed);
    }
    fn level(&self) -> f32 {
        if self.mute.load(Relaxed) {
            0.
        } else {
            f32::from_bits(self.gain.load(Relaxed))
        }
    }
}

#[derive(Default)]
struct Meter {
    peak_l: AtomicU32,
    peak_r: AtomicU32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ChannelMode {
    #[default]
    Stereo = 0,
    Left = 1,
    Right = 2,
    Mono = 3,
}

impl ChannelMode {
    fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Left,
            2 => Self::Right,
            3 => Self::Mono,
            _ => Self::Stereo,
        }
    }
}

/// Peak ceiling for the output safety limiter (-0.3 dBFS).
pub const SAFETY_CEILING: f32 = 0.966_050_8;
const SAFETY_KNEE: f32 = SAFETY_CEILING * 0.85;
const SAFETY_HEADROOM: f32 = SAFETY_CEILING - SAFETY_KNEE;

/// Zero non-finite values and smoothly limit peaks to at or below -0.3 dBFS.
#[inline]
pub fn safety_limit(sample: f32) -> f32 {
    if !sample.is_finite() {
        return 0.0;
    }
    let abs = sample.abs();
    if abs <= SAFETY_KNEE {
        return sample;
    }
    let limited = SAFETY_KNEE + SAFETY_HEADROOM * ((abs - SAFETY_KNEE) / SAFETY_HEADROOM).tanh();
    limited.copysign(sample)
}

#[inline]
fn pan_gains(pan: f32) -> (f32, f32) {
    let p = if pan.is_finite() {
        pan.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let left = if p > 0.0 { (1.0 - p).sqrt() } else { 1.0 };
    let right = if p < 0.0 { (1.0 + p).sqrt() } else { 1.0 };
    (left, right)
}

pub struct NodeControl {
    pub fx: MixerFxControl,
    pub fader: Arc<Fader>,
    mode: Arc<AtomicU8>,
    solo: Arc<AtomicBool>,
    fx_bypass: Arc<AtomicBool>,
    pan: Arc<AtomicU32>,
    meter: Arc<Meter>,
}

impl NodeControl {
    /// Post-fader magnitudes from the latest block.
    pub fn peaks(&self) -> (f32, f32) {
        (
            f32::from_bits(self.meter.peak_l.load(Relaxed)),
            f32::from_bits(self.meter.peak_r.load(Relaxed)),
        )
    }

    // Signal mode, solo, and pan are independent scalar controls, not publication barriers.
    pub fn set_mode(&self, mode: ChannelMode) {
        self.mode.store(mode as u8, Relaxed);
    }

    pub fn mode(&self) -> ChannelMode {
        ChannelMode::from_u8(self.mode.load(Relaxed))
    }

    pub fn set_solo(&self, solo: bool) {
        self.solo.store(solo, Relaxed);
    }

    pub fn is_solo(&self) -> bool {
        self.solo.load(Relaxed)
    }

    pub fn set_fx_bypass(&self, bypassed: bool) {
        self.fx_bypass.store(bypassed, Relaxed);
    }

    pub fn is_fx_bypassed(&self) -> bool {
        self.fx_bypass.load(Relaxed)
    }

    pub fn set_pan(&self, pan: f32) {
        if pan.is_finite() {
            self.pan.store(pan.clamp(-1.0, 1.0).to_bits(), Relaxed);
        }
    }

    pub fn pan(&self) -> f32 {
        f32::from_bits(self.pan.load(Relaxed)).clamp(-1.0, 1.0)
    }
}

mod plan;
pub use crate::delay::DEFAULT_MAX_PDC;
use plan::Plan;

/// Mixer edits are published by MixerControl::service together with their PDC.
pub struct MixerFxControl {
    publisher: ChainPublisher,
    slots: usize,
    latency: usize,
    staged: Option<Arc<FxChain>>,
    retired: Option<Arc<FxChain>>,
}

impl MixerFxControl {
    pub fn publisher(&self) -> ChainPublisher {
        self.publisher.clone()
    }

    pub fn flush(&mut self) {
        if let Some(next) = self.publisher.take() {
            self.staged = Some(next);
        }
    }

    pub fn collect_retired(&mut self) -> Option<Arc<FxChain>> {
        self.retired.take()
    }
}

pub struct ChannelStrip {
    left: Vec<f32>,
    right: Vec<f32>,
    fader: Arc<Fader>,
    mode: Arc<AtomicU8>,
    solo: Arc<AtomicBool>,
    fx_bypass: Arc<AtomicBool>,
    pan: Arc<AtomicU32>,
    meter: Arc<Meter>,
    seeded: bool,
    solo_pass: bool,
}

impl ChannelStrip {
    fn apply_mode(&mut self, n: usize) {
        match ChannelMode::from_u8(self.mode.load(Relaxed)) {
            ChannelMode::Stereo => {}
            ChannelMode::Left => self.right[..n].copy_from_slice(&self.left[..n]),
            ChannelMode::Right => self.left[..n].copy_from_slice(&self.right[..n]),
            ChannelMode::Mono => {
                for (l, r) in self.left[..n].iter_mut().zip(&mut self.right[..n]) {
                    let sum = (*l + *r) * 0.5;
                    *l = sum;
                    *r = sum;
                }
            }
        }
    }

    fn apply_fader(&mut self, n: usize, audible: bool, limit_output: bool) {
        let gain = if audible { self.fader.level() } else { 0. };
        let (pan_l, pan_r) = pan_gains(f32::from_bits(self.pan.load(Relaxed)));
        for (samples, meter, pan_gain) in [
            (&mut self.left, &self.meter.peak_l, pan_l),
            (&mut self.right, &self.meter.peak_r, pan_r),
        ] {
            let effective = gain * pan_gain;
            let mut peak = 0f32;
            for sample in &mut samples[..n] {
                let mut out = if effective == 0. {
                    0.
                } else {
                    *sample * effective
                };
                if limit_output {
                    out = safety_limit(out);
                }
                *sample = out;
                peak = peak.max(out.abs());
            }
            meter.store(peak.to_bits(), Relaxed);
        }
    }
}

type Node = ChannelStrip;
pub type OutputBus = ChannelStrip;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChannelId(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BusId {
    Group(usize),
    Output(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeId {
    Input(ChannelId),
    Bus(BusId),
}

impl From<ChannelId> for NodeId {
    fn from(id: ChannelId) -> Self {
        Self::Input(id)
    }
}
impl From<BusId> for NodeId {
    fn from(id: BusId) -> Self {
        Self::Bus(id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendTap {
    /// After inserts, before both channel gain and channel mute.
    PreFader,
    PostFader,
}

#[derive(Clone)]
pub struct Route {
    source: NodeId,
    destination: NodeId,
    pub tap: SendTap,
    pub send: Arc<Fader>,
}

impl Route {
    pub fn new(strip: usize, bus: usize) -> Self {
        Self::between(ChannelId(strip), BusId::Output(bus), SendTap::PostFader)
    }

    pub fn between(
        source: impl Into<NodeId>,
        destination: impl Into<NodeId>,
        tap: SendTap,
    ) -> Self {
        Self {
            source: source.into(),
            destination: destination.into(),
            tap,
            send: Arc::new(Fader::default()),
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RoutingError {
    #[error("route references a missing node, missing insert, or duplicate sidechain")]
    InvalidRoute,
    #[error("routing would create a feedback loop")]
    Cycle,
    #[error("previous routing change is still queued")]
    Busy,
}

#[derive(Clone, Copy)]
struct Layout {
    inputs: usize,
    groups: usize,
    outputs: usize,
    max_delay: usize,
    capacity: usize,
}

impl Layout {
    fn index(self, id: NodeId) -> Result<usize, RoutingError> {
        match id {
            NodeId::Input(ChannelId(i)) if i < self.inputs => Ok(i),
            NodeId::Bus(BusId::Group(i)) if i < self.groups => Ok(self.inputs + i),
            NodeId::Bus(BusId::Output(i)) if i < self.outputs => Ok(self.inputs + self.groups + i),
            _ => Err(RoutingError::InvalidRoute),
        }
    }
}

/// Post-fader key for one zero-based insert position. Does not mix into the main signal.
#[derive(Clone, Copy, Debug)]
pub struct SidechainRoute {
    pub source: NodeId,
    pub destination: NodeId,
    pub slot: usize,
}

pub struct MixerControl {
    sidechains: Vec<SidechainRoute>,
    pub strips: Box<[NodeControl]>,
    pub groups: Box<[NodeControl]>,
    pub buses: Box<[NodeControl]>,
    safety_limiter: Arc<AtomicBool>,
    pdc_latency: usize,
    ready: Producer<Plan>,
    retired: Consumer<Plan>,
    routes: Vec<Route>,
    layout: Layout,
}

impl MixerControl {
    pub fn set_safety_limiter(&self, enabled: bool) {
        self.safety_limiter.store(enabled, Relaxed);
    }

    pub fn safety_limiter(&self) -> bool {
        self.safety_limiter.load(Relaxed)
    }

    /// Longest cumulative plugin latency path across the active routing plan.
    pub fn pdc_latency_samples(&self) -> usize {
        self.pdc_latency
    }

    fn controls(&mut self) -> impl Iterator<Item = &mut NodeControl> {
        self.strips
            .iter_mut()
            .chain(&mut self.groups)
            .chain(&mut self.buses)
    }

    /// Submit a complete snapshot. Keep cloned send handles for live edits.
    pub fn route(&mut self, routes: Vec<Route>) -> Result<(), RoutingError> {
        self.route_with_sidechains(routes, self.sidechains.clone())
    }

    /// Replace sends and sidechains atomically. Keys follow slot positions across
    /// chain replacements and disconnect when their position disappears.
    pub fn route_with_sidechains(
        &mut self,
        routes: Vec<Route>,
        sidechains: Vec<SidechainRoute>,
    ) -> Result<(), RoutingError> {
        let plan = Plan::compile(
            self.layout,
            &routes,
            &sidechains,
            self.controls().map(|node| (node.fx.latency, node.fx.slots)),
        )?;
        let pdc_latency = plan.max_latency;
        self.ready.push(plan).map_err(|_| RoutingError::Busy)?;
        self.pdc_latency = pdc_latency;
        self.routes = routes;
        self.sidechains = sidechains;
        Ok(())
    }

    /// Run on the control thread every tick. Backpressure leaves FX edits staged.
    pub fn service(&mut self) {
        let mut old = self.retired.pop().ok();
        let mut changed = false;
        for (i, node) in self.controls().enumerate() {
            node.fx.retired = old
                .as_mut()
                .and_then(|plan| plan.chains.get_mut(i))
                .and_then(Option::take);
            node.fx.flush();
            changed |= node.fx.staged.is_some();
        }
        if !changed || self.ready.is_full() {
            return;
        }
        let configs: Vec<_> = self
            .controls()
            .map(|node| {
                node.fx
                    .staged
                    .as_ref()
                    .map_or((node.fx.latency, node.fx.slots), |fx| {
                        (fx.latency_samples(), fx.slots.len())
                    })
            })
            .collect();
        self.sidechains.retain(|route| {
            self.layout
                .index(route.destination)
                .is_ok_and(|i| route.slot < configs[i].1)
        });
        let Ok(mut plan) = Plan::compile(
            self.layout,
            &self.routes,
            &self.sidechains,
            configs.into_iter(),
        ) else {
            return;
        };
        for (node, slot) in self.controls().zip(&mut plan.chains) {
            *slot = node.fx.staged.take();
            if let Some(chain) = slot {
                node.fx.latency = chain.latency_samples();
                node.fx.slots = chain.slots.len();
            }
        }
        let pdc_latency = plan.max_latency;
        // Only this producer can fill the queue after the capacity check.
        let _ = self.ready.push(plan);
        self.pdc_latency = pdc_latency;
    }
}

pub struct MixerGraph {
    nodes: Vec<Node>,
    plans: Handoff<Plan>,
    safety_limiter: Arc<AtomicBool>,
    layout: Layout,
    capacity: usize,
    rendered: usize,
}

impl MixerGraph {
    pub fn new(
        strips: Vec<FxChain>,
        buses: Vec<FxChain>,
    ) -> Result<(MixerControl, Self), ChainError> {
        Self::with_groups(strips, vec![], buses, DEFAULT_MAX_PDC)
    }

    /// Prepare fixed node counts. The ceiling applies per incoming path in samples.
    pub fn with_groups(
        strips: Vec<FxChain>,
        groups: Vec<FxChain>,
        buses: Vec<FxChain>,
        max_delay: usize,
    ) -> Result<(MixerControl, Self), ChainError> {
        let first = strips
            .first()
            .or_else(|| groups.first())
            .or_else(|| buses.first())
            .ok_or(ChainError::InvalidConfig)?;
        let capacity = first.dry_left.len();
        let rate = first.sample_rate;
        let layout = Layout {
            inputs: strips.len(),
            groups: groups.len(),
            outputs: buses.len(),
            max_delay,
            capacity,
        };
        if buses.is_empty() {
            return Err(ChainError::Incompatible);
        }
        let mut nodes = Vec::new();
        let mut chains = Vec::new();
        let mut prepare = |chains_in: Vec<FxChain>| -> Result<Box<[NodeControl]>, ChainError> {
            chains_in
                .into_iter()
                .map(|chain| {
                    if chain.sample_rate != rate || chain.dry_left.len() != capacity {
                        return Err(ChainError::Incompatible);
                    }
                    let fader = Arc::new(Fader::default());
                    let mode = Arc::new(AtomicU8::new(ChannelMode::Stereo as u8));
                    let solo = Arc::new(AtomicBool::new(false));
                    let fx_bypass = Arc::new(AtomicBool::new(false));
                    let pan = Arc::new(AtomicU32::new(0f32.to_bits()));
                    let meter = Arc::new(Meter::default());
                    nodes.push(Node {
                        left: vec![0.; capacity],
                        right: vec![0.; capacity],
                        fader: Arc::clone(&fader),
                        mode: Arc::clone(&mode),
                        solo: Arc::clone(&solo),
                        fx_bypass: Arc::clone(&fx_bypass),
                        pan: Arc::clone(&pan),
                        meter: Arc::clone(&meter),
                        seeded: false,
                        solo_pass: false,
                    });
                    let fx = MixerFxControl {
                        slots: chain.slots.len(),
                        publisher: ChainPublisher::new((rate, capacity)),
                        latency: chain.latency_samples(),
                        staged: None,
                        retired: None,
                    };
                    chains.push(Some(Arc::new(chain)));
                    Ok(NodeControl {
                        fx,
                        fader,
                        mode,
                        solo,
                        fx_bypass,
                        pan,
                        meter,
                    })
                })
                .collect()
        };
        let strips = prepare(strips)?;
        let groups = prepare(groups)?;
        let buses = prepare(buses)?;
        let safety_limiter = Arc::new(AtomicBool::new(true));
        let initial_plan = Plan::initial(chains);
        let pdc_latency = initial_plan.max_latency;
        let (ready, retired, plans) = Handoff::new(initial_plan);
        Ok((
            MixerControl {
                strips,
                groups,
                buses,
                safety_limiter: Arc::clone(&safety_limiter),
                pdc_latency,
                ready,
                retired,
                routes: vec![],
                sidechains: vec![],
                layout,
            },
            Self {
                nodes,
                plans,
                safety_limiter,
                layout,
                capacity,
                rendered: 0,
            },
        ))
    }

    /// Fill the first n samples of every input before processing n frames.
    pub fn input(&mut self, strip: usize) -> Option<(&mut [f32], &mut [f32])> {
        let node = self.nodes[..self.layout.inputs].get_mut(strip)?;
        Some((&mut node.left, &mut node.right))
    }

    /// Fill the first n samples of a group bus with direct hardware input before
    /// `process()`. Upstream sends sum onto this buffer before signal mode and FX.
    pub fn group_input(&mut self, group: usize) -> Option<(&mut [f32], &mut [f32])> {
        let idx = self.layout.index(BusId::Group(group).into()).ok()?;
        let node = self.nodes.get_mut(idx)?;
        node.seeded = true;
        Some((&mut node.left, &mut node.right))
    }

    pub fn output(&self, bus: usize) -> Option<(&[f32], &[f32])> {
        self.bus_output(BusId::Output(bus))
    }

    /// Post-fader samples from the last successful block.
    pub fn bus_output(&self, bus: BusId) -> Option<(&[f32], &[f32])> {
        let node = self.nodes.get(self.layout.index(bus.into()).ok()?)?;
        Some((&node.left[..self.rendered], &node.right[..self.rendered]))
    }

    pub fn process(&mut self, n: usize) -> Result<(), ChainError> {
        self.rendered = 0;
        if n > self.capacity {
            return Err(ChainError::InvalidBlock);
        }
        self.plans.update_with(Plan::activate);
        for node in &mut self.nodes[self.layout.inputs..] {
            if !std::mem::take(&mut node.seeded) {
                node.left[..n].fill(0.);
                node.right[..n].fill(0.);
            }
        }
        self.plans.active.render(
            &mut self.nodes,
            n,
            self.layout,
            self.safety_limiter.load(Relaxed),
        )?;
        self.rendered = n;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
