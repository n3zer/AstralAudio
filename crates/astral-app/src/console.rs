use crate::chain::{Editor, instantiate};
use astral_engine::{FxChain, FxSlot, SlotControls, mixer::*};
use astral_io::{
    AudioBackend,
    cues::{CueCache, DEFAULT_CUE_VOLUME_DB},
    live::{CableRoutes, InputSource, LiveError, LiveStream, OutputSource},
};
use astral_plugin_host::{PluginInfo, preset::*};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
    sync::Arc,
};

pub type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
const BLOCK: u32 = 256;

pub fn channel(id: u32, role: Role, name: &str) -> ChannelPreset {
    ChannelPreset {
        id,
        role,
        name: name.into(),
        device_label: match role {
            Role::Group => "",
            Role::Input => "Default input",
            Role::Output => "Default output",
        }
        .into(),
        input_device: None,
        output_device: None,
        color: None,
        gain: 1.,
        mute: false,
        solo: false,
        fx_bypass: false,
        pan: 0.,
        signal_mode: SignalMode::Stereo,
        pinned_right: role == Role::Output,
        sends: vec![],
        chain: ChainPreset::default(),
    }
}
pub fn send(destination: u32) -> SendPreset {
    SendPreset {
        destination,
        gain: 1.,
        mute: false,
        tap: Tap::Post,
    }
}

pub fn initial() -> SessionPreset {
    let mut input = channel(1, Role::Input, "Input");
    input.sends.push(send(3));
    SessionPreset {
        schema_version: 1,
        channels: vec![
            input,
            channel(2, Role::Group, "Bus 1"),
            channel(3, Role::Output, "Master"),
        ],
    }
}

/// Minimal blank scene with a single clean `Master` output bus.
pub fn empty_session() -> SessionPreset {
    SessionPreset {
        schema_version: 1,
        channels: vec![channel(1, Role::Output, "Master")],
    }
}

// Stable IDs keep device assignments independent of visual order.
fn node(session: &SessionPreset, c: &ChannelPreset) -> NodeId {
    let i = session
        .channels
        .iter()
        .filter(|other| other.role == c.role && other.id < c.id)
        .count();
    match c.role {
        Role::Input => ChannelId(i).into(),
        Role::Group => BusId::Group(i).into(),
        Role::Output => BusId::Output(i).into(),
    }
}

// Offline validation needs insert positions without loading third-party code.
struct OfflineSlot;
impl astral_engine::AudioPlugin for OfflineSlot {
    fn prepare(&mut self, _: u32, _: usize) {}
    fn process(&mut self, _: &mut [f32], _: &mut [f32]) {}
    fn reset(&mut self) {}
    fn latency_samples(&self) -> usize {
        0
    }
}

fn graph(session: &SessionPreset, rate: u32, block: usize) -> ResultGraph {
    let chains = |role| {
        let mut channels: Vec<_> = session.channels.iter().filter(|c| c.role == role).collect();
        channels.sort_by_key(|c| c.id);
        channels
            .into_iter()
            .map(|c| {
                FxChain::new(
                    c.chain
                        .slots
                        .iter()
                        .map(|_| FxSlot::new(OfflineSlot))
                        .collect(),
                    rate,
                    block,
                )
            })
            .collect::<std::result::Result<Vec<_>, _>>()
    };
    Ok(MixerGraph::with_groups(
        chains(Role::Input)?,
        chains(Role::Group)?,
        chains(Role::Output)?,
        DEFAULT_MAX_PDC,
    )?)
}
type ResultGraph = std::result::Result<(MixerControl, MixerGraph), LiveError>;

fn routes(session: &SessionPreset) -> Result<Vec<Route>> {
    let mut routes = vec![];
    for (i, c) in session.channels.iter().enumerate() {
        if session.channels[..i].iter().any(|x| x.id == c.id) {
            return Err("Duplicate channel ID".into());
        }
        for (j, s) in c.sends.iter().enumerate() {
            if c.sends[..j].iter().any(|x| x.destination == s.destination) {
                return Err("Send already exists".into());
            }
            let target = session
                .channels
                .iter()
                .find(|x| x.id == s.destination)
                .ok_or("Unknown destination")?;
            let route = Route::between(
                node(session, c),
                node(session, target),
                match s.tap {
                    Tap::Pre => SendTap::PreFader,
                    Tap::Post => SendTap::PostFader,
                },
            );
            route.send.set_gain(s.gain);
            route.send.set_mute(s.mute);
            routes.push(route);
        }
    }
    Ok(routes)
}

fn send_handles(session: &SessionPreset, routes: &[Route]) -> HashMap<(u32, u32), Arc<Fader>> {
    session
        .channels
        .iter()
        .flat_map(|c| c.sends.iter().map(move |s| (c.id, s.destination)))
        .zip(routes.iter().map(|r| Arc::clone(&r.send)))
        .collect()
}
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct LatencyInfo {
    pub sample_rate: u32,
    pub buffer_size: u32,
    pub buffer_latency_ms: f32,
    pub pdc_latency_samples: u32,
    pub pdc_latency_ms: f32,
    pub total_latency_ms: f32,
}

pub fn compute_latency(
    sample_rate: u32,
    buffer_size: u32,
    pdc_latency_samples: u32,
) -> LatencyInfo {
    if sample_rate == 0 {
        return LatencyInfo {
            sample_rate: 0,
            buffer_size,
            buffer_latency_ms: 0.0,
            pdc_latency_samples,
            pdc_latency_ms: 0.0,
            total_latency_ms: 0.0,
        };
    }
    let sr = sample_rate as f32;
    let buffer_latency_ms = (buffer_size as f32 / sr) * 1000.0;
    let pdc_latency_ms = (pdc_latency_samples as f32 / sr) * 1000.0;
    LatencyInfo {
        sample_rate,
        buffer_size,
        buffer_latency_ms,
        pdc_latency_samples,
        pdc_latency_ms,
        total_latency_ms: buffer_latency_ms + pdc_latency_ms,
    }
}

pub fn channel_input_source(role: Role, binding: Option<&str>) -> InputSource {
    match (role, binding) {
        (_, Some("")) => InputSource::None,
        (_, Some("__default__")) => InputSource::Default,
        (_, Some(name)) => InputSource::Device(name.to_owned()),
        (Role::Input, None) => InputSource::Default,
        (Role::Group | Role::Output, None) => InputSource::None,
    }
}

