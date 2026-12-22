use super::*;
use std::collections::VecDeque;
type TestResult = Result<(), Box<dyn std::error::Error>>;

fn graph() -> Result<(MixerControl, MixerGraph), ChainError> {
    let empty = || FxChain::new(vec![], 48000, 4);
    let (ui, graph) = MixerGraph::new(vec![empty()?, empty()?], vec![empty()?, empty()?])?;
    ui.set_safety_limiter(false);
    Ok((ui, graph))
}

fn render(graph: &mut MixerGraph) -> Result<(), ChainError> {
    for i in 0..2 {
        let (l, r) = graph.input(i).ok_or(ChainError::InvalidConfig)?;
        l[..2].copy_from_slice(&[-1., 0.5]);
        r[..2].copy_from_slice(&[0.25, -0.75]);
    }
    graph.process(2)
}

#[test]
fn independent_sends_and_sum() -> TestResult {
    let (mut ui, mut graph) = graph()?;
    let a = Route::new(0, 0);
    let b = Route::new(0, 1);
    a.send.set_gain(0.25);
    b.send.set_gain(0.5);
    ui.route(vec![a, b, Route::new(1, 1)])?;
    render(&mut graph)?;
    assert_eq!(
        graph.output(0),
        Some((&[-0.25, 0.125][..], &[0.0625, -0.1875][..]))
    );
    assert_eq!(
        graph.output(1),
        Some((&[-1.5, 0.75][..], &[0.375, -1.125][..]))
    );
    Ok(())
}

#[test]
fn mute_and_replace_routes() -> TestResult {
    let (mut ui, mut graph) = graph()?;
    let a = Route::new(0, 0);
    ui.route(vec![a.clone(), Route::new(0, 1)])?;
    render(&mut graph)?;
    a.send.set_mute(true);
    render(&mut graph)?;
    assert_eq!(ui.buses[0].peaks(), (0., 0.));
    assert_eq!(ui.buses[1].peaks(), (1., 0.75));
    ui.service();
    ui.route(vec![Route::new(1, 0)])?;
    render(&mut graph)?;
    assert_eq!(ui.buses[1].peaks(), (0., 0.));
    assert_eq!(ui.buses[0].peaks(), (1., 0.75));
    ui.strips[1].fader.set_mute(true);
    render(&mut graph)?;
    assert_eq!(ui.buses[0].peaks(), (0., 0.));
    Ok(())
}

#[test]
fn peaks_are_absolute_post_fader_and_refresh() -> TestResult {
    let (mut ui, mut graph) = graph()?;
    ui.route(vec![Route::new(0, 1)])?;
    ui.strips[0].fader.set_gain(0.5);
    ui.buses[1].fader.set_gain(0.25);
    render(&mut graph)?;
    assert_eq!(ui.strips[0].peaks(), (0.5, 0.375));
    assert_eq!(ui.buses[1].peaks(), (0.125, 0.09375));
    ui.buses[1].fader.set_mute(true);
    render(&mut graph)?;
    assert_eq!(ui.buses[1].peaks(), (0., 0.));
    assert_eq!(ui.strips[0].peaks(), (0.5, 0.375));
    Ok(())
}

use super::{
    BusId::{Group, Output},
    SendTap::{PostFader, PreFader},
};
use crate::{AudioPlugin, FxSlot};

