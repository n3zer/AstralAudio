use super::*;
use std::collections::VecDeque;

struct SendOp {
    destination: usize,
    gain: Arc<Fader>,
    delay: DelayLine,
}

struct Sidechain {
    source: usize,
    left: Vec<f32>,
    right: Vec<f32>,
}

#[derive(Default)]
struct Step {
    sidechains: Vec<Option<Sidechain>>,
    input_delay: DelayLine,
    pre: Vec<SendOp>,
    post: Vec<SendOp>,
}

pub(super) struct Plan {
    order: Vec<usize>,
    steps: Vec<Step>,
    pub(super) chains: Vec<Option<Arc<FxChain>>>,
    pub(super) max_latency: usize,
}

impl Plan {
    pub(super) fn initial(chains: Vec<Option<Arc<FxChain>>>) -> Self {
        let max_latency = chains
            .iter()
            .flatten()
            .map(|chain| chain.latency_samples())
            .max()
            .unwrap_or(0);
        Self {
            order: (0..chains.len()).collect(),
            steps: (0..chains.len()).map(|_| Step::default()).collect(),
            chains,
            max_latency,
        }
    }

    pub(super) fn compile(
        layout: Layout,
        routes: &[Route],
        sidechains: &[SidechainRoute],
        configs: impl Iterator<Item = (usize, usize)>,
    ) -> Result<Self, RoutingError> {
        let count = layout.inputs + layout.groups + layout.outputs;
        let (latency, slots): (Vec<_>, Vec<_>) = configs.unzip();
        if latency.len() != count {
            return Err(RoutingError::InvalidRoute);
        }
        let mut outgoing = vec![vec![]; count];
        let mut incoming = vec![0usize; count];
        for route in routes {
            let src = layout.index(route.source)?;
            let dst = layout.index(route.destination)?;
            outgoing[src].push((dst, Some(route)));
            incoming[dst] += 1;
        }
        let mut steps: Vec<_> = (0..count).map(|_| Step::default()).collect();
        for route in sidechains {
            let src = layout.index(route.source)?;
            let dst = layout.index(route.destination)?;
            if route.slot >= slots[dst] {
                return Err(RoutingError::InvalidRoute);
            }
            let keys = &mut steps[dst].sidechains;
            keys.resize_with(slots[dst], || None);
            if keys[route.slot].is_some() {
                return Err(RoutingError::InvalidRoute);
            }
            keys[route.slot] = Some(Sidechain {
                source: src,
                left: vec![0.; layout.capacity],
                right: vec![0.; layout.capacity],
            });
            outgoing[src].push((dst, None));
            incoming[dst] += 1;
        }
        let mut ready: VecDeque<_> = (0..count).filter(|&i| incoming[i] == 0).collect();
        let mut order = Vec::with_capacity(count);
        let mut arrival = vec![0usize; count];
        let mut finish = vec![0usize; count];
        // All predecessors are final when a node becomes ready. Keep the
        // longest path unclamped until sizing each individual delay line.
        while let Some(src) = ready.pop_front() {
            order.push(src);
            finish[src] = arrival[src].saturating_add(latency[src]);
            for &(dst, send) in &outgoing[src] {
                // Keys order the current block but do not alter main-path PDC.
                if send.is_some() {
                    arrival[dst] = arrival[dst].max(finish[src]);
                }
                incoming[dst] -= 1;
                if incoming[dst] == 0 {
                    ready.push_back(dst);
                }
            }
        }
        if order.len() != count {
            return Err(RoutingError::Cycle);
        }
        let delay = |samples: usize| DelayLine::new(samples.min(layout.max_delay));
        for (src, edges) in outgoing.into_iter().enumerate() {
            let step = &mut steps[src];
            if src < layout.inputs {
                step.input_delay = delay(arrival[src]);
            }
            for (dst, route) in edges {
                let Some(route) = route else { continue };
                let sends = match route.tap {
                    SendTap::PreFader => &mut step.pre,
                    SendTap::PostFader => &mut step.post,
                };
                sends.push(SendOp {
                    destination: dst,
                    gain: Arc::clone(&route.send),
                    delay: delay(arrival[dst] - finish[src]),
                });
            }
            // Sorted endpoints allow a linear history transfer on activation.
            step.pre.sort_by_key(|send| send.destination);
            step.post.sort_by_key(|send| send.destination);
        }
        let max_latency = finish.iter().copied().max().unwrap_or(0);
        Ok(Self {
            order,
            steps,
            chains: vec![None; count],
            max_latency,
        })
    }