/// Output buses follow the system default unless explicitly bound or silenced.
pub fn channel_output_source(role: Role, binding: Option<&str>) -> OutputSource {
    match (role, binding) {
        (Role::Input | Role::Group, _) | (_, Some("")) => OutputSource::None,
        (_, None | Some("__default__")) => OutputSource::Default,
        (_, Some(name)) => OutputSource::Device(name.to_owned()),
    }
}

/// Human-readable device label persisted with each Output strip.
pub fn output_label(source: &OutputSource) -> String {
    match source {
        OutputSource::Default => "Default output".into(),
        OutputSource::None => "None".into(),
        OutputSource::Device(name) => name.clone(),
    }
}

/// True when any active channel follows the OS default device matching `change`.
/// Input channels currently overridden by an enabled virtual cable ignore default-input changes.
pub fn default_device_rebind_needed(
    session: &SessionPreset,
    devices: &HashMap<u32, Device>,
    change: astral_io::default_watch::DefaultChange,
) -> bool {
    if change.is_empty() {
        return false;
    }
    session.channels.iter().any(|c| {
        if change.input {
            let cable_override = c.role == Role::Input
                && devices
                    .get(&c.id)
                    .is_some_and(|d| d.expose_as_virtual_device && d.virtual_cable_id.is_some());
            if !cable_override
                && channel_input_source(c.role, c.input_device.as_deref()) == InputSource::Default
            {
                return true;
            }
        }
        change.output
            && channel_output_source(c.role, c.output_device.as_deref()) == OutputSource::Default
    })
}

fn append_monitor_routes(routes: &mut Vec<Route>, output_count: usize) {
    for i in 0..output_count {
        routes.push(Route::between(
            BusId::Output(i),
            BusId::Output(output_count + i),
            SendTap::PostFader,
        ));
    }
}

fn map_monitor_output_ids<'a>(
    output_ids: &'a [u32],
    indices: &'a [usize],
) -> impl Iterator<Item = u32> + 'a {
    let offset = output_ids.len();
    indices
        .iter()
        .filter_map(move |&idx| idx.checked_sub(offset))
        .filter_map(|idx| output_ids.get(idx).copied())
}

fn shadow_is_muted(monitor_enabled: bool, follow_monitor: bool) -> bool {
    !monitor_enabled && follow_monitor
}

fn set_shadow_mute(
    control: &MixerControl,
    output_count: usize,
    monitor_enabled: bool,
    follow_monitor: &[bool],
) {
    for (i, bus) in control.buses.iter().skip(output_count).enumerate() {
        let follows = follow_monitor.get(i).copied().unwrap_or(true);
        bus.fader
            .set_mute(shadow_is_muted(monitor_enabled, follows));
    }
}

mod recovery;
pub struct Audio {
    recovery: recovery::Recovery,
    reroute_pending: bool,
    pub sidechains: HashMap<(u32, usize), u32>,
    pub slot_ids: HashMap<(u32, usize), u32>,
    next_slot_id: u32,
    pub sandbox_vst3: bool,
    pub audio_backend: AudioBackend,
    pub asio_device: Option<String>,
    pub cues_enabled: bool,
    pub cue_volume_db: f32,
    pub cue_cache: CueCache,
    pub devices: HashMap<u32, Device>,
    pub live: Option<LiveStream>,
    pub missing: HashMap<(u32, usize), String>,
    pub missing_inputs: HashSet<u32>,
    pub missing_outputs: HashSet<u32>,
    pub safety_limiter: bool,
    pub monitor_enabled: bool,
    monitor_outputs: usize,
    monitor_output_ids: Vec<u32>,
    slots: HashMap<(u32, usize), (Arc<SlotControls>, Editor)>,
    editing: Option<((u32, usize), Arc<SlotControls>, Editor)>,
    pub sends: HashMap<(u32, u32), Arc<Fader>>,
}

impl Default for Audio {
    fn default() -> Self {
        Self {
            reroute_pending: false,
            sidechains: HashMap::new(),
            slot_ids: HashMap::new(),
            next_slot_id: 1,
            recovery: Default::default(),
            sandbox_vst3: false,
            audio_backend: AudioBackend::Wasapi,
            asio_device: None,
            cues_enabled: true,
            cue_volume_db: DEFAULT_CUE_VOLUME_DB,
            cue_cache: CueCache::default(),
            devices: HashMap::new(),
            live: None,
            missing: HashMap::new(),
            missing_inputs: HashSet::new(),
            missing_outputs: HashSet::new(),
            safety_limiter: true,
            monitor_enabled: true,
            monitor_outputs: 0,
            monitor_output_ids: Vec::new(),
            slots: HashMap::new(),
            editing: None,
            sends: HashMap::new(),
        }
    }
}

impl Audio {
    pub fn control(&self, session: &SessionPreset, c: &ChannelPreset) -> Option<&NodeControl> {
        let control = &self.live.as_ref()?.control;
        Some(lookup(control, node(session, c)))
    }
}
pub fn channel_mode(mode: SignalMode) -> ChannelMode {
    match mode {
        SignalMode::Stereo => ChannelMode::Stereo,
        SignalMode::Left => ChannelMode::Left,
        SignalMode::Right => ChannelMode::Right,
        SignalMode::Mono => ChannelMode::Mono,
    }
}
fn lookup(control: &MixerControl, id: NodeId) -> &NodeControl {
    match id {
        NodeId::Input(ChannelId(i)) => &control.strips[i],
        NodeId::Bus(BusId::Group(i)) => &control.groups[i],
        NodeId::Bus(BusId::Output(i)) => &control.buses[i],
    }
}
impl Audio {
    fn key_routes(&self, session: &SessionPreset, live: bool) -> Vec<SidechainRoute> {
        let mut keys = Vec::new();
        if self.sidechains.is_empty() {
            return keys;
        }
        for c in &session.channels {
            let mut slot = 0;
            for j in 0..c.chain.slots.len() {
                let key = (c.id, j);
                if live && !self.slots.contains_key(&key) {
                    continue;
                }
                if let Some(&id) = self.sidechains.get(&key)
                    && (!live || self.has_sidechain(key))
                    && let Some(src) = session.channels.iter().find(|x| x.id == id)
                {
                    keys.push(SidechainRoute {
                        source: node(session, src),
                        destination: node(session, c),
                        slot,
                    });
                }
                slot += 1;
            }
        }
        keys
    }