#[test]
fn group_sums_inputs_and_rejects_feedback_atomically() -> TestResult {
    let empty = || FxChain::new(vec![], 48000, 4);
    let (mut ui, mut graph) = MixerGraph::with_groups(
        vec![empty()?, empty()?],
        vec![empty()?],
        vec![empty()?],
        128,
    )?;
    ui.groups[0].fader.set_gain(0.25);
    ui.route(vec![
        Route::between(Group(0), Output(0), PostFader),
        Route::between(ChannelId(1), Group(0), PostFader),
        Route::between(ChannelId(0), Group(0), PostFader),
    ])?;
    render(&mut graph)?;
    ui.service();
    assert_eq!(
        ui.route(vec![
            Route::between(Group(0), ChannelId(1), PreFader),
            Route::between(ChannelId(1), Group(0), PostFader),
        ]),
        Err(RoutingError::Cycle)
    );
    assert_eq!(
        ui.route(vec![Route::between(Group(0), Group(0), PostFader)]),
        Err(RoutingError::Cycle)
    );
    assert_eq!(
        ui.route(vec![Route::new(0, 1)]),
        Err(RoutingError::InvalidRoute)
    );
    render(&mut graph)?;
    assert_eq!(
        graph.output(0),
        Some((&[-0.5, 0.25][..], &[0.125, -0.375][..]))
    );
    assert_eq!(ui.groups[0].peaks(), (0.5, 0.375));
    Ok(())
}

#[test]
fn pre_and_post_sends_follow_different_controls() -> TestResult {
    let (mut ui, mut graph) = graph()?;
    let pre = Route::between(ChannelId(0), Output(0), PreFader);
    ui.route(vec![pre.clone(), Route::new(0, 1)])?;
    ui.strips[0].fader.set_gain(0.5);
    render(&mut graph)?;
    assert_eq!(ui.buses[0].peaks(), (1., 0.75));
    assert_eq!(ui.buses[1].peaks(), (0.5, 0.375));
    ui.strips[0].fader.set_mute(true);
    pre.send.set_gain(0.25);
    render(&mut graph)?;
    assert_eq!(ui.buses[0].peaks(), (0.25, 0.1875));
    assert_eq!(ui.buses[1].peaks(), (0., 0.));
    pre.send.set_mute(true);
    render(&mut graph)?;
    assert_eq!(ui.buses[0].peaks(), (0., 0.));
    Ok(())
}

struct Latent(VecDeque<[f32; 2]>);

impl AudioPlugin for Latent {
    fn prepare(&mut self, _: u32, _: usize) {}
    fn latency_samples(&self) -> usize {
        self.0.len()
    }
    fn reset(&mut self) {
        self.0.make_contiguous().fill([0.; 2]);
    }
    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.iter_mut().zip(right) {
            if let Some(frame) = self.0.front_mut() {
                [*l, *r] = std::mem::replace(frame, [*l, *r]);
                self.0.rotate_left(1);
            }
        }
    }
}

fn chain(delays: &[usize]) -> Result<FxChain, ChainError> {
    FxChain::new(
        delays
            .iter()
            .map(|&n| FxSlot::new(Latent(vec![[0.; 2]; n].into())))
            .collect(),
        48000,
        37,
    )
}

fn parallel(limit: usize) -> Result<(MixerControl, MixerGraph), Box<dyn std::error::Error>> {
    let (mut ui, graph) = MixerGraph::with_groups(
        vec![chain(&[])?],
        vec![chain(&[])?, chain(&[48, 80])?],
        vec![chain(&[])?],
        limit,
    )?;
    ui.set_safety_limiter(false);
    ui.route(vec![
        Route::between(ChannelId(0), Group(0), PostFader),
        Route::between(ChannelId(0), Group(1), PostFader),
        Route::between(Group(0), Output(0), PreFader),
        Route::between(Group(1), Output(0), PostFader),
    ])?;
    Ok((ui, graph))
}

fn impulse(graph: &mut MixerGraph, arrivals: &[usize]) -> TestResult {
    for start in (0..185).step_by(37) {
        for i in 0..graph.layout.inputs {
            let (l, r) = graph.input(i).ok_or(ChainError::InvalidConfig)?;
            l.fill(0.);
            r.fill(0.);
            if start == 0 {
                l[0] = 1.;
                r[0] = -0.5;
            }
        }
        graph.process(37)?;
        let (l, r) = graph.output(0).ok_or(ChainError::InvalidConfig)?;
        for i in 0..37 {
            let hits = arrivals.iter().filter(|&&t| t == start + i).count() as f32;
            assert_eq!((l[i], r[i]), (hits, -0.5 * hits), "frame {}", start + i);
        }
    }
    Ok(())
}

