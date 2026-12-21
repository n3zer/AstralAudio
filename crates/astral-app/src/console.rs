use crate::chain::{Editor, instantiate};
use astral_engine::{FxChain, FxSlot, SlotControls, mixer::*};
use astral_io::live::{CableRoutes, InputSource, LiveError, LiveStream, OutputSource};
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

fn graph(session: &SessionPreset, rate: u32, block: usize) -> ResultGraph {
    let chains = |role| {
        session
            .channels
            .iter()
            .filter(|c| c.role == role)
            .map(|_| FxChain::new(vec![], rate, block))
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

pub struct Audio {
    pub devices: HashMap<u32, Device>,
    pub live: Option<LiveStream>,
    pub missing: HashMap<(u32, usize), String>,
    pub missing_inputs: HashSet<u32>,
    pub missing_outputs: HashSet<u32>,
    pub safety_limiter: bool,
    slots: HashMap<(u32, usize), (Arc<SlotControls>, Editor)>,
    editing: Option<((u32, usize), Arc<SlotControls>, Editor)>,
    pub sends: HashMap<(u32, u32), Arc<Fader>>,
}

impl Default for Audio {
    fn default() -> Self {
        Self {
            devices: HashMap::new(),
            live: None,
            missing: HashMap::new(),
            missing_inputs: HashSet::new(),
            missing_outputs: HashSet::new(),
            safety_limiter: true,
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
    pub fn route(&mut self, session: &SessionPreset) -> Result {
        let routes = routes(session)?;
        let handles = send_handles(session, &routes);
        if let Some(stream) = &mut self.live {
            stream.control.route(routes)?;
        } else {
            graph(session, 48000, 1)?.0.route(routes)?;
        }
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
                    if let Some(old) = self.live.take() {
                        old.stop()?;
                    }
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
        let output_sources: Vec<OutputSource> = outputs
            .iter()
            .map(|c| channel_output_source(c.role, c.output_device.as_deref()))
            .collect();
        let stream = LiveStream::start_with_cables(
            BLOCK,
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
                let (mut ctrl, graph) = MixerGraph::with_groups(
                    chains(Role::Input)?,
                    chains(Role::Group)?,
                    chains(Role::Output)?,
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
                ctrl.set_safety_limiter(self.safety_limiter);
                ctrl.route(routes.clone())?;
                Ok((ctrl, graph))
            },
        )?;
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
        self.missing_outputs = stream
            .missing_outputs
            .iter()
            .filter_map(|&idx| output_ids.get(idx).copied())
            .collect();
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
            .extend(failed.iter().filter_map(|&idx| ids.get(idx).copied()));
    }
    pub fn begin_edit(
        &mut self,
        key: (u32, usize),
        slot: &mut PresetSlot,
    ) -> Result<(Editor, u32, usize)> {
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
        if let Some(l) = &mut self.live {
            l.control.service();
        }
        Ok(())
    }
    fn chain(
        &mut self,
        c: &mut ChannelPreset,
        rate: u32,
        n: usize,
    ) -> std::result::Result<FxChain, astral_engine::ChainError> {
        let id = c.id;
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
            match instantiate(slot, false, false) {
                Ok((plugin, editor)) => {
                    let effect = FxSlot::from_boxed(plugin);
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
            session.channels[i].chain = ChainPreset::load(path)?;
            return self.refresh(session, index, &[i]);
        }
        let next = SessionPreset::load(path)?;
        let extra: DeviceSettings = serde_json::from_slice(&std::fs::read(path)?)?;
        let mut audio = Audio {
            safety_limiter: self.safety_limiter,
            ..Default::default()
        };
        audio.route(&next)?;
        audio.devices = next
            .channels
            .iter()
            .zip(extra.channels)
            .map(|(c, d)| (c.id, d))
            .collect();
        audio.cable_routes(&next, None)?;
        // Validate the replacement before touching the active audio stream.
        let was_live = if let Some(stream) = self.live.take() {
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
}

// Extend the v1 wire format locally. Plugin-host still validates all plugin blobs.
#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Device {
    pub expose_as_virtual_device: bool,
    pub virtual_cable_id: Option<u8>,
    pub virtual_device_name: Option<String>,
}
#[derive(serde::Deserialize)]
struct DeviceSettings {
    channels: Vec<Device>,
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
    pub fn encode_session(&self, session: &SessionPreset) -> Result<Vec<u8>> {
        let mut data = serde_json::to_value(session)?;
        for (i, c) in session.channels.iter().enumerate() {
            let d = self.devices.get(&c.id).cloned().unwrap_or_default();
            data["channels"][i]["expose_as_virtual_device"] = d.expose_as_virtual_device.into();
            data["channels"][i]["virtual_cable_id"] = d.virtual_cable_id.into();
            data["channels"][i]["virtual_device_name"] = d.virtual_device_name.into();
        }
        Ok(serde_json::to_vec_pretty(&data)?)
    }

    pub fn save(&self, session: &SessionPreset, path: &Path) -> Result {
        let bytes = self.encode_session(session)?;
        write_atomic(path, &bytes)?;
        Ok(())
    }
}