    pub fn validate_sources(&self, session: &SessionPreset) -> Result {
        if !self.sidechains.is_empty() {
            graph(session, 48000, 1)?
                .0
                .route_with_sidechains(routes(session)?, self.key_routes(session, false))?;
        }
        Ok(())
    }
    pub fn route(&mut self, session: &SessionPreset) -> Result {
        let mut routes = routes(session)?;
        let handles = send_handles(session, &routes);
        let keys = self.key_routes(session, self.live.is_some());
        // A missing or sandboxed insert can become active on the next load.
        // Keep the persisted graph valid even while those keys are dormant.
        if self.live.is_some() && keys.len() != self.sidechains.len() {
            self.validate_sources(session)?;
        }
        if let Some(stream) = &mut self.live {
            append_monitor_routes(&mut routes, self.monitor_outputs);
            stream.control.route_with_sidechains(routes, keys)?;
        } else {
            graph(session, 48000, 1)?
                .0
                .route_with_sidechains(routes, keys)?;
        }
        self.reroute_pending = false;
        self.sends = handles;
        Ok(())
    }
    fn cable_routes(
        &self,
        session: &SessionPreset,
        change: Option<(u32, &Device)>,
    ) -> Result<CableRoutes> {
        let mut routes = CableRoutes::default();
        for c in &session.channels {
            let device = change
                .filter(|(id, _)| *id == c.id)
                .map(|(_, d)| d)
                .or_else(|| self.devices.get(&c.id));
            if let Some(d) = device
                && let Some(index) = d.virtual_cable_id
            {
                routes.bind(index, node(session, c), d.expose_as_virtual_device)?;
            }
        }
        Ok(routes)
    }

    pub fn set_device(&mut self, session: &mut SessionPreset, id: u32, device: Device) -> Result {
        let routes = self.cable_routes(session, Some((id, &device)))?;
        if let Some(stream) = &mut self.live {
            match stream.route_cables(routes) {
                Err(astral_io::live::CableError::Rate) => {
                    // The first live assignment can require changing the graph clock.
                    self.stop()?;
                    if let Err(error) = self.start_with_routes(session, routes) {
                        self.start(session)?;
                        return Err(error);
                    }
                }
                result => result?,
            }
        }
        self.devices.insert(id, device);
        Ok(())
    }

    pub fn follow_monitor(&self, id: u32) -> bool {
        self.devices.get(&id).is_none_or(|d| d.follow_monitor)
    }

    pub fn set_monitor_enabled(&mut self, enabled: bool) {
        self.monitor_enabled = enabled;
        if let Some(stream) = &self.live {
            let flags: Vec<bool> = self
                .monitor_output_ids
                .iter()
                .map(|&id| self.follow_monitor(id))
                .collect();
            set_shadow_mute(&stream.control, self.monitor_outputs, enabled, &flags);
        }
    }

    pub fn set_output_follow_monitor(&mut self, id: u32, follow: bool) {
        self.devices.entry(id).or_default().follow_monitor = follow;
        // Toggle only this output's shadow bus so live cables/sends/VST3 stay uninterrupted.
        if let Some(stream) = &self.live
            && let Some(idx) = self
                .monitor_output_ids
                .iter()
                .position(|&out_id| out_id == id)
            && let Some(bus) = stream.control.buses.get(self.monitor_outputs + idx)
        {
            bus.fader
                .set_mute(shadow_is_muted(self.monitor_enabled, follow));
        }
    }

    pub fn set_cue_config(&mut self, enabled: bool, volume_db: f32) {
        self.cues_enabled = enabled;
        self.cue_volume_db = volume_db;
        if let Some(stream) = &self.live {
            stream.set_cue_config(enabled, volume_db);
        }
    }

    pub fn trigger_cue(&mut self, clip: astral_io::cues::CueClip) -> Result {
        let Some(stream) = &mut self.live else {
            return Err("Start the engine to preview sound cues".into());
        };
        stream.trigger_cue(clip).map_err(Into::into)
    }

    pub fn stop(&mut self) -> Result {
        self.recovery.cancel(self.editing.as_ref().map(|e| e.0));
        self.monitor_outputs = 0;
        self.monitor_output_ids.clear();
        self.missing_inputs.clear();
        self.missing_outputs.clear();
        if let Some(stream) = self.live.take() {
            stream.stop()?;
        }
        Ok(())
    }

    pub fn start(&mut self, session: &mut SessionPreset) -> Result {
        self.start_with_routes(session, self.cable_routes(session, None)?)
    }