#[test]
fn parallel_impulses_align_across_blocks_and_fx_swaps() -> TestResult {
    let (mut ui, mut graph) = parallel(16384)?;
    impulse(&mut graph, &[128, 128])?;
    let replacement = chain(&[7])?;
    replacement.slots[0].controls.set_bypass(true);
    ui.groups[1].fx.publisher().publish(Arc::new(replacement))?;
    ui.service();
    impulse(&mut graph, &[7, 7])?;
    ui.service();
    assert!(ui.groups[1].fx.collect_retired().is_some());
    Ok(())
}

#[test]
fn compensation_clamps_at_ceiling() -> TestResult {
    for limit in [0, 13, 127] {
        let (_ui, mut graph) = parallel(limit)?;
        impulse(&mut graph, &[limit, 128])?;
    }
    Ok(())
}

#[test]
fn channel_merge_aligns_capture_with_cumulative_upstream_latency() -> TestResult {
    let (mut ui, mut graph) = MixerGraph::with_groups(
        vec![chain(&[])?, chain(&[41])?],
        vec![chain(&[9])?],
        vec![chain(&[])?],
        128,
    )?;
    ui.set_safety_limiter(false);
    ui.route(vec![
        Route::new(0, 0),
        Route::between(Group(0), ChannelId(0), PostFader),
        Route::between(ChannelId(1), Group(0), PostFader),
    ])?;
    impulse(&mut graph, &[50, 50])
}

#[test]
fn plan_replacement_preserves_audio_in_flight() -> TestResult {
    let (mut ui, mut graph) = parallel(128)?;
    let (l, r) = graph.input(0).ok_or(ChainError::InvalidConfig)?;
    l[0] = 1.;
    r[0] = -1.;
    graph.process(37)?;
    ui.service();
    let mut routes = ui.routes.clone();
    routes.reverse();
    ui.route(routes)?;
    for _ in 0..3 {
        let (l, r) = graph.input(0).ok_or(ChainError::InvalidConfig)?;
        l.fill(0.);
        r.fill(0.);
        graph.process(37)?;
    }
    let (l, r) = graph.output(0).ok_or(ChainError::InvalidConfig)?;
    assert_eq!((l[17], r[17]), (2., -2.));
    Ok(())
}

struct Capture {
    seen: Arc<std::sync::Mutex<Vec<(f32, f32)>>>,
}

impl AudioPlugin for Capture {
    fn prepare(&mut self, _: u32, _: usize) {}
    fn latency_samples(&self) -> usize {
        0
    }
    fn reset(&mut self) {}
    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        if let Ok(mut seen) = self.seen.lock() {
            seen.clear();
            seen.extend(left.iter().copied().zip(right.iter().copied()));
        }
    }
}

#[test]
fn channel_modes_apply_before_inserts() -> TestResult {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let strip = FxChain::new(
        vec![FxSlot::new(Capture {
            seen: Arc::clone(&seen),
        })],
        48000,
        4,
    )?;
    let bus = FxChain::new(vec![], 48000, 4)?;
    let (mut ui, mut graph) = MixerGraph::new(vec![strip], vec![bus])?;
    ui.set_safety_limiter(false);
    ui.route(vec![Route::new(0, 0)])?;

    let cases = [
        (ChannelMode::Stereo, [1.0, 0.2], [0.0, 0.8]),
        (ChannelMode::Left, [1.0, 0.2], [1.0, 0.2]),
        (ChannelMode::Right, [0.0, 0.8], [0.0, 0.8]),
        (ChannelMode::Mono, [0.5, 0.5], [0.5, 0.5]),
    ];

    assert_eq!(ui.strips[0].mode(), ChannelMode::Stereo);
    for (mode, expected_l, expected_r) in cases {
        ui.strips[0].set_mode(mode);
        assert_eq!(ui.strips[0].mode(), mode);
        let (l, r) = graph.input(0).ok_or(ChainError::InvalidConfig)?;
        l[..2].copy_from_slice(&[1.0, 0.2]);
        r[..2].copy_from_slice(&[0.0, 0.8]);
        graph.process(2)?;
        assert_eq!(
            graph.output(0),
            Some((&expected_l[..], &expected_r[..])),
            "output mismatch for {mode:?}"
        );
        let observed = seen.lock().map_err(|_| "capture mutex poisoned")?.clone();
        assert_eq!(
            observed,
            vec![
                (expected_l[0], expected_r[0]),
                (expected_l[1], expected_r[1])
            ],
            "insert input mismatch for {mode:?}"
        );
    }
    Ok(())
}

