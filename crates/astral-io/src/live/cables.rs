use super::{Consumer, LiveStream, MixerGraph, Producer, RingBuffer};
use crate::shm::v2::{self, CABLE_COUNT, CableId, Client, SAMPLE_RATE};
use astral_engine::mixer::{BusId, NodeId};
use thiserror::Error;

// The device and mixer clocks can deliver their 10 ms periods out of phase.
// Leave two periods of headroom when starting or recovering an empty ring.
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
    attach: Producer<Client>,
    attached: bool,
    updates: Producer<CableRoutes>,
    last: CableRoutes,
}

pub(super) struct PlaybackPool {
    attach: Consumer<Client>,
    client: Option<Client>,
    updates: Consumer<CableRoutes>,
    routes: CableRoutes,
    scratch: Vec<f32>,
}

pub(super) fn pool(block: usize) -> (PoolControl, PlaybackPool) {
    let (attach, rx) = RingBuffer::new(1);
    let (updates, plans) = RingBuffer::new(16);
    (
        PoolControl {
            attach,
            attached: false,
            updates,
            last: CableRoutes::default(),
        },
        PlaybackPool {
            attach: rx,
            client: None,
            updates: plans,
            routes: CableRoutes::default(),
            scratch: vec![0.; block * 2],
        },
    )
}

impl LiveStream {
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
            let mut free = client.capture_free_frames(id);
            if free == v2::CAPACITY {
                let prime = PRIME_FRAMES.min(free.saturating_sub(n));
                free -= client.write_capture_frames(id, &SILENCE[..prime * 2]);
            }
            let count = n.min(free);
            let Some(buf) = self.scratch.get_mut(..count * 2) else {
                continue;
            };
            buf.fill(0.);
            if let Some((l, r)) = slot.capture.and_then(|bus| graph.bus_output(bus)) {
                for (frame, (&l, &r)) in buf.as_chunks_mut::<2>().0.iter_mut().zip(l.iter().zip(r))
                {
                    frame[0] = l;
                    frame[1] = r;
                }
            }
            client.write_capture_frames(id, buf);
        }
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
    for (routes, enabled) in [(all, true), (base, false), (all, true)] {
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
        for id in [a, b, c] {
            let mut silence = [1.; PRIME_FRAMES * 2];
            server.read_capture_frames(id, &mut silence);
            assert_eq!(silence, SILENCE);
        }
        assert_eq!(
            server.read_capture_frames(a, &mut out),
            if enabled { 4 } else { 0 }
        );
        assert_eq!(out, if enabled { [0.375; 8] } else { [0.; 8] });
        for id in [b, c] {
            assert_eq!(server.read_capture_frames(id, &mut out), 4);
            for (&sample, target) in out.iter().zip([0.25, -0.25].into_iter().cycle()) {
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