    fn start_with_routes(&mut self, session: &mut SessionPreset, cables: CableRoutes) -> Result {
        let routes = routes(session)?;
        self.sends = send_handles(session, &routes);
        let collect_role = |role: Role| {
            let mut list: Vec<_> = session
                .channels
                .iter()
                .filter(|c| c.role == role)
                .map(|c| (c.id, c.input_device.clone()))
                .collect();
            list.sort_by_key(|(id, _)| *id);
            let ids: Vec<u32> = list.iter().map(|(id, _)| *id).collect();
            let sources: Vec<InputSource> = list
                .iter()
                .map(|(_, binding)| channel_input_source(role, binding.as_deref()))
                .collect();
            (ids, sources)
        };
        let (input_ids, input_sources) = collect_role(Role::Input);
        let (group_ids, group_sources) = collect_role(Role::Group);
        let mut outputs: Vec<_> = session
            .channels
            .iter()
            .filter(|c| c.role == Role::Output)
            .collect();
        outputs.sort_by_key(|c| c.id);
        let output_ids: Vec<u32> = outputs.iter().map(|c| c.id).collect();
        let output_count = output_ids.len();
        let follow_flags: Vec<bool> = output_ids
            .iter()
            .map(|&id| self.follow_monitor(id))
            .collect();
        // Real output buses feed virtual cables post-fader while shadow buses
        // own physical sinks so toggling Monitor never drops cable audio.
        let output_sources: Vec<OutputSource> =
            std::iter::repeat_n(OutputSource::None, output_count)
                .chain(
                    outputs
                        .iter()
                        .map(|c| channel_output_source(c.role, c.output_device.as_deref())),
                )
                .collect();
        let mut live_routes = routes;
        append_monitor_routes(&mut live_routes, output_count);
        let asio_device = self.asio_device.clone();
        let stream = LiveStream::start_with_backend(
            BLOCK,
            self.audio_backend,
            asio_device.as_deref(),
            input_sources,
            group_sources,
            output_sources,
            cables,
            |rate, n| {
                self.slots.clear();
                let mut chains = |role| {
                    let mut channels: Vec<_> = session
                        .channels
                        .iter_mut()
                        .filter(|c| c.role == role)
                        .collect();
                    channels.sort_by_key(|c| c.id);
                    channels
                        .into_iter()
                        .map(|c| self.chain(c, rate, n))
                        .collect::<std::result::Result<Vec<_>, _>>()
                };
                let mut output_chains = chains(Role::Output)?;
                for _ in 0..output_count {
                    output_chains.push(FxChain::new(vec![], rate, n)?);
                }
                let (mut ctrl, graph) = MixerGraph::with_groups(
                    chains(Role::Input)?,
                    chains(Role::Group)?,
                    output_chains,
                    DEFAULT_MAX_PDC,
                )?;
                for c in &session.channels {
                    let control = lookup(&ctrl, node(session, c));
                    control.fader.set_gain(c.gain);
                    control.fader.set_mute(c.mute);
                    control.set_solo(c.solo);
                    control.set_fx_bypass(c.fx_bypass);
                    control.set_pan(c.pan);
                    control.set_mode(channel_mode(c.signal_mode));
                }
                set_shadow_mute(&ctrl, output_count, self.monitor_enabled, &follow_flags);
                ctrl.set_safety_limiter(self.safety_limiter);
                ctrl.route_with_sidechains(live_routes.clone(), self.key_routes(session, true))?;
                Ok((ctrl, graph))
            },
        )?;
        stream.set_cue_config(self.cues_enabled, self.cue_volume_db);
        self.missing_inputs = stream
            .missing_inputs
            .iter()
            .filter_map(|&idx| input_ids.get(idx).copied())
            .chain(
                stream
                    .missing_groups
                    .iter()
                    .filter_map(|&idx| group_ids.get(idx).copied()),
            )
            .collect();
        self.missing_outputs =
            map_monitor_output_ids(&output_ids, &stream.missing_outputs).collect();
        self.monitor_outputs = output_count;
        self.monitor_output_ids = output_ids;
        self.reroute_pending = false;
        self.live = Some(stream);
        Ok(())
    }
    /// Mark output buses (by role-ordered index) whose device failed while running.
    pub fn mark_failed_outputs(&mut self, session: &SessionPreset, failed: &[usize]) {
        let mut ids: Vec<u32> = session
            .channels
            .iter()
            .filter(|c| c.role == Role::Output)
            .map(|c| c.id)
            .collect();
        ids.sort_unstable();
        self.missing_outputs
            .extend(map_monitor_output_ids(&ids, failed));
    }
    pub fn has_sidechain(&self, key: (u32, usize)) -> bool {
        match self.slots.get(&key) {
            Some((_, Editor::Vst3(_, true) | Editor::Clap(_, true))) => true,
            Some((_, Editor::Sandbox(handle))) => handle.has_sidechain(),
            _ => false,
        }
    }

    pub fn slot_id(&self, ch_id: u32, j: usize) -> Option<u32> {
        self.slot_ids.get(&(ch_id, j)).copied()
    }

    pub fn slot_index(&self, ch_id: u32, slot_id: u32) -> Option<usize> {
        self.slot_ids
            .iter()
            .find_map(|(&(ch, j), &id)| (ch == ch_id && id == slot_id).then_some(j))
    }

    pub fn ensure_slot_ids(&mut self, session: &SessionPreset) {
        let mut used: HashSet<u32> = self.slot_ids.values().copied().collect();
        for c in &session.channels {
            for j in 0..c.chain.slots.len() {
                if let std::collections::hash_map::Entry::Vacant(entry) =
                    self.slot_ids.entry((c.id, j))
                {
                    let mut id = self.next_slot_id.max(1);
                    while used.contains(&id) {
                        id = id.saturating_add(1);
                    }
                    self.next_slot_id = id.saturating_add(1);
                    used.insert(id);
                    entry.insert(id);
                }
            }
        }
    }

    pub fn shift_sources(&mut self, id: u32, at: usize, insert: bool) {
        if self.sidechains.is_empty() && self.slot_ids.is_empty() {
            return;
        }
        if !self.sidechains.is_empty() {
            self.reroute_pending = true;
            self.sidechains = self
                .sidechains
                .drain()
                .filter_map(|((ch, j), source)| {
                    if ch != id || j < at {
                        return Some(((ch, j), source));
                    }
                    if !insert && j == at {
                        return None;
                    }
                    Some(((ch, if insert { j + 1 } else { j - 1 }), source))
                })
                .collect();
        }
        if !self.slot_ids.is_empty() {
            self.slot_ids = self
                .slot_ids
                .drain()
                .filter_map(|((ch, j), sid)| {
                    if ch != id || j < at {
                        return Some(((ch, j), sid));
                    }
                    if !insert && j == at {
                        return None;
                    }
                    Some(((ch, if insert { j + 1 } else { j - 1 }), sid))
                })
                .collect();
        }
    }