#[test]
fn group_input_sums_with_sends_before_mode_and_fx() -> TestResult {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let input = FxChain::new(vec![], 48000, 4)?;
    let group = FxChain::new(
        vec![FxSlot::new(Capture {
            seen: Arc::clone(&seen),
        })],
        48000,
        4,
    )?;
    let bus = FxChain::new(vec![], 48000, 4)?;
    let (mut ui, mut graph) = MixerGraph::with_groups(vec![input], vec![group], vec![bus], 128)?;
    ui.groups[0].set_mode(ChannelMode::Mono);
    ui.route(vec![
        Route::between(ChannelId(0), Group(0), PostFader),
        Route::between(Group(0), Output(0), PostFader),
    ])?;

    // Hybrid block: Input sends (0.2, 0.8), Group hardware input is (0.4, 0.0).
    // Combined before Mono mode: (0.6, 0.8) -> Mono sum: (0.7, 0.7).
    let (il, ir) = graph.input(0).ok_or(ChainError::InvalidConfig)?;
    il[..2].copy_from_slice(&[0.2, 0.2]);
    ir[..2].copy_from_slice(&[0.8, 0.8]);
    let (gl, gr) = graph.group_input(0).ok_or(ChainError::InvalidConfig)?;
    gl[..2].copy_from_slice(&[0.4, 0.4]);
    gr[..2].copy_from_slice(&[0.0, 0.0]);
    graph.process(2)?;
    let observed = seen.lock().map_err(|_| "capture mutex poisoned")?.clone();
    assert_eq!(observed.len(), 2);
    for (l, r) in observed {
        assert!((l - 0.7).abs() < 1e-5 && (r - 0.7).abs() < 1e-5);
    }

    // Next block without group_input reverts to pure send-summing: (0.2, 0.8) -> (0.5, 0.5).
    graph.process(2)?;
    let (ol, or) = graph.output(0).ok_or(ChainError::InvalidConfig)?;
    for (&l, &r) in ol.iter().zip(or) {
        assert!((l - 0.5).abs() < 1e-5 && (r - 0.5).abs() < 1e-5);
    }
    Ok(())
}

#[test]
fn solo_isolates_channels_and_keeps_output_audible() -> TestResult {
    let empty = || FxChain::new(vec![], 48000, 4);
    let (mut ui, mut graph) = MixerGraph::with_groups(
        vec![empty()?, empty()?],
        vec![empty()?],
        vec![empty()?],
        128,
    )?;
    ui.set_safety_limiter(false);
    // Input 0 -> Group 0 -> Output 0; Input 1 -> Output 0.
    ui.route(vec![
        Route::between(ChannelId(0), Group(0), PostFader),
        Route::between(Group(0), Output(0), PostFader),
        Route::new(1, 0),
    ])?;

    let feed = |g: &mut MixerGraph| -> Result<(), ChainError> {
        let (l0, r0) = g.input(0).ok_or(ChainError::InvalidConfig)?;
        l0[..2].copy_from_slice(&[0.2, 0.2]);
        r0[..2].copy_from_slice(&[0.2, 0.2]);
        let (l1, r1) = g.input(1).ok_or(ChainError::InvalidConfig)?;
        l1[..2].copy_from_slice(&[0.3, 0.3]);
        r1[..2].copy_from_slice(&[0.3, 0.3]);
        g.process(2)
    };

    // Normal mix: 0.2 + 0.3 = 0.5.
    feed(&mut graph)?;
    assert_eq!(graph.output(0), Some((&[0.5, 0.5][..], &[0.5, 0.5][..])));

    // Solo Input 0: passes through unsoloed Group 0, mutes Input 1, keeps Output 0 audible.
    ui.strips[0].set_solo(true);
    feed(&mut graph)?;
    assert_eq!(graph.output(0), Some((&[0.2, 0.2][..], &[0.2, 0.2][..])));

    // Multiple simultaneous solos: both Input 0 and Input 1 audible -> 0.5.
    ui.strips[1].set_solo(true);
    feed(&mut graph)?;
    assert_eq!(graph.output(0), Some((&[0.5, 0.5][..], &[0.5, 0.5][..])));

    // Unsolo Input 0: only Input 1 audible -> 0.3.
    ui.strips[0].set_solo(false);
    feed(&mut graph)?;
    assert_eq!(graph.output(0), Some((&[0.3, 0.3][..], &[0.3, 0.3][..])));

    // Unsolo all: restores normal mix -> 0.5.
    ui.strips[1].set_solo(false);
    feed(&mut graph)?;
    assert_eq!(graph.output(0), Some((&[0.5, 0.5][..], &[0.5, 0.5][..])));
    Ok(())
}

