use super::{Consumer, LiveStream, MixerGraph, Producer, RingBuffer};
use crate::shm::v2::{self, CABLE_COUNT, CableId, Client, SAMPLE_RATE};
use astral_engine::mixer::{BusId, NodeId};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering::Relaxed},
};
use thiserror::Error;

// The device and mixer clocks can deliver their 10 ms periods out of phase.
// Leave two periods of headroom only at startup.
const PRIME_FRAMES: usize = SAMPLE_RATE as usize / 50;
static SILENCE: [f32; PRIME_FRAMES * 2] = [0.; PRIME_FRAMES * 2];

#[derive(Debug, Error)]
pub enum CableError {
    #[error("invalid cable index {0}")]
    Invalid(u8),
    #[error("cable {0} already has a capture owner")]
    Capture(u8),
    #[error("cable {0} already has a render input; use sends to share it")]
    Render(u8),
    #[error("virtual cables require a 48 kHz playback clock")]
    Rate,
    #[error("cable update queue full")]
    Full,
    #[error(transparent)]
    Driver(#[from] v2::ShmError),
}

pub struct CableStatus {
    pub enabled: bool,
    pub active_flags: u32,
    pub heartbeat: u32,
    pub xrun_count: u32,
}

pub fn cable_status() -> Result<[CableStatus; CABLE_COUNT], CableError> {
    Ok(v2::probe()?.slots.map(|s| CableStatus {
        enabled: s.command & v2::ENABLED != 0,
        active_flags: s.active_flags,
        heartbeat: s.heartbeat,
        xrun_count: s.xrun_count,
    }))
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
struct Binding {
    input: Option<usize>,
    capture: Option<BusId>,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct CableRoutes([Binding; CABLE_COUNT]);

impl CableRoutes {
    pub fn bind(&mut self, index: u8, node: NodeId, enabled: bool) -> Result<(), CableError> {
        let id = CableId::new(index).ok_or(CableError::Invalid(index))?;
        if !enabled {
            return Ok(());
        }
        let slot = &mut self.0[id.index()];
        match node {
            NodeId::Input(i) if slot.input.is_none() => slot.input = Some(i.0),
            NodeId::Bus(bus) if slot.capture.is_none() => slot.capture = Some(bus),
            NodeId::Input(_) => return Err(CableError::Render(index + 1)),
            NodeId::Bus(_) => return Err(CableError::Capture(index + 1)),
        }
        Ok(())
    }
}

pub(super) struct PoolControl {
    discarded: Arc<[AtomicU64; CABLE_COUNT]>,
    attach: Producer<Client>,
    attached: bool,
    updates: Producer<CableRoutes>,
    last: CableRoutes,
}

struct Capture {
    primed: bool,
    converter: super::StereoResampler,
}

impl Capture {
    fn new() -> Result<Self, super::InvalidRate> {
        Ok(Self {
            primed: false,
            converter: super::StereoResampler::new(SAMPLE_RATE, SAMPLE_RATE)?,
        })
    }

    fn write(
        &mut self,
        mut free: usize,
        source: Option<(&[f32], &[f32])>,
        n: usize,
        scratch: &mut [f32],
        discarded: &AtomicU64,
        mut publish: impl FnMut(&[f32]) -> usize,
    ) {
        if !self.primed {
            // The driver resets the ring before acknowledging a new generation.
            if free != v2::CAPACITY || publish(&SILENCE) != PRIME_FRAMES {
                return;
            }
            self.primed = true;
            free -= PRIME_FRAMES;
        }
        let count = self.resample(v2::CAPACITY - free, source, n, scratch);
        // These totals publish no audio or state. Count frames before clipping
        // the request, since the SHM ring only sees the accepted prefix.
        if count > free {
            discarded.fetch_add((count - free) as u64, Relaxed);
        }
        let requested = count.min(free);
        if let Some(buf) = scratch.get(..requested * 2) {
            let written = publish(buf);
            if written < requested {
                discarded.fetch_add((requested - written) as u64, Relaxed);
            }
        }
    }

    fn resample(
        &mut self,
        filled: usize,
        source: Option<(&[f32], &[f32])>,
        n: usize,
        scratch: &mut [f32],
    ) -> usize {
        // The converter smooths fill error per sample (250 ms EMA, ±1000 ppm).
        // Its midpoint is the target. High fill consumes more input per output.
        self.converter.update_fill(filled, 2 * PRIME_FRAMES);
        let (left, right) = source.unwrap_or_default();
        let mut input = left
            .iter()
            .zip(right)
            .map(|(&l, &r)| [l, r])
            .chain(std::iter::repeat([0.; 2]))
            .take(n);
        let mut count = 0;
        for frame in scratch.as_chunks_mut::<2>().0 {
            let Some(pair) = self.converter.next_frame(|| input.next()) else {
                break;
            };
            *frame = pair;
            count += 1;
        }
        count
    }
}

pub(super) struct PlaybackPool {
    discarded: Arc<[AtomicU64; CABLE_COUNT]>,
    capture: [Option<Capture>; CABLE_COUNT],
    attach: Consumer<Client>,
    client: Option<Client>,
    updates: Consumer<CableRoutes>,
    routes: CableRoutes,
    scratch: Vec<f32>,
}

pub(super) fn pool(block: usize) -> (PoolControl, PlaybackPool) {
    let (attach, rx) = RingBuffer::new(1);
    let (updates, plans) = RingBuffer::new(16);
    let discarded = Arc::new(Default::default());
    (
        PoolControl {
            discarded: Arc::clone(&discarded),
            attach,
            attached: false,
            updates,
            last: CableRoutes::default(),
        },
        PlaybackPool {
            discarded,
            capture: std::array::from_fn(|_| Capture::new().ok()),
            attach: rx,
            client: None,
            updates: plans,
            routes: CableRoutes::default(),
            // At the minimum step (0.999), allow one extra fractional crossing.
            scratch: vec![0.; (block + block.div_ceil(999) + 1) * 2],
        },
    )
}

impl LiveStream {
    /// Post-resampling capture frames discarded per cable since stream start.
    pub fn discarded_capture_frames(&self) -> [u64; CABLE_COUNT] {
        self.cables
            .discarded
            .each_ref()
            .map(|total| total.load(Relaxed))
    }

    pub fn route_cables(&mut self, routes: CableRoutes) -> Result<(), CableError> {
        self.cables.publish(routes, self.sample_rate)
    }
}

impl PoolControl {
    pub(super) fn publish(&mut self, routes: CableRoutes, rate: u32) -> Result<(), CableError> {
        if routes == self.last {
            return Ok(());
        }
        if rate != SAMPLE_RATE {
            return Err(CableError::Rate);
        }
        // Acquire the exclusive mapping only on first use, on the control thread.
        if !self.attached {
            self.attach
                .push(Client::open()?)
                .map_err(|_| CableError::Full)?;
            self.attached = true;
        }
        self.updates.push(routes).map_err(|_| CableError::Full)?;
        self.last = routes;
        Ok(())
    }
}

impl PlaybackPool {
    pub(super) fn read(&mut self, graph: &mut MixerGraph, n: usize) {
        // One transfer per stream lifetime. The mapping lives until stream teardown.
        if self.client.is_none() {
            self.client = self.attach.pop().ok();
        }
        let Some(client) = &mut self.client else {
            return;
        };
        for _ in 0..self.updates.slots() {
            let Ok(next) = self.updates.pop() else { break };
            for (i, (old, new)) in self.routes.0.iter().zip(next.0).enumerate() {
                if *old == new {
                    continue;
                }
                let Some(id) = CableId::new(i as u8) else {
                    continue;
                };
                // Reset queued samples when ownership changes, even for a duplex slot.
                client.set_enabled(id, false);
                self.capture[i] = Capture::new().ok();
                client.set_enabled(id, new != Binding::default());
            }
            self.routes = next;
        }
        let Some(buf) = self.scratch.get_mut(..n * 2) else {
            return;
        };
        for (i, slot) in self.routes.0.iter().enumerate() {
            if *slot == Binding::default() {
                continue;
            }
            let Some(id) = CableId::new(i as u8) else {
                continue;
            };
            // Drain unused render sides too so they cannot back up a duplex cable.
            client.read_render_frames(id, buf);
            if let Some((l, r)) = slot.input.and_then(|index| graph.input(index)) {
                for ((l, r), frame) in l.iter_mut().zip(r).zip(buf.as_chunks::<2>().0) {
                    *l = frame[0];
                    *r = frame[1];
                }
            }
        }
    }

    pub(super) fn write(&mut self, graph: &MixerGraph, n: usize) {
        let Some(client) = &mut self.client else {
            return;
        };
        for (i, slot) in self.routes.0.iter().enumerate() {
            if *slot == Binding::default() {
                continue;
            }
            let Some(id) = CableId::new(i as u8) else {
                continue;
            };
            let Some(state) = &mut self.capture[i] else {
                continue;
            };
            state.write(
                client.capture_free_frames(id),
                slot.capture.and_then(|bus| graph.bus_output(bus)),
                n,
                &mut self.scratch,
                &self.discarded[i],
                |buf| client.write_capture_frames(id, buf),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_minutes_of_capture_drift() -> Result<(), super::super::InvalidRate> {
        const BLOCK: usize = 256;
        let signal = [0.25; BLOCK];
        for ppm in [-200, -100, -50, 50, 100, 200] {
            let mut state = Capture::new()?;
            let mut scratch = [0.; (BLOCK + 2) * 2];
            let discarded = AtomicU64::new(0);
            let mut filled = 0;
            let mut primes = 0;
            let mut elapsed = 0_u64;
            let rate = (1_000_000 + ppm) as u64;
            for _ in 0..(180 * SAMPLE_RATE as usize / BLOCK) {
                state.write(
                    v2::CAPACITY - filled,
                    Some((&signal, &signal)),
                    BLOCK,
                    &mut scratch,
                    &discarded,
                    |buf| {
                        let frames = buf.len() / 2;
                        if frames == PRIME_FRAMES {
                            primes += 1;
                            assert_eq!(buf, SILENCE);
                        }
                        filled += frames;
                        frames
                    },
                );
                // Independent 1 ms driver ticks, with integer fractional carry.
                elapsed += BLOCK as u64 * 1_000_000;
                let consumed = elapsed / (48 * rate) * 48;
                elapsed %= 48 * rate;
                assert!(filled >= consumed as usize, "underrun at {ppm} ppm");
                filled -= consumed as usize;
                assert!((600..=1320).contains(&filled), "{ppm} ppm: {filled}");
            }
            assert_eq!(primes, 1);
            assert_eq!(discarded.load(Relaxed), 0);
            assert!((state.converter.drift_ppm() - f64::from(ppm)).abs() < 10.);
        }
        Ok(())
    }

    #[test]
    fn stereo_phase_and_impulse_isolation() -> Result<(), super::super::InvalidRate> {
        let mut state = Capture::new()?;
        let signal: [f32; 256] = std::array::from_fn(|i| (i as f32 * 0.1).sin());
        let mut scratch = [0.; 516];
        for _ in 0..64 {
            let n = state.resample(0, Some((&signal, &signal)), 256, &mut scratch);
            assert!(
                scratch[..n * 2]
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .all(|p| p[0] == p[1])
            );
        }
        let mut left = [0.; 256];
        let mut right = [0.; 256];
        left[32] = 1.;
        right[192] = 1.;
        let n = state.resample(0, Some((&left, &right)), 256, &mut scratch);
        let mut peaks = [0_f32; 2];
        for (i, pair) in scratch[..n * 2]
            .as_chunks::<2>()
            .0
            .iter()
            .enumerate()
            .skip(6)
        {
            for (ch, expected) in [34, 194].into_iter().enumerate() {
                if i.abs_diff(expected) > 3 {
                    assert_eq!(pair[ch], 0.);
                }
                peaks[ch] = peaks[ch].max(pair[ch]);
            }
        }
        assert!(peaks.iter().all(|&peak| peak > 0.4));
        Ok(())
    }

    #[test]
    fn empty_after_startup_and_discarded_frames() -> Result<(), super::super::InvalidRate> {
        let mut state = Capture::new()?;
        let discarded = AtomicU64::new(0);
        let mut scratch = [0.; 36];
        let mut published = 0;
        for free in [0, v2::CAPACITY, v2::CAPACITY, 0, 5] {
            state.write(free, None, 16, &mut scratch, &discarded, |buf| {
                published += buf.len() / 2;
                buf.len() / 2
            });
        }
        // The second empty ring yields one extra interpolated frame, no new prime.
        assert_eq!(published, PRIME_FRAMES + 16 + 17 + 5);
        assert_eq!(discarded.load(Relaxed), 16 + 11);
        Ok(())
    }
}

#[cfg(all(test, windows))]
#[test]
fn duplex_mix_mic_fanout_and_isolated_toggle() -> Result<(), Box<dyn std::error::Error>> {
    use super::{CaptureSlot, FeedTarget, Playback, Stats, StereoResampler, StripFeed};
    use astral_engine::{
        FxChain,
        mixer::{ChannelId, Route, SendTap},
    };
    let _guard = v2::SECTION.lock().map_err(|_| v2::ShmError::Busy)?;
    let mut server = v2::MockServer::create()?;
    let a = CableId::new(0).ok_or("A")?;
    let b = CableId::new(7).ok_or("B")?;
    let c = CableId::new(4).ok_or("C")?;
    let chain = || FxChain::new(vec![], 48000, 4);
    let (mut ui, graph) = MixerGraph::with_groups(
        vec![chain()?, chain()?, chain()?],
        vec![chain()?],
        vec![chain()?, chain()?],
        128,
    )?;
    ui.route(vec![
        Route::between(ChannelId(0), BusId::Group(0), SendTap::PostFader),
        Route::between(ChannelId(1), BusId::Group(0), SendTap::PostFader),
        Route::new(2, 0),
        Route::new(2, 1),
    ])?;
    let (mut control, cables) = pool(4);
    let (mut tx, rx) = RingBuffer::new(16);
    let mut playback = Playback {
        cables,
        cues: crate::cues::CuePlayer::noop(),
        cue_scratch: vec![[0.; 2]; 4],
        virtual_asio: None,
        graph,
        captures: vec![CaptureSlot {
            rx,
            converter: StereoResampler::new(48000, 48000)?,
            scratch: vec![[0.; 2]; 4],
        }],
        feeds: (0..3)
            .map(|i| StripFeed {
                target: FeedTarget::Input(i),
                capture: (i == 2).then_some(0),
            })
            .collect(),
        channels: 2,
        block: 4,
        outputs: vec![],
        sinks: vec![],
    };
    let mut base = CableRoutes::default();
    base.bind(7, ChannelId(1).into(), true)?;
    base.bind(7, BusId::Output(0).into(), true)?;
    base.bind(4, BusId::Output(1).into(), true)?;
    let mut all = base;
    all.bind(0, ChannelId(0).into(), true)?;
    all.bind(0, BusId::Group(0).into(), true)?;
    assert!(matches!(control.publish(all, 44100), Err(CableError::Rate)));
    control.publish(all, 48000)?;
    let stats = Stats::default();
    let mut render = || playback.render(&mut [0.; 8], &stats);
    let mut out = [0.; 8];
    for _ in 0..4 {
        tx.push([0., 0.])?;
    }
    render();
    for id in [a, b, c] {
        assert_eq!(server.read_capture_frames(id, &mut out), 0);
    }
    let generation = v2::probe()?.slots[7].command;
    for (routes, enabled, rearmed) in [(all, true, false), (base, false, false), (all, true, true)]
    {
        control.publish(routes, 48000)?;
        for _ in 0..4 {
            tx.push([0.25, -0.25])?;
        }
        render();
        for id in [a, b, c] {
            server.read_capture_frames(id, &mut [0.; (PRIME_FRAMES + 4) * 2]);
        }
        assert_eq!(
            server.write_render_frames(a, &[0.125; 8]),
            if enabled { 4 } else { 0 }
        );
        assert_eq!(server.write_render_frames(b, &[0.25; 8]), 4);
        for _ in 0..4 {
            tx.push([0.25, -0.25])?;
        }
        render();
        // Only A changes generation. B and C must stay live even after draining.
        if rearmed {
            let mut silence = [1.; PRIME_FRAMES * 2];
            assert_eq!(server.read_capture_frames(a, &mut silence), PRIME_FRAMES);
            assert_eq!(silence, SILENCE);
        }
        assert_eq!(
            server.read_capture_frames(a, &mut out),
            if enabled { 4 } else { 0 }
        );
        // The cubic converter delays by two source frames.
        let target = if enabled { 0.375 } else { 0. };
        assert!(out[4..].iter().all(|x| (x - target).abs() < 1e-5));
        for id in [b, c] {
            assert_eq!(server.read_capture_frames(id, &mut out), 4);
            for (&sample, target) in out[4..].iter().zip([0.25, -0.25].into_iter().cycle()) {
                assert!((sample - target).abs() < 1e-5);
            }
        }
        assert_eq!(v2::probe()?.slots[7].command, generation);
        let status = cable_status()?;
        assert_eq!(status[0].enabled, enabled);
        assert_eq!(status[7].active_flags, 3);
        assert!(status[7].heartbeat > 0);
    }
    Ok(())
}