    pub fn sandbox(&self, key: (u32, usize)) -> Option<&astral_vst_host::insert::Handle> {
        let (_, Editor::Sandbox(handle)) = self.slots.get(&key)? else {
            return None;
        };
        Some(handle)
    }
    pub fn take_editor_error(&self) -> Option<String> {
        self.slots.values().find_map(|(_, editor)| match editor {
            Editor::Sandbox(handle) => handle.take_editor_error(),
            _ => None,
        })
    }
    pub fn sync_sandboxes(&mut self, session: &mut SessionPreset) -> (bool, bool) {
        let mut changed = self.finish_reloads(session);
        let mut dirty = false;
        if self.live.is_some() {
            for channel in &mut session.channels {
                for (j, slot) in channel.chain.slots.iter_mut().enumerate() {
                    let Some(handle) = self.sandbox((channel.id, j)) else {
                        continue;
                    };
                    if !handle.take_changed() {
                        continue;
                    }
                    changed = true;
                    if let Some(data) = handle.cached_state()
                        && (slot.component_state.as_ref() != Some(&data.component_state)
                            || slot.controller_state != data.controller_state)
                    {
                        slot.component_state = Some(data.component_state.clone());
                        slot.controller_state.clone_from(&data.controller_state);
                        dirty = true;
                    }
                }
            }
        }
        (changed, dirty)
    }
    pub fn begin_edit(
        &mut self,
        key: (u32, usize),
        slot: &mut PresetSlot,
    ) -> Result<(Editor, u32, usize)> {
        if matches!(self.slots.get(&key), Some((_, Editor::Sandbox(_)))) && self.live.is_some()
            || self.live.is_none()
                && self.sandbox_vst3
                && slot.format == astral_plugin_host::PluginFormat::Vst3
        {
            return Err("Start the engine to open a sandbox editor".into());
        }
        let (controls, editor, rate) = if let Some(live) = &self.live {
            let (controls, editor) = self.slots.get(&key).ok_or("Missing live slot")?.clone();
            controls.set_keep_active(true);
            (controls, editor, live.sample_rate)
        } else {
            let (plugin, editor) = instantiate(slot, false, false)?;
            let effect = FxSlot::from_boxed(plugin);
            effect.controls.set_keep_active(true);
            (Arc::clone(&effect.controls), editor, 48000)
        };
        self.editing = Some((key, controls, editor.clone()));
        Ok((editor, rate, BLOCK as usize))
    }
    pub fn editing_editor(&self) -> Option<Editor> {
        self.editing.as_ref().map(|(_, _, editor)| editor.clone())
    }
    pub fn end_edit(&mut self) {
        if let Some((_, controls, _)) = self.editing.take() {
            controls.set_keep_active(false);
        }
    }
    pub fn sync_slot(&self, key: (u32, usize), slot: &PresetSlot) {
        if let Some((ctrl, _)) = self.slots.get(&key) {
            ctrl.set_bypass(slot.bypass);
            ctrl.set_wet_dry(slot.wet_dry);
        }
    }
    pub fn publish(&mut self, session: &mut SessionPreset, affected: &[usize]) -> Result {
        let Some(rate) = self.live.as_ref().map(|l| l.sample_rate) else {
            return Ok(());
        };
        for &i in affected {
            let c = &session.channels[i];
            self.recovery.forget(c.id);
            self.slots.retain(|(id, _), _| *id != c.id);
            let ctrl = self.control(session, c).ok_or("Offline")?;
            ctrl.fader.set_gain(c.gain);
            ctrl.fader.set_mute(c.mute);
            ctrl.set_solo(c.solo);
            ctrl.set_fx_bypass(c.fx_bypass);
            ctrl.set_pan(c.pan);
            ctrl.set_mode(channel_mode(c.signal_mode));
            let publisher = ctrl.fx.publisher();
            publisher.publish(Arc::new(self.chain(
                &mut session.channels[i],
                rate,
                BLOCK as usize,
            )?))?;
        }
        self.reroute_pending |= !self.sidechains.is_empty();
        self.service_routes(session)
    }