#[test]
fn pan_hard_left_center_and_hard_right() -> TestResult {
    let (mut ui, mut graph) = graph()?;
    ui.route(vec![Route::new(0, 0)])?;
    let cases = [
        (-1.0, [0.5, 0.5], [0.0, 0.0]),
        (0.0, [0.5, 0.5], [0.5, 0.5]),
        (1.0, [0.0, 0.0], [0.5, 0.5]),
    ];
    for (pan, expected_l, expected_r) in cases {
        ui.strips[0].set_pan(pan);
        assert_eq!(ui.strips[0].pan(), pan);
        let (l, r) = graph.input(0).ok_or(ChainError::InvalidConfig)?;
        l[..2].copy_from_slice(&[0.5, 0.5]);
        r[..2].copy_from_slice(&[0.5, 0.5]);
        let (l1, r1) = graph.input(1).ok_or(ChainError::InvalidConfig)?;
        l1[..2].fill(0.);
        r1[..2].fill(0.);
        graph.process(2)?;
        assert_eq!(graph.output(0), Some((&expected_l[..], &expected_r[..])));
    }
    Ok(())
}

#[test]
fn safety_limiter_caps_peaks_and_sanitizes_non_finite() -> TestResult {
    let empty = || FxChain::new(vec![], 48000, 4);
    let (mut ui, mut graph) = MixerGraph::new(vec![empty()?], vec![empty()?])?;
    assert!(ui.safety_limiter());
    ui.route(vec![Route::new(0, 0)])?;

    // +12 dBFS (~3.981), -12 dBFS, NaN, +Inf, -Inf.
    let (l, r) = graph.input(0).ok_or(ChainError::InvalidConfig)?;
    l.copy_from_slice(&[3.981, -3.981, f32::NAN, f32::INFINITY]);
    r.copy_from_slice(&[f32::NEG_INFINITY, 0.5, -0.5, 10.0]);
    graph.process(4)?;
    let (ol, or) = graph.output(0).ok_or(ChainError::InvalidConfig)?;
    assert!(ol[0] > 0.0 && ol[0] <= SAFETY_CEILING);
    assert!(ol[1] < 0.0 && ol[1] >= -SAFETY_CEILING);
    assert_eq!(ol[2], 0.0);
    assert_eq!(ol[3], 0.0);
    assert_eq!(or[0], 0.0);
    assert_eq!(or[1], 0.5);
    assert_eq!(or[2], -0.5);
    assert!(or[3] > 0.0 && or[3] <= SAFETY_CEILING);

    // Disabled limiter passes finite audio unmodified.
    ui.set_safety_limiter(false);
    let (l, r) = graph.input(0).ok_or(ChainError::InvalidConfig)?;
    l.copy_from_slice(&[2.5, -2.5, 0.5, 0.0]);
    r.copy_from_slice(&[0.5, -0.5, 3.0, -3.0]);
    graph.process(4)?;
    assert_eq!(
        graph.output(0),
        Some((&[2.5, -2.5, 0.5, 0.0][..], &[0.5, -0.5, 3.0, -3.0][..]))
    );
    Ok(())
}