    pub(super) fn activate(old: &mut Self, next: &mut Self) {
        for (from, to) in old.steps.iter_mut().zip(&mut next.steps) {
            to.input_delay.inherit(&mut from.input_delay);
            inherit_sends(&mut from.pre, &mut to.pre);
            inherit_sends(&mut from.post, &mut to.post);
        }
        // Move unchanged processors without touching refcounts. Replaced ones
        // stay in the returned plan for control-thread destruction.
        for (from, to) in old.chains.iter_mut().zip(&mut next.chains) {
            if to.is_none() {
                *to = from.take();
            }
        }
    }

    pub(super) fn render(
        &mut self,
        nodes: &mut [Node],
        n: usize,
        layout: Layout,
        safety_limiter: bool,
    ) -> Result<(), ChainError> {
        let output_start = layout.inputs + layout.groups;
        let any_solo = nodes[..output_start]
            .iter()
            .any(|node| node.solo.load(Relaxed));
        for node in &mut nodes[layout.inputs..output_start] {
            node.solo_pass = false;
        }
        // Local capture must be delayed before any upstream sends accumulate.
        for (node, step) in nodes.iter_mut().zip(&mut self.steps) {
            if !step.input_delay.is_empty() {
                for i in 0..n {
                    [node.left[i], node.right[i]] =
                        step.input_delay.tick([node.left[i], node.right[i]]);
                }
            }
        }
        for &src in &self.order {
            let is_output = src >= output_start;
            let audible =
                !any_solo || is_output || nodes[src].solo.load(Relaxed) || nodes[src].solo_pass;
            let step = &mut self.steps[src];
            for key in step.sidechains.iter_mut().flatten() {
                let source = &nodes[key.source];
                key.left[..n].copy_from_slice(&source.left[..n]);
                key.right[..n].copy_from_slice(&source.right[..n]);
            }
            let node = &mut nodes[src];
            node.apply_mode(n);
            if !node.fx_bypass.load(Relaxed) {
                let fx = self.chains[src]
                    .as_mut()
                    .and_then(Arc::get_mut)
                    .ok_or(ChainError::Shared)?;
                let (left, right) = (&mut node.left[..n], &mut node.right[..n]);
                if step.sidechains.is_empty() {
                    fx.process(left, right)?;
                } else {
                    fx.process_slots(left, right, |index| {
                        let key = step.sidechains.get(index)?.as_ref()?;
                        Some((&key.left[..n], &key.right[..n]))
                    })?;
                }
            }
            mix(nodes, src, &mut step.pre, n, audible);
            nodes[src].apply_fader(n, audible, is_output && safety_limiter);
            mix(nodes, src, &mut step.post, n, audible);
        }
        Ok(())
    }
}

// Each line holds the source tap before send gain, so matching endpoints
// can reuse pending audio even when the send controls have changed.
fn inherit_sends(old: &mut [SendOp], next: &mut [SendOp]) {
    let mut previous = old.iter_mut().peekable();
    for send in next {
        while previous
            .next_if(|op| op.destination < send.destination)
            .is_some()
        {}
        if let Some(op) = previous.next_if(|op| op.destination == send.destination) {
            send.delay.inherit(&mut op.delay);
        }
    }
}

fn mix(nodes: &mut [Node], src: usize, sends: &mut [SendOp], n: usize, audible: bool) {
    for send in sends {
        // Acyclicity guarantees distinct source and destination.
        let [source, dest] = match nodes.get_disjoint_mut([src, send.destination]) {
            Ok(pair) => pair,
            Err(_) => continue,
        };
        if audible {
            dest.solo_pass = true;
        }
        let gain = if audible { send.gain.level() } else { 0. };
        for i in 0..n {
            let frame = send.delay.tick([source.left[i], source.right[i]]);
            if gain != 0. {
                dest.left[i] += frame[0] * gain;
                dest.right[i] += frame[1] * gain;
            }
        }
    }
}