    pub fn service_routes(&mut self, session: &SessionPreset) -> Result {
        let Some(live) = &mut self.live else {
            return Ok(());
        };
        live.control.service();
        // Chain swaps and routing share a single plan queue. Retry after the
        // callback consumes the swap and the new slot counts are available.
        if self.reroute_pending
            && let Err(err) = self.route(session)
        {
            if matches!(
                err.downcast_ref::<RoutingError>(),
                Some(RoutingError::Busy | RoutingError::InvalidRoute)
            ) {
                return Ok(());
            }
            self.reroute_pending = false;
            return Err(err);
        }
        Ok(())
    }
    fn load_insert(
        &self,
        slot: &mut PresetSlot,
        rate: u32,
        n: usize,
    ) -> Result<crate::chain::Loaded> {
        #[cfg(windows)]
        if self.sandbox_vst3 && slot.format == astral_plugin_host::PluginFormat::Vst3 {
            let binary = std::env::current_exe()?.with_file_name("astral-vst-host.exe");
            let plugin = astral_vst_host::insert::Insert::load(&binary, slot, rate, n)
                .map_err(|err| format!("Sandbox VST3 load failed: {err}"))?;
            let handle = plugin.handle();
            return Ok((Box::new(plugin), Editor::Sandbox(handle)));
        }
        instantiate(slot, false, false)
    }
    fn chain(
        &mut self,
        c: &mut ChannelPreset,
        rate: u32,
        n: usize,
    ) -> std::result::Result<FxChain, astral_engine::ChainError> {
        let id = c.id;
        let shared = self.sandbox_vst3
            && c.chain
                .slots
                .iter()
                .any(|s| s.format == astral_plugin_host::PluginFormat::Vst3);
        let mut fx = vec![];
        for (j, slot) in c.chain.slots.iter_mut().enumerate() {
            let key = (id, j);
            if self.missing.contains_key(&key) {
                continue;
            }
            if let Some((editing, controls, editor)) = &self.editing
                && *editing == key
            {
                let effect = controls.resume().ok_or(astral_engine::ChainError::Shared)?;
                self.slots
                    .insert(key, (Arc::clone(controls), editor.clone()));
                self.sync_slot(key, slot);
                fx.push(effect);
                continue;
            }
            match self.load_insert(slot, rate, n) {
                Ok((plugin, editor)) => {
                    let effect = if shared {
                        self.recovery.prepare(key, plugin, rate, n)
                    } else {
                        FxSlot::from_boxed(plugin)
                    };
                    self.slots
                        .insert(key, (Arc::clone(&effect.controls), editor));
                    self.sync_slot(key, slot);
                    fx.push(effect);
                }
                Err(e) => {
                    self.missing.insert(key, e.to_string());
                }
            }
        }

        FxChain::new(fx, rate, n)
    }
    fn resolve_missing(
        &mut self,
        session: &mut SessionPreset,
        index: &[PluginInfo],
        affected: &[usize],
    ) {
        for &i in affected {
            let c = &mut session.channels[i];
            self.missing.retain(|(id, _), _| *id != c.id);
            for (j, slot) in c.chain.slots.iter_mut().enumerate() {
                if slot.resolve(index) == Resolution::MissingPlugin {
                    self.missing
                        .insert((c.id, j), slot.path.display().to_string());
                }
            }
        }
    }
    pub fn refresh_offline_missing(&mut self, session: &SessionPreset) {
        let has_named_input = session.channels.iter().any(|c| {
            matches!(
                channel_input_source(c.role, c.input_device.as_deref()),
                InputSource::Device(_)
            )
        });
        let input_devs = has_named_input
            .then(|| astral_io::input_devices().ok())
            .flatten()
            .unwrap_or_default();
        let has_named_output = session.channels.iter().any(|c| {
            matches!(
                channel_output_source(c.role, c.output_device.as_deref()),
                OutputSource::Device(_)
            )
        });
        let output_devs = has_named_output
            .then(|| astral_io::output_devices().ok())
            .flatten()
            .unwrap_or_default();
        self.missing_inputs.clear();
        self.missing_outputs.clear();
        for c in &session.channels {
            if let InputSource::Device(name) =
                channel_input_source(c.role, c.input_device.as_deref())
                && !input_devs.iter().any(|d| d.id == name)
            {
                self.missing_inputs.insert(c.id);
            }
            if let OutputSource::Device(name) =
                channel_output_source(c.role, c.output_device.as_deref())
                && !output_devs.iter().any(|d| d.id == name)
            {
                self.missing_outputs.insert(c.id);
            }
        }
    }
    pub fn refresh(
        &mut self,
        session: &mut SessionPreset,
        index: &[PluginInfo],
        affected: &[usize],
    ) -> Result {
        self.resolve_missing(session, index, affected);
        self.publish(session, affected)
    }
    pub fn load(
        &mut self,
        session: &mut SessionPreset,
        target: Option<usize>,
        path: &Path,
        index: &[PluginInfo],
    ) -> Result {
        if let Some(i) = target {
            let chain = ChainPreset::load(path)?;
            let settings = serde_json::from_slice(&std::fs::read(path)?)?;
            let id = session.channels[i].id;
            let previous = self.sidechains.clone();
            let prev_ids = self.slot_ids.clone();
            let prev_next = self.next_slot_id;
            self.sidechains.retain(|&(ch, _), _| ch != id);
            self.slot_ids.retain(|&(ch, _), _| ch != id);
            self.read_sources(session, id, &settings);
            let old = std::mem::replace(&mut session.channels[i].chain, chain);
            if let Err(e) = self.validate_sources(session) {
                self.sidechains = previous;
                self.slot_ids = prev_ids;
                self.next_slot_id = prev_next;
                session.channels[i].chain = old;
                return Err(e);
            }
            self.ensure_slot_ids(session);
            self.reroute_pending |= !previous.is_empty();
            return self.refresh(session, index, &[i]);
        }
        let next = SessionPreset::load(path)?;
        let extra: DeviceSettings = serde_json::from_slice(&std::fs::read(path)?)?;
        let mut audio = Audio {
            sandbox_vst3: self.sandbox_vst3,
            safety_limiter: self.safety_limiter,
            monitor_enabled: self.monitor_enabled,
            ..Default::default()
        };
        for (channel, settings) in next.channels.iter().zip(&extra.channels) {
            audio.read_sources(&next, channel.id, &settings.chain);
        }
        audio.ensure_slot_ids(&next);
        audio.route(&next)?;
        audio.devices = next
            .channels
            .iter()
            .zip(extra.channels)
            .map(|(c, d)| (c.id, d.device))
            .collect();
        audio.cable_routes(&next, None)?;
        // Validate the replacement before touching the active audio stream.
        let was_live = if let Some(stream) = self.live.take() {
            self.monitor_outputs = 0;
            stream.stop()?;
            true
        } else {
            false
        };
        *self = audio;
        *session = next;
        let all: Vec<usize> = (0..session.channels.len()).collect();
        if was_live {
            self.resolve_missing(session, index, &all);
            self.start(session)?;
            return Ok(());
        }
        self.refresh(session, index, &all)
    }
}

pub fn move_channel_index(len: usize, from: usize, target: usize, after: bool) -> Option<usize> {
    if len == 0 || from >= len || target >= len {
        return None;
    }
    let raw = target + usize::from(after);
    let dest = if from < raw { raw - 1 } else { raw };
    Some(dest.min(len - 1))
}

pub fn move_channel(session: &mut SessionPreset, from: usize, target: usize, after: bool) -> bool {
    let Some(dest) = move_channel_index(session.channels.len(), from, target, after) else {
        return false;
    };
    let target_pinned = session.channels[target].pinned_right;
    let mut moved = session.channels.remove(from);
    moved.pinned_right = target_pinned;
    session.channels.insert(dest, moved);
    true
}