#[test]
fn output_only_empty_graph_processes_silence() -> TestResult {
    let empty = || FxChain::new(vec![], 48000, 4);
    let (mut ui, mut graph) =
        MixerGraph::with_groups(vec![], vec![], vec![empty()?], DEFAULT_MAX_PDC)?;
    ui.route(vec![])?;
    assert!(graph.input(0).is_none());
    graph.process(4)?;
    let (l, r) = graph.output(0).ok_or(ChainError::InvalidConfig)?;
    assert_eq!(l, &[0.0; 4]);
    assert_eq!(r, &[0.0; 4]);
    Ok(())
}

#[test]
fn fx_bypass_skips_chain_and_preserves_slot_bypass() -> TestResult {
    struct Scale(f32, Arc<AtomicU32>);
    impl AudioPlugin for Scale {
        fn prepare(&mut self, _: u32, _: usize) {}
        fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
            self.1.fetch_add(1, Relaxed);
            for s in left.iter_mut().chain(right) {
                *s *= self.0;
            }
        }
        fn latency_samples(&self) -> usize {
            0
        }
        fn reset(&mut self) {}
    }

    let calls_a = Arc::new(AtomicU32::new(0));
    let calls_b = Arc::new(AtomicU32::new(0));
    let slot_a = FxSlot::from_boxed(Box::new(Scale(2.0, Arc::clone(&calls_a))));
    let slot_b = FxSlot::from_boxed(Box::new(Scale(5.0, Arc::clone(&calls_b))));
    let ctrl_a = Arc::clone(&slot_a.controls);
    let ctrl_b = Arc::clone(&slot_b.controls);
    ctrl_b.set_bypass(true);

    let (mut ui, mut graph) = MixerGraph::new(
        vec![FxChain::new(vec![slot_a, slot_b], 48000, 4)?],
        vec![FxChain::new(vec![], 48000, 4)?],
    )?;
    ui.set_safety_limiter(false);
    ui.route(vec![Route::new(0, 0)])?;
    assert!(!ui.strips[0].is_fx_bypassed());

    // Normal: slot_a doubles the signal; slot_b is individually bypassed.
    let (l, r) = graph.input(0).ok_or(ChainError::InvalidConfig)?;
    l.fill(0.25);
    r.fill(-0.25);
    graph.process(4)?;
    assert_eq!(graph.output(0), Some((&[0.5; 4][..], &[-0.5; 4][..])));
    assert_eq!(calls_a.load(Relaxed), 1);
    assert_eq!(calls_b.load(Relaxed), 0);

    // Master FX bypass skips the whole insert chain cleanly (dry passthrough).
    ui.strips[0].set_fx_bypass(true);
    assert!(ui.strips[0].is_fx_bypassed());
    let (l, r) = graph.input(0).ok_or(ChainError::InvalidConfig)?;
    l.fill(0.25);
    r.fill(-0.25);
    graph.process(4)?;
    assert_eq!(graph.output(0), Some((&[0.25; 4][..], &[-0.25; 4][..])));
    assert_eq!(calls_a.load(Relaxed), 1);
    assert_eq!(calls_b.load(Relaxed), 0);

    // Re-enabling master FX preserves both slots' individual bypass states.
    ui.strips[0].set_fx_bypass(false);
    let (l, r) = graph.input(0).ok_or(ChainError::InvalidConfig)?;
    l.fill(0.25);
    r.fill(-0.25);
    graph.process(4)?;
    assert_eq!(graph.output(0), Some((&[0.5; 4][..], &[-0.5; 4][..])));
    assert_eq!(calls_a.load(Relaxed), 2);
    assert_eq!(calls_b.load(Relaxed), 0);
    // Individual flags remain untouched.
    assert!(!ctrl_a.bypass.load(Relaxed));
    assert!(ctrl_b.bypass.load(Relaxed));
    Ok(())
}

