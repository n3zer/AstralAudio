use super::*;
use std::collections::VecDeque;
type TestResult = Result<(), Box<dyn std::error::Error>>;

fn graph() -> Result<(MixerControl, MixerGraph), ChainError> {
    let empty = || FxChain::new(vec![], 48000, 4);
    MixerGraph::new(vec![empty()?, empty()?], vec![empty()?, empty()?])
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