pub fn move_slot(session: &mut SessionPreset, from: usize, j: usize, to: usize, at: usize) {
    let slot = session.channels[from].chain.slots.remove(j);
    let slots = &mut session.channels[to].chain.slots;
    slots.insert(at.min(slots.len()), slot);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_targets_and_slot_moves() -> Result {
        let mut s = initial();
        let mut audio = Audio::default();
        let mut slot = PresetSlot::new(&PluginInfo {
            format: astral_plugin_host::PluginFormat::Clap,
            id: "absent".into(),
            name: "Missing effect".into(),
            vendor: String::new(),
            path: "absent.clap".into(),
        });
        slot.state = Some(vec![255, 0, 3]);
        slot.bypass = true;
        slot.wet_dry = 0.25;
        let path = std::env::temp_dir().join(format!("drop-{}.astral", std::process::id()));
        let chain = ChainPreset {
            schema_version: 1,
            slots: vec![slot.clone()],
        };
        chain.save(&path)?;
        assert!(audio.load(&mut s, None, &path, &[]).is_err());
        assert_eq!(s, initial());
        audio.load(&mut s, Some(1), &path, &[])?;
        assert!(audio.missing.contains_key(&(2, 0)));
        move_slot(&mut s, 1, 0, 0, 0);
        assert_eq!(s.channels[0].chain, chain);
        assert!(s.channels[1].chain.slots.is_empty());
        s.channels.reverse();
        s.save(&path)?;
        let mut next = initial();
        audio.load(&mut next, None, &path, &[])?;
        assert_eq!(s, next);
        assert!(audio.missing.contains_key(&(1, 0)));
        std::fs::remove_file(path)?;
        Ok(())
    }
    #[test]
    fn sends_follow_ids_after_reorder() -> Result {
        let mut s = initial();
        s.channels[0].sends = vec![SendPreset {
            tap: Tap::Pre,
            gain: 0.5,
            ..send(2)
        }];
        s.channels[0].mute = true;
        s.channels[1].sends.push(send(3));
        s.channels.reverse();
        let (mut ctrl, mut mixer) = graph(&s, 48000, 4)?;
        ctrl.route(routes(&s)?)?;
        ctrl.strips[0].fader.set_mute(true);
        let (left, right) = mixer.input(0).ok_or("input")?;
        left.fill(1.);
        right.fill(-1.);
        mixer.process(4)?;
        let (left, right) = mixer.output(0).ok_or("output")?;
        assert_eq!(left, &[0.5; 4]);
        assert_eq!(right, &[-0.5; 4]);
        Ok(())
    }
    #[test]
    fn reorder_and_feedback() -> Result {
        let mut s = initial();
        let mut audio = Audio::default();
        s.channels[1].sends.push(send(1));
        s.channels.rotate_left(1);
        audio.route(&s)?;
        s.channels[1].sends.push(send(2));
        assert!(audio.route(&s).is_err());
        Ok(())
    }
    #[test]
    fn monitor_mute_silences_shadow_output_without_muting_cable_bus() -> Result {
        let s = initial();
        let mut live_routes = routes(&s)?;
        let output_count = 1;
        append_monitor_routes(&mut live_routes, output_count);
        let (mut ctrl, mut mixer) = MixerGraph::with_groups(
            vec![FxChain::new(vec![], 48000, 4)?],
            vec![FxChain::new(vec![], 48000, 4)?],
            vec![
                FxChain::new(vec![], 48000, 4)?,
                FxChain::new(vec![], 48000, 4)?,
            ],
            DEFAULT_MAX_PDC,
        )?;
        ctrl.route(live_routes)?;
        set_shadow_mute(&ctrl, output_count, true, &[true]);
        let (left, right) = mixer.input(0).ok_or("input")?;
        left.fill(0.5);
        right.fill(-0.5);
        mixer.process(4)?;
        assert_eq!(
            mixer.output(0).ok_or("real")?,
            (&[0.5; 4][..], &[-0.5; 4][..])
        );
        assert_eq!(
            mixer.output(1).ok_or("shadow")?,
            (&[0.5; 4][..], &[-0.5; 4][..])
        );

        // Muting monitor keeps the real output bus (and Virtual Mic capture) live.
        set_shadow_mute(&ctrl, output_count, false, &[true]);
        let (left, right) = mixer.input(0).ok_or("input")?;
        left.fill(0.5);
        right.fill(-0.5);
        mixer.process(4)?;
        assert_eq!(
            mixer.output(0).ok_or("real")?,
            (&[0.5; 4][..], &[-0.5; 4][..])
        );
        assert_eq!(
            mixer.output(1).ok_or("shadow")?,
            (&[0.; 4][..], &[0.; 4][..])
        );
        assert_eq!(ctrl.pdc_latency_samples(), 0);

        // Missing/failed device indices map from shadow buses back to real IDs.
        let ids = [30, 40];
        let mapped: Vec<u32> = map_monitor_output_ids(&ids, &[0, 2, 3, 4]).collect();
        assert_eq!(mapped, vec![30, 40]);

        // Solo on an input still passes through real and shadow output buses.
        set_shadow_mute(&ctrl, output_count, true, &[true]);
        ctrl.strips[0].set_solo(true);
        let (left, right) = mixer.input(0).ok_or("input")?;
        left.fill(0.25);
        right.fill(-0.25);
        mixer.process(4)?;
        assert_eq!(
            mixer.output(0).ok_or("real")?,
            (&[0.25; 4][..], &[-0.25; 4][..])
        );
        assert_eq!(
            mixer.output(1).ok_or("shadow")?,
            (&[0.25; 4][..], &[-0.25; 4][..])
        );
        Ok(())
    }

    #[test]
    fn follow_monitor_keeps_independent_output_and_cables_active_when_monitor_off() -> Result {
        let mut s = initial();
        s.channels.push(channel(4, Role::Output, "Headphones"));
        s.channels[0].sends.push(send(4));
        let mut live_routes = routes(&s)?;
        let output_count = 2;
        append_monitor_routes(&mut live_routes, output_count);
        let (mut ctrl, mut mixer) = MixerGraph::with_groups(
            vec![FxChain::new(vec![], 48000, 4)?],
            vec![FxChain::new(vec![], 48000, 4)?],
            (0..4)
                .map(|_| FxChain::new(vec![], 48000, 4))
                .collect::<std::result::Result<Vec<_>, _>>()?,
            DEFAULT_MAX_PDC,
        )?;
        ctrl.route(live_routes)?;

        // Output 0 follows Monitor; Output 1 is independent (follow_monitor = false).
        set_shadow_mute(&ctrl, output_count, false, &[true, false]);
        let (left, right) = mixer.input(0).ok_or("input")?;
        left.fill(0.5);
        right.fill(-0.5);
        mixer.process(4)?;
        // Both real output buses remain active for Virtual Mic capture.
        assert_eq!(
            mixer.output(0).ok_or("real 0")?,
            (&[0.5; 4][..], &[-0.5; 4][..])
        );
        assert_eq!(
            mixer.output(1).ok_or("real 1")?,
            (&[0.5; 4][..], &[-0.5; 4][..])
        );
        // Only the output following Monitor is muted on its physical shadow sink.
        assert_eq!(
            mixer.output(2).ok_or("shadow 0")?,
            (&[0.; 4][..], &[0.; 4][..])
        );
        assert_eq!(
            mixer.output(3).ok_or("shadow 1")?,
            (&[0.5; 4][..], &[-0.5; 4][..])
        );

        // Enabling Monitor restores shadow 0 while shadow 1 remains unaffected.
        set_shadow_mute(&ctrl, output_count, true, &[true, false]);
        let (left, right) = mixer.input(0).ok_or("input")?;
        left.fill(0.5);
        right.fill(-0.5);
        mixer.process(4)?;
        assert_eq!(
            mixer.output(2).ok_or("shadow 0")?,
            (&[0.5; 4][..], &[-0.5; 4][..])
        );
        assert_eq!(
            mixer.output(3).ok_or("shadow 1")?,
            (&[0.5; 4][..], &[-0.5; 4][..])
        );
        Ok(())
    }

    #[test]
    fn default_device_rebind_checks_active_default_sources() {
        use astral_io::default_watch::DefaultChange;
        let render = DefaultChange {
            input: false,
            output: true,
        };
        let capture = DefaultChange {
            input: true,
            output: false,
        };
        let mut s = initial();
        let mut devices = HashMap::new();
        assert!(default_device_rebind_needed(&s, &devices, render));
        assert!(default_device_rebind_needed(&s, &devices, capture));
        assert!(!default_device_rebind_needed(
            &s,
            &devices,
            DefaultChange::NONE
        ));

        // Explicit devices ignore default-device notifications.
        s.channels[0].input_device = Some("USB Mic".into());
        s.channels[2].output_device = Some("Headphones".into());
        assert!(!default_device_rebind_needed(&s, &devices, render));
        assert!(!default_device_rebind_needed(&s, &devices, capture));

        // Virtual cable override on Input ignores default-input changes.
        s.channels[0].input_device = None;
        devices.insert(
            s.channels[0].id,
            Device {
                expose_as_virtual_device: true,
                virtual_cable_id: Some(0),
                ..Default::default()
            },
        );
        assert!(!default_device_rebind_needed(&s, &devices, capture));

        // Disabled cable falls back to hardware Default input.
        devices
            .get_mut(&s.channels[0].id)
            .unwrap()
            .expose_as_virtual_device = false;
        assert!(default_device_rebind_needed(&s, &devices, capture));

        // Group explicitly bound to Default input also triggers rebind on capture change.
        s.channels[0].input_device = Some("USB Mic".into());
        s.channels[1].input_device = Some("__default__".into());
        assert!(default_device_rebind_needed(&s, &devices, capture));
    }
}