struct KeyProbe;
impl AudioPlugin for KeyProbe {
    fn prepare(&mut self, _: u32, _: usize) {}
    fn reset(&mut self) {}
    fn latency_samples(&self) -> usize {
        0
    }
    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        for x in left.iter_mut().chain(right) {
            *x *= 2.;
        }
    }
    fn process_with_sidechain(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        key: Option<(&[f32], &[f32])>,
    ) {
        if let Some((l, r)) = key {
            left.copy_from_slice(l);
            right.copy_from_slice(r);
        }
    }
}

fn keyed_groups() -> Result<(MixerControl, MixerGraph), ChainError> {
    let chain = || FxChain::new(vec![FxSlot::new(KeyProbe)], 48000, 4);
    MixerGraph::with_groups(
        vec![],
        vec![chain()?, chain()?],
        vec![FxChain::new(vec![], 48000, 4)?],
        DEFAULT_MAX_PDC,
    )
}

fn key(source: usize, destination: usize) -> SidechainRoute {
    SidechainRoute {
        source: Group(source).into(),
        destination: Group(destination).into(),
        slot: 0,
    }
}

#[test]
fn post_fader_key_precedes_consumer_and_survives_send_changes() -> TestResult {
    let (mut ui, mut graph) = keyed_groups()?;
    ui.groups[1].fader.set_gain(0.25);
    ui.route_with_sidechains(vec![], vec![key(1, 0)])?;
    for n in [2, 1] {
        let (l, r) = graph.group_input(1).ok_or(ChainError::InvalidConfig)?;
        l[..2].copy_from_slice(&[0.5, -0.25]);
        r[..2].copy_from_slice(&[-0.75, 1.]);
        graph.process(n)?;
        assert_eq!(
            graph.bus_output(Group(0)),
            Some((&[0.25, -0.125][..n], &[-0.375, 0.5][..n]))
        );
        ui.service();
        if n == 2 {
            ui.route(vec![Route::between(Group(0), Output(0), PostFader)])?;
        }
    }
    ui.groups[0]
        .fx
        .publisher()
        .publish(Arc::new(FxChain::new(vec![], 48000, 4)?))?;
    ui.service();
    graph.process(2)?;
    ui.service();
    // The removed insert must no longer constrain the reverse send.
    ui.route(vec![Route::between(Group(0), Group(1), PostFader)])?;
    Ok(())
}

#[test]
fn rejects_self_mutual_and_mixed_key_cycles() -> TestResult {
    let (mut ui, _) = keyed_groups()?;
    for routes in [vec![key(0, 0)], vec![key(0, 1), key(1, 0)]] {
        assert_eq!(
            ui.route_with_sidechains(vec![], routes),
            Err(RoutingError::Cycle)
        );
    }
    assert_eq!(
        ui.route_with_sidechains(
            vec![Route::between(Group(0), Group(1), PreFader)],
            vec![key(1, 0)]
        ),
        Err(RoutingError::Cycle)
    );
    assert_eq!(
        ui.route_with_sidechains(vec![], vec![key(0, 1); 2]),
        Err(RoutingError::InvalidRoute)
    );
    Ok(())
}

#[test]
fn unrouted_insert_matches_stereo_bits() -> TestResult {
    let (mut ui, mut graph) = keyed_groups()?;
    ui.route_with_sidechains(vec![], vec![])?;
    let mut left = [-0., 0.1234567];
    let mut right = [-0.7, 0.111];
    let (l, r) = graph.group_input(0).ok_or(ChainError::InvalidConfig)?;
    l[..2].copy_from_slice(&left);
    r[..2].copy_from_slice(&right);
    KeyProbe.process(&mut left, &mut right);
    graph.process(2)?;
    let (l, r) = graph
        .bus_output(Group(0))
        .ok_or(ChainError::InvalidConfig)?;
    assert!(
        l.iter()
            .chain(r)
            .copied()
            .map(f32::to_bits)
            .eq(left.into_iter().chain(right).map(f32::to_bits))
    );
    Ok(())
}