fn default_true() -> bool {
    true
}

// Extend the v1 wire format locally. Plugin-host still validates all plugin blobs.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Device {
    pub expose_as_virtual_device: bool,
    pub virtual_cable_id: Option<u8>,
    pub virtual_device_name: Option<String>,
    #[serde(default = "default_true")]
    pub follow_monitor: bool,
}

impl Default for Device {
    fn default() -> Self {
        Self {
            expose_as_virtual_device: false,
            virtual_cable_id: None,
            virtual_device_name: None,
            follow_monitor: true,
        }
    }
}
#[derive(serde::Deserialize)]
struct DeviceSettings {
    channels: Vec<ChannelSettings>,
}
#[derive(serde::Deserialize)]
struct ChannelSettings {
    #[serde(flatten)]
    device: Device,
    chain: ChainSettings,
}
#[derive(serde::Deserialize)]
struct ChainSettings {
    slots: Vec<InsertSettings>,
}
#[derive(serde::Deserialize)]
struct InsertSettings {
    #[serde(default)]
    sidechain_source: Option<u32>,
    #[serde(default)]
    slot_id: Option<u32>,
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let tmp = path.with_extension(format!("tmp.{}.{stamp}", std::process::id()));
    let result = (|| {
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

pub fn restore_session(path: &Path, index: &[PluginInfo]) -> (SessionPreset, Audio) {
    if !path.exists() {
        return (initial(), Audio::default());
    }
    let mut session = initial();
    let mut audio = Audio::default();
    if let Err(err) = audio.load(&mut session, None, path, index) {
        eprintln!(
            "Failed to restore last session ({}): {err}; using default session",
            path.display()
        );
        return (initial(), Audio::default());
    }
    (session, audio)
}

impl Audio {
    fn read_sources(&mut self, session: &SessionPreset, id: u32, chain: &ChainSettings) {
        let mut used: HashSet<u32> = self.slot_ids.values().copied().collect();
        for (j, slot) in chain.slots.iter().enumerate() {
            if let Some(source) = slot.sidechain_source
                && session.channels.iter().any(|c| c.id == source)
            {
                self.sidechains.insert((id, j), source);
            }
            if let Some(sid) = slot.slot_id
                && sid > 0
                && used.insert(sid)
            {
                self.slot_ids.insert((id, j), sid);
                self.next_slot_id = self.next_slot_id.max(sid.saturating_add(1));
            }
        }
    }
    fn encode_sources(&self, c: &ChannelPreset, chain: &mut serde_json::Value) {
        for j in 0..c.chain.slots.len() {
            if let Some(source) = self.sidechains.get(&(c.id, j)) {
                chain["slots"][j]["sidechain_source"] = (*source).into();
            }
            if let Some(sid) = self.slot_ids.get(&(c.id, j)) {
                chain["slots"][j]["slot_id"] = (*sid).into();
            }
        }
    }
    pub fn save_chain(&self, c: &ChannelPreset, path: &Path) -> Result {
        let mut data = serde_json::to_value(&c.chain)?;
        self.encode_sources(c, &mut data);
        write_atomic(path, &serde_json::to_vec_pretty(&data)?)?;
        Ok(())
    }
    pub fn encode_session(&self, session: &SessionPreset) -> Result<Vec<u8>> {
        let mut data = serde_json::to_value(session)?;
        for (i, c) in session.channels.iter().enumerate() {
            self.encode_sources(c, &mut data["channels"][i]["chain"]);
            let d = self.devices.get(&c.id).cloned().unwrap_or_default();
            data["channels"][i]["expose_as_virtual_device"] = d.expose_as_virtual_device.into();
            data["channels"][i]["virtual_cable_id"] = d.virtual_cable_id.into();
            data["channels"][i]["virtual_device_name"] = d.virtual_device_name.into();
            data["channels"][i]["follow_monitor"] = d.follow_monitor.into();
        }
        Ok(serde_json::to_vec_pretty(&data)?)
    }

    pub fn save(&self, session: &SessionPreset, path: &Path) -> Result {
        let bytes = self.encode_session(session)?;
        write_atomic(path, &bytes)?;
        Ok(())
    }
}
