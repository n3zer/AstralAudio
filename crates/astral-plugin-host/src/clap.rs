use crate::{Parameter, PluginInfo, scan};
use astral_engine::AudioPlugin;
use clack_extensions::{
    audio_ports::{AudioPortFlags, AudioPortInfoBuffer, PluginAudioPorts},
    latency::PluginLatency,
    params::{
        HostParams, HostParamsImplMainThread, HostParamsImplShared, ParamClearFlags,
        ParamInfoBuffer, ParamRescanFlags, PluginParams,
    },
};
use clack_host::prelude::*;
use clap_sys::audio_buffer::clap_audio_buffer;
use std::{
    ffi::CString,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Sender},
    },
    thread::{self, JoinHandle},
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ClapError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("CLAP loading failed: {0}")]
    Load(String),
    #[error("No matching CLAP descriptor")]
    Missing,
    #[error("Expected one stereo input and one stereo output")]
    Layout,
    #[error("Invalid sample rate or block size")]
    Config,
    #[error("CLAP start_processing failed")]
    Start,
    #[error("CLAP control thread disconnected")]
    Disconnected,
    #[error("CLAP state extension unavailable")]
    NoState,
    #[error("CLAP state operation failed")]
    State,
    #[error("CLAP native editor unavailable or failed")]
    Editor,
}

#[cfg(windows)]
mod editor;
#[derive(Default)]
struct Host {
    #[cfg(windows)]
    gui: editor::Requests,
    callback: AtomicBool,
    flush: AtomicBool,
    snapshot: Arc<AtomicBool>,
}
struct Main;
impl MainThreadHandler<'_> for Main {}
impl HostParamsImplMainThread for Main {
    // The native GUI owns parameter metadata. No host automation lanes to clear.
    fn rescan(&self, _: ParamRescanFlags) {}
    fn clear(&self, _: ClapId, _: ParamClearFlags) {}
}
impl HostParamsImplShared for Host {
    fn request_flush(&self) {
        // Active instances consume GUI events in process. Only inactive
        // instances need a separate main-thread flush.
        self.flush.store(true, Ordering::Release);
    }
}
impl HostHandlers for Host {
    fn declare_extensions(builder: &mut HostExtensions<Self>, _: &Self) {
        builder.register::<HostParams>();
        #[cfg(windows)]
        builder.register::<clack_extensions::gui::HostGui>();
    }
    type Shared<'a> = Self;
    type MainThread<'a> = Main;
    type AudioProcessor<'a> = ();
}
impl SharedHandler<'_> for Host {
    fn request_restart(&self) {}
    fn request_process(&self) {}
    fn request_callback(&self) {
        // Publish plugin work to the control thread without waking it from DSP.
        self.callback.store(true, Ordering::Release);
    }
}

type Processor = StartedPluginAudioProcessor<Host>;
// Clack's processor is Send but !Sync. No shared reference to it escapes,
// and all processor operations (including reset) require exclusive access.
struct Exclusive(Processor);
unsafe impl Sync for Exclusive {}

const MAX_PORTS: usize = 64;
const MAX_EXTRA_CHANNELS: usize = 64;
const MAX_INPUT_CHANNELS: usize = 2 + 2 + MAX_EXTRA_CHANNELS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PortSpec {
    id: ClapId,
    channel_count: u32,
    is_main: bool,
    in_place_pair: Option<ClapId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AuxInput {
    index: usize,
    channels: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct InputPortLayout {
    channel_counts: Vec<u32>,
    aux: Option<AuxInput>,
    in_place: bool,
}

struct AuxBuffers {
    bus: AuxInput,
    left: Vec<f32>,
    right: Vec<f32>,
    silent: bool,
}

impl AuxBuffers {
    fn new(bus: AuxInput, max: usize) -> Self {
        Self {
            bus,
            left: vec![0.; max],
            right: if bus.channels == 2 {
                vec![0.; max]
            } else {
                Vec::new()
            },
            silent: true,
        }
    }

    // Isolate the borrowed key source and clear every disconnected block.
    fn fill(&mut self, n: usize, source: Option<(&[f32], &[f32])>) -> bool {
        let Some(left) = self.left.get_mut(..n) else {
            return false;
        };
        let is_stereo = self.bus.channels == 2;
        if is_stereo && self.right.len() < n {
            return false;
        }
        let Some((l, r)) = source.filter(|(l, r)| l.len() == n && r.len() == n) else {
            left.fill(0.);
            if is_stereo {
                self.right[..n].fill(0.);
            }
            self.silent = true;
            return true;
        };
        self.silent = false;
        if is_stereo {
            left.copy_from_slice(l);
            self.right[..n].copy_from_slice(r);
        } else {
            for ((out, l), r) in left.iter_mut().zip(l).zip(r) {
                *out = 0.5 * l + 0.5 * r;
            }
        }
        true
    }
}

struct Buffers {
    layout: InputPortLayout,
    scratch: [Vec<f32>; 2],
    aux: Option<AuxBuffers>,
    // Dedicated zeroed planes for additional non-main, non-aux input ports.
    extra_planes: Vec<Vec<f32>>,
}

impl Buffers {
    fn new(layout: InputPortLayout, max: usize) -> Self {
        let scratch = if layout.in_place {
            [Vec::new(), Vec::new()]
        } else {
            [vec![0.; max], vec![0.; max]]
        };
        let aux = layout.aux.map(|bus| AuxBuffers::new(bus, max));
        let extra_channels: usize = layout
            .channel_counts
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != 0 && layout.aux.is_none_or(|a| a.index != i))
            .map(|(_, &c)| c as usize)
            .sum();
        let extra_planes = (0..extra_channels).map(|_| vec![0.; max]).collect();
        Self {
            layout,
            scratch,
            aux,
            extra_planes,
        }
    }
}

struct Activation {
    processor: Exclusive,
    latency: usize,
}

struct Prepared {
    activation: Activation,
    layout: InputPortLayout,
}

fn classify_ports(inputs: &[PortSpec], outputs: &[PortSpec]) -> Result<InputPortLayout, ClapError> {
    if !(1..=MAX_PORTS).contains(&inputs.len()) || outputs.len() != 1 {
        return Err(ClapError::Layout);
    }
    let main_in = &inputs[0];
    let main_out = &outputs[0];
    if main_in.channel_count != 2 || main_out.channel_count != 2 {
        return Err(ClapError::Layout);
    }
    // CLAP requires the main port at index 0.
    if inputs[1..].iter().any(|p| p.is_main) {
        return Err(ClapError::Layout);
    }
    let aux = inputs.iter().enumerate().skip(1).find_map(|(index, p)| {
        matches!(p.channel_count, 1 | 2).then_some(AuxInput {
            index,
            channels: p.channel_count,
        })
    });
    if inputs.len() > 1 && aux.is_none() {
        return Err(ClapError::Layout);
    }
    let mut extra_channels = 0usize;
    for (index, p) in inputs.iter().enumerate().skip(1) {
        if aux.is_some_and(|a| a.index == index) {
            continue;
        }
        extra_channels = extra_channels
            .checked_add(p.channel_count as usize)
            .filter(|&total| total <= MAX_EXTRA_CHANNELS)
            .ok_or(ClapError::Layout)?;
    }
    let in_place =
        main_in.in_place_pair == Some(main_out.id) && main_out.in_place_pair == Some(main_in.id);
    Ok(InputPortLayout {
        channel_counts: inputs.iter().map(|p| p.channel_count).collect(),
        aux,
        in_place,
    })
}

fn query_layout(handle: PluginMainThreadHandle<'_>) -> Result<InputPortLayout, ClapError> {
    let ports = handle
        .get_extension::<PluginAudioPorts>()
        .ok_or(ClapError::Layout)?;
    let read = |input: bool| -> Result<Vec<PortSpec>, ClapError> {
        let count = ports.count(&handle, input) as usize;
        let max_count = if input { MAX_PORTS } else { 1 };
        if !(1..=max_count).contains(&count) {
            return Err(ClapError::Layout);
        }
        let mut buffer = AudioPortInfoBuffer::new();
        let mut specs = Vec::with_capacity(count);
        for i in 0..count {
            let p = ports
                .get(&handle, i as u32, input, &mut buffer)
                .ok_or(ClapError::Layout)?;
            specs.push(PortSpec {
                id: p.id,
                channel_count: p.channel_count,
                is_main: p.flags.contains(AudioPortFlags::IS_MAIN),
                in_place_pair: p.in_place_pair,
            });
        }
        Ok(specs)
    };
    let inputs = read(true)?;
    let outputs = read(false)?;
    classify_ports(&inputs, &outputs)
}

fn constant_mask_for(channels: u32) -> u64 {
    if channels == 0 {
        0
    } else if channels >= 64 {
        u64::MAX
    } else {
        (1u64 << channels) - 1
    }
}

fn activate(
    instance: &mut PluginInstance<Host>,
    config: PluginAudioConfiguration,
) -> Result<Prepared, ClapError> {
    let layout = query_layout(instance.plugin_handle())?;
    let stopped = instance
        .activate(|_, _| (), config)
        .map_err(|e| ClapError::Load(e.to_string()))?;
    let handle = instance.plugin_handle();
    let latency = handle
        .get_extension::<PluginLatency>()
        .map_or(0, |ext| ext.get(&handle) as usize);
    match stopped.start_processing() {
        Ok(processor) => Ok(Prepared {
            activation: Activation {
                processor: Exclusive(processor),
                latency,
            },
            layout,
        }),
        Err(error) => {
            instance.deactivate(error.into_stopped_processor());
            Err(ClapError::Start)
        }
    }
}

fn parameters(handle: PluginMainThreadHandle<'_>) -> Vec<Parameter> {
    let Some(params) = handle.get_extension::<PluginParams>() else {
        return Vec::new();
    };
    let mut buffer = ParamInfoBuffer::new();
    (0..params.count(&handle))
        .filter_map(|i| {
            let p = params.get_info(&handle, i, &mut buffer)?;
            Some(Parameter {
                id: p.id.get(),
                name: String::from_utf8_lossy(p.name).into_owned(),
                min: p.min_value,
                max: p.max_value,
                default: p.default_value,
            })
        })
        .collect()
}

type ControlJob = Box<dyn FnOnce(&mut PluginInstance<Host>) + Send>;
enum Command {
    Prepare(
        PluginAudioConfiguration,
        Sender<Result<Prepared, ClapError>>,
    ),
    Retire(Exclusive),
    Control(ControlJob),
    #[cfg(windows)]
    Editor(Option<isize>, Sender<Result<(), ClapError>>),
    Close,
}

impl Command {
    // The modal GUI must also service activation when Monitor changes.
    fn run(self, instance: &mut PluginInstance<Host>) -> bool {
        match self {
            Self::Prepare(config, reply) => {
                let _ = reply.send(activate(instance, config));
            }
            Self::Retire(processor) => instance.deactivate(processor.0.stop_processing()),
            Self::Control(job) => job(instance),
            #[cfg(windows)]
            Self::Editor(_, reply) => {
                let _ = reply.send(Err(ClapError::Editor));
            }
            Self::Close => return false,
        }
        true
    }
}

fn initialize(
    path: &Path,
    id: Option<&str>,
) -> Result<(PluginInstance<Host>, PluginInfo), ClapError> {
    let (entry, plugins) = scan::open(path)?;
    let info = plugins
        .into_iter()
        .find(|p| id.is_none_or(|id| p.id == id))
        .ok_or(ClapError::Missing)?;
    let id = CString::new(info.id.as_bytes()).map_err(|_| ClapError::Missing)?;
    let host = HostInfo::new("AstralAudio", "AstralAudio", "", env!("CARGO_PKG_VERSION"))
        .map_err(|e| ClapError::Load(e.to_string()))?;
    let instance = PluginInstance::<Host>::new(|_| Host::default(), |_| Main, &entry, &id, &host)
        .map_err(|e| ClapError::Load(e.to_string()))?;
    Ok((instance, info))
}

/// Drop only on the control thread after collecting the retired chain.
pub struct ClapPlugin {
    info: PluginInfo,
    parameters: Vec<Parameter>,
    commands: Sender<Command>,
    worker: Option<JoinHandle<()>>,
    snapshot: Arc<AtomicBool>,
    active: Option<Activation>,
    buffers: Option<Buffers>,
    has_sidechain: bool,
    config: (u32, usize),
    failed: Arc<AtomicBool>,
    #[cfg(windows)]
    window: crate::window::WindowSlot,
}

impl ClapPlugin {
    /// Loads trusted native code. Without an ID, selects the first descriptor.
    pub fn load(path: &Path, id: Option<&str>) -> Result<Self, ClapError> {
        let path = path.to_owned();
        let id = id.map(str::to_owned);
        let (commands, rx) = mpsc::channel();
        let (ready, loaded) = mpsc::channel();
        #[cfg(windows)]
        let window = crate::window::WindowSlot::default();
        #[cfg(windows)]
        let thread_window = window.clone();
        // PluginInstance is thread-affine. Keep it here even when the engine
        // transfers the prepared chain to another thread and back.
        let worker = thread::Builder::new().spawn(move || {
            let (mut instance, info) = match initialize(&path, id.as_deref()) {
                Ok(pair) => pair,
                Err(e) => {
                    let _ = ready.send(Err(e));
                    return;
                }
            };
            let snapshot = instance.access_shared_handler(|h| Arc::clone(&h.snapshot));
            let has_sidechain = query_layout(instance.plugin_handle())
                .ok()
                .is_some_and(|layout| layout.aux.is_some());
            if ready
                .send(Ok((
                    info,
                    parameters(instance.plugin_handle()),
                    snapshot,
                    has_sidechain,
                )))
                .is_err()
            {
                return;
            }
            loop {
                if instance
                    .access_shared_handler(|host| host.callback.swap(false, Ordering::Acquire))
                {
                    instance.call_on_main_thread_callback();
                }
                let command = match rx.recv_timeout(std::time::Duration::from_millis(20)) {
                    Ok(cmd) => cmd,
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                };
                #[cfg(windows)]
                if let Command::Editor(owner, reply) = command {
                    let mut running = true;
                    let result =
                        editor::run(&mut instance, owner, Some(&thread_window), |instance| {
                            if let Ok(cmd) = rx.try_recv() {
                                running = cmd.run(instance);
                            }
                            running
                        });
                    let _ = reply.send(result);
                    if !running {
                        break;
                    }
                    continue;
                }
                if !command.run(&mut instance) {
                    break;
                }
            }
        })?;
        let (info, parameters, snapshot, has_sidechain) =
            loaded.recv().map_err(|_| ClapError::Disconnected)??;
        Ok(Self {
            info,
            parameters,
            commands,
            worker: Some(worker),
            snapshot,
            active: None,
            buffers: None,
            has_sidechain,
            config: (0, 0),
            failed: Arc::default(),
            #[cfg(windows)]
            window,
        })
    }
    pub fn editor(&self) -> ClapEditor {
        ClapEditor {
            commands: self.commands.clone(),
            #[cfg(windows)]
            window: self.window.clone(),
        }
    }
    pub fn open_editor(&mut self) -> Result<(), ClapError> {
        self.editor().open_editor()
    }
    pub fn get_state(&mut self) -> Result<Vec<u8>, ClapError> {
        self.editor().get_state()
    }
}
#[derive(Clone)]
pub struct ClapEditor {
    commands: Sender<Command>,
    #[cfg(windows)]
    window: crate::window::WindowSlot,
}
impl ClapEditor {
    pub fn focus(&self) -> bool {
        #[cfg(windows)]
        {
            self.window.focus()
        }
        #[cfg(not(windows))]
        false
    }

    pub fn set_owner(&self, owner: Option<isize>) {
        #[cfg(windows)]
        self.window.set_owner(owner);
        #[cfg(not(windows))]
        let _ = owner;
    }

    fn control<T: Send + 'static>(
        &mut self,
        job: impl FnOnce(&mut PluginInstance<Host>) -> Result<T, ClapError> + Send + 'static,
    ) -> Result<T, ClapError> {
        let (tx, rx) = mpsc::channel();
        self.commands
            .send(Command::Control(Box::new(move |i| {
                let _ = tx.send(job(i));
            })))
            .map_err(|_| ClapError::Disconnected)?;
        rx.recv().map_err(|_| ClapError::Disconnected)?
    }
    /// Runs on the instance main thread until the editor closes.
    pub fn open_editor(&mut self) -> Result<(), ClapError> {
        self.open_editor_with_owner(None)
    }
    /// Runs on the instance main thread with an optional in-process owner HWND.
    pub fn open_editor_with_owner(&mut self, owner: Option<isize>) -> Result<(), ClapError> {
        #[cfg(windows)]
        {
            let (tx, rx) = mpsc::channel();
            self.commands
                .send(Command::Editor(owner, tx))
                .map_err(|_| ClapError::Disconnected)?;
            rx.recv().map_err(|_| ClapError::Disconnected)?
        }
        #[cfg(not(windows))]
        {
            let _ = owner;
            Err(ClapError::Editor)
        }
    }
    pub fn get_state(&mut self) -> Result<Vec<u8>, ClapError> {
        self.control(|i| {
            let handle = i.plugin_handle();
            let ext = handle
                .get_extension::<clack_extensions::state::PluginState>()
                .ok_or(ClapError::NoState)?;
            let mut bytes = Vec::new();
            ext.save(&handle, &mut bytes)
                .map_err(|_| ClapError::State)?;
            Ok(bytes)
        })
    }
}
impl ClapPlugin {
    pub fn set_state(&mut self, data: &[u8]) -> Result<(), ClapError> {
        let bytes = data.to_vec();
        self.editor().control(move |i| {
            let handle = i.plugin_handle();
            let ext = handle
                .get_extension::<clack_extensions::state::PluginState>()
                .ok_or(ClapError::NoState)?;
            ext.load(&handle, &mut bytes.as_slice())
                .map_err(|_| ClapError::State)
        })
    }
    pub fn info(&self) -> &PluginInfo {
        &self.info
    }
    pub fn parameters(&self) -> &[Parameter] {
        &self.parameters
    }
    /// Sticky failure flag for the control thread after ownership passes to FxChain.
    pub fn failure_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.failed)
    }

    fn retire(&mut self) {
        if let Some(active) = self.active.take() {
            let _ = self.commands.send(Command::Retire(active.processor));
        }
    }

    /// Advertised at load time, confirmed by audio-port inspection during preparation.
    pub fn has_sidechain(&self) -> bool {
        self.has_sidechain
    }

    /// Process the main stereo block in place. Missing or mismatched aux input is silent.
    pub fn process_with_sidechain(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        sidechain: Option<(&[f32], &[f32])>,
    ) {
        let (Some(active), Some(buffers)) = (&mut self.active, &mut self.buffers) else {
            return;
        };
        let n = left.len();
        if n == 0 || n != right.len() || n > self.config.1 {
            return;
        }

        // Acknowledge only after a whole block that began after GUI teardown.
        let snapshot = self.snapshot.load(Ordering::Acquire);
        let ok = build_audio_buffers(left, right, sidechain, buffers, |input, output| {
            active
                .processor
                .0
                .process(
                    input,
                    output,
                    &InputEvents::empty(),
                    &mut OutputEvents::void(),
                    None,
                    None,
                )
                .is_ok()
        });
        if snapshot {
            self.snapshot.store(false, Ordering::Release);
        }
        if !ok {
            // No associated data is published with this diagnostic.
            self.failed.store(true, Ordering::Relaxed);
        }
    }

    pub fn try_prepare(&mut self, rate: u32, max: usize) -> Result<(), ClapError> {
        if self.active.is_some() && self.buffers.is_some() && self.config == (rate, max) {
            return Ok(());
        }
        self.retire();
        self.buffers = None;
        self.has_sidechain = false;
        self.failed.store(true, Ordering::Relaxed);
        if rate == 0 || max == 0 || max > i32::MAX as usize {
            return Err(ClapError::Config);
        }
        let config = PluginAudioConfiguration {
            sample_rate: rate.into(),
            min_frames_count: 1,
            max_frames_count: max as u32,
        };
        let (tx, rx) = mpsc::channel();
        self.commands
            .send(Command::Prepare(config, tx))
            .map_err(|_| ClapError::Disconnected)?;
        let prepared = rx.recv().map_err(|_| ClapError::Disconnected)??;
        let buffers = Buffers::new(prepared.layout, max);
        self.has_sidechain = buffers.aux.is_some();
        self.buffers = Some(buffers);
        self.config = (rate, max);
        self.active = Some(prepared.activation);
        self.failed.store(false, Ordering::Relaxed);
        Ok(())
    }
}
impl Drop for ClapPlugin {
    fn drop(&mut self) {
        self.retire();
        let _ = self.commands.send(Command::Close);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl AudioPlugin for ClapPlugin {
    fn process_with_sidechain(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        sidechain: Option<(&[f32], &[f32])>,
    ) {
        ClapPlugin::process_with_sidechain(self, left, right, sidechain);
    }
    fn suspend(&mut self) {
        self.retire();
    }
    fn prepare(&mut self, rate: u32, max: usize) {
        let _ = self.try_prepare(rate, max);
    }
    fn latency_samples(&self) -> usize {
        self.active.as_ref().map_or(0, |a| a.latency)
    }
    fn reset(&mut self) {
        if let Some(a) = &mut self.active {
            a.processor.0.reset();
        }
    }
    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.process_with_sidechain(left, right, None);
    }
}

fn build_audio_buffers(
    left: &mut [f32],
    right: &mut [f32],
    sidechain: Option<(&[f32], &[f32])>,
    buffers: &mut Buffers,
    render: impl FnOnce(&InputAudioBuffers<'_>, &mut OutputAudioBuffers<'_>) -> bool,
) -> bool {
    let n = left.len();
    let port_count = buffers.layout.channel_counts.len();
    if n == 0 || n != right.len() || port_count == 0 || port_count > MAX_PORTS {
        return false;
    }

    let main_in_ptrs = if buffers.layout.in_place {
        [left.as_mut_ptr(), right.as_mut_ptr()]
    } else {
        // Preserve separate inputs when the plugin forbids aliasing.
        let mut ptrs = [std::ptr::null_mut(); 2];
        for ((src, dst), ptr) in [&*left, &*right]
            .into_iter()
            .zip(&mut buffers.scratch)
            .zip(&mut ptrs)
        {
            let Some(block) = dst.get_mut(..n) else {
                return false;
            };
            block.copy_from_slice(src);
            *ptr = block.as_mut_ptr();
        }
        ptrs
    };

    if let Some(aux) = &mut buffers.aux
        && !aux.fill(n, sidechain)
    {
        return false;
    }

    let empty = clap_audio_buffer {
        data32: std::ptr::null_mut(),
        data64: std::ptr::null_mut(),
        channel_count: 0,
        latency: 0,
        constant_mask: 0,
    };
    let mut input_ptrs = [std::ptr::null_mut::<f32>(); MAX_INPUT_CHANNELS];
    let mut offsets = [0usize; MAX_PORTS];
    let mut ins = [empty; MAX_PORTS];
    let mut ptr_cursor = 0usize;
    let mut extra_cursor = 0usize;

    for (port_idx, &ch_count) in buffers.layout.channel_counts.iter().enumerate() {
        let count = ch_count as usize;
        if ptr_cursor.saturating_add(count) > MAX_INPUT_CHANNELS {
            return false;
        }
        offsets[port_idx] = ptr_cursor;
        if port_idx == 0 {
            if count != 2 {
                return false;
            }
            input_ptrs[ptr_cursor] = main_in_ptrs[0];
            input_ptrs[ptr_cursor + 1] = main_in_ptrs[1];
            ins[port_idx].channel_count = 2;
        } else if let Some(aux) = &mut buffers.aux
            && aux.bus.index == port_idx
        {
            if count != aux.bus.channels as usize || !matches!(count, 1 | 2) {
                return false;
            }
            input_ptrs[ptr_cursor] = aux.left.as_mut_ptr();
            if count == 2 {
                input_ptrs[ptr_cursor + 1] = aux.right.as_mut_ptr();
            }
            ins[port_idx].channel_count = ch_count;
            if aux.silent {
                ins[port_idx].constant_mask = constant_mask_for(ch_count);
            }
        } else if count > 0 {
            if extra_cursor.saturating_add(count) > buffers.extra_planes.len() {
                return false;
            }
            for c in 0..count {
                let Some(plane) = buffers.extra_planes[extra_cursor + c].get_mut(..n) else {
                    return false;
                };
                // Clear every block so writes to unused inputs cannot carry stale samples.
                plane.fill(0.);
                input_ptrs[ptr_cursor + c] = plane.as_mut_ptr();
            }
            extra_cursor += count;
            ins[port_idx].channel_count = ch_count;
            ins[port_idx].constant_mask = constant_mask_for(ch_count);
        }
        ptr_cursor += count;
    }

    // Assign data32 only after all writes into input_ptrs finish so earlier port
    // pointers remain valid under Stacked/Tree Borrows.
    let base = input_ptrs.as_mut_ptr();
    for (port_idx, buf) in ins[..port_count].iter_mut().enumerate() {
        if buf.channel_count > 0 {
            buf.data32 = unsafe { base.add(offsets[port_idx]) };
        }
    }

    let mut outputs = [left.as_mut_ptr(), right.as_mut_ptr()];
    let mut outs = [clap_audio_buffer {
        data32: outputs.as_mut_ptr(),
        data64: std::ptr::null_mut(),
        channel_count: 2,
        latency: 0,
        constant_mask: 0,
    }];
    // All pointer tables and n-frame channels live through this synchronous
    // call. Only explicitly paired main ports share sample memory.
    let input = unsafe { InputAudioBuffers::from_raw_buffers(&ins[..port_count], n as u32) };
    let mut output = unsafe { OutputAudioBuffers::from_raw_buffers(&mut outs, n as u32) };
    render(&input, &mut output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(id: u32, channel_count: u32, is_main: bool, in_place_pair: Option<u32>) -> PortSpec {
        PortSpec {
            id: ClapId::new(id),
            channel_count,
            is_main,
            in_place_pair: in_place_pair.map(ClapId::new),
        }
    }

    #[test]
    fn classifies_audio_ports_for_stereo_and_aux() {
        let out = [spec(10, 2, true, Some(1))];
        let out_unpaired = [spec(10, 2, true, None)];

        // Stereo-only (with and without explicit IS_MAIN).
        let stereo_paired = classify_ports(&[spec(1, 2, true, Some(10))], &out).unwrap();
        assert_eq!(stereo_paired.aux, None);
        assert!(stereo_paired.in_place);
        let stereo_unflagged = classify_ports(&[spec(1, 2, false, None)], &out_unpaired).unwrap();
        assert_eq!(stereo_unflagged.aux, None);
        assert!(!stereo_unflagged.in_place);

        // Main + stereo aux / mono aux.
        let stereo_aux =
            classify_ports(&[spec(1, 2, true, Some(10)), spec(2, 2, false, None)], &out).unwrap();
        assert_eq!(
            stereo_aux.aux,
            Some(AuxInput {
                index: 1,
                channels: 2
            })
        );
        assert!(stereo_aux.in_place);

        let mono_aux = classify_ports(
            &[spec(1, 2, true, None), spec(2, 1, false, None)],
            &out_unpaired,
        )
        .unwrap();
        assert_eq!(
            mono_aux.aux,
            Some(AuxInput {
                index: 1,
                channels: 1
            })
        );
        assert!(!mono_aux.in_place);

        // Skips non-aux multi-channel port and selects first 1/2-channel aux port.
        let skipped = classify_ports(
            &[
                spec(1, 2, true, None),
                spec(2, 4, false, None),
                spec(3, 2, false, None),
                spec(4, 1, false, None),
            ],
            &out_unpaired,
        )
        .unwrap();
        assert_eq!(
            skipped.aux,
            Some(AuxInput {
                index: 2,
                channels: 2
            })
        );

        // Picks first aux port when multiple are present.
        let multi_aux = classify_ports(
            &[
                spec(1, 2, true, None),
                spec(2, 1, false, None),
                spec(3, 2, false, None),
            ],
            &out_unpaired,
        )
        .unwrap();
        assert_eq!(
            multi_aux.aux,
            Some(AuxInput {
                index: 1,
                channels: 1
            })
        );

        // Rejects invalid layouts.
        assert!(matches!(classify_ports(&[], &out), Err(ClapError::Layout)));
        assert!(matches!(
            classify_ports(&[spec(1, 2, true, None)], &[]),
            Err(ClapError::Layout)
        ));
        assert!(matches!(
            classify_ports(
                &[spec(1, 2, true, None)],
                &[spec(10, 2, true, None), spec(11, 2, false, None)]
            ),
            Err(ClapError::Layout)
        ));
        assert!(matches!(
            classify_ports(&[spec(1, 1, true, None)], &out_unpaired),
            Err(ClapError::Layout)
        ));
        assert!(matches!(
            classify_ports(&[spec(1, 2, true, None)], &[spec(10, 1, true, None)]),
            Err(ClapError::Layout)
        ));
        assert!(matches!(
            classify_ports(
                &[spec(1, 2, false, None), spec(2, 2, true, None)],
                &out_unpaired
            ),
            Err(ClapError::Layout)
        ));
        assert!(matches!(
            classify_ports(
                &[spec(1, 2, true, None), spec(2, 4, false, None)],
                &out_unpaired
            ),
            Err(ClapError::Layout)
        ));
        assert!(matches!(
            classify_ports(
                &[
                    spec(1, 2, true, None),
                    spec(2, MAX_EXTRA_CHANNELS as u32 + 1, false, None),
                    spec(3, 2, false, None),
                ],
                &out_unpaired
            ),
            Err(ClapError::Layout)
        ));
        let too_many: Vec<_> = (0..=MAX_PORTS)
            .map(|i| spec(i as u32 + 1, 2, i == 0, None))
            .collect();
        assert!(matches!(
            classify_ports(&too_many, &out_unpaired),
            Err(ClapError::Layout)
        ));
    }

    #[test]
    fn stereo_and_aux_buffers_isolate_main_and_silence_unrouted() {
        for paired in [false, true] {
            let layouts = [
                (
                    InputPortLayout {
                        channel_counts: vec![2],
                        aux: None,
                        in_place: paired,
                    },
                    (2., -2.),
                ),
                (
                    InputPortLayout {
                        channel_counts: vec![2, 2],
                        aux: Some(AuxInput {
                            index: 1,
                            channels: 2,
                        }),
                        in_place: paired,
                    },
                    (3., 1.),
                ),
                (
                    InputPortLayout {
                        channel_counts: vec![2, 1],
                        aux: Some(AuxInput {
                            index: 1,
                            channels: 1,
                        }),
                        in_place: paired,
                    },
                    (4., 0.),
                ),
                (
                    InputPortLayout {
                        channel_counts: vec![2, 2, 2],
                        aux: Some(AuxInput {
                            index: 2,
                            channels: 2,
                        }),
                        in_place: paired,
                    },
                    (3., 1.),
                ),
            ];

            for (layout, expected) in layouts {
                let port_count = layout.channel_counts.len();
                let aux_bus = layout.aux;
                let mut buffers = Buffers::new(layout, 4);
                let mut left = [1.; 4];
                let mut right = [-1.; 4];
                let key_l = [1.; 4];
                let key_r = [3.; 4];

                // Block 1: routed sidechain (extra port dirtied to verify block 2 clears it).
                assert!(build_audio_buffers(
                    &mut left,
                    &mut right,
                    Some((&key_l, &key_r)),
                    &mut buffers,
                    |input, output| {
                        assert_eq!(input.frames_count(), Some(4));
                        assert_eq!(input.port_count(), port_count as u32);
                        let main = input.as_raw_buffers()[0];
                        let dst = output.as_raw_buffers()[0];
                        assert_eq!((main.channel_count, dst.channel_count), (2, 2));
                        assert_eq!(main.constant_mask, 0);
                        unsafe {
                            for ch in 0..2 {
                                let m = *main.data32.add(ch);
                                let y = *dst.data32.add(ch);
                                assert_eq!(m == y, paired);
                                for i in 0..4 {
                                    let k = if let Some(aux) = aux_bus {
                                        let a = input.as_raw_buffers()[aux.index];
                                        assert_eq!(a.channel_count, aux.channels);
                                        assert_eq!(a.constant_mask, 0);
                                        let ap = *a.data32.add(ch % aux.channels as usize);
                                        assert_ne!(ap, m);
                                        assert_ne!(ap, y);
                                        let val = *ap.add(i);
                                        if aux.channels == 2 || ch == 1 {
                                            *ap.add(i) = 99.;
                                        }
                                        val
                                    } else {
                                        0.
                                    };
                                    if port_count == 3 {
                                        let extra = input.as_raw_buffers()[1];
                                        assert_eq!(extra.channel_count, 2);
                                        assert_eq!(extra.constant_mask, 0b11);
                                        let ep = *extra.data32.add(ch);
                                        assert_eq!(*ep.add(i), 0.);
                                        *ep.add(i) = 42.;
                                    }
                                    *y.add(i) = *m.add(i) * 2. + k;
                                }
                            }
                        }
                        true
                    }
                ));
                assert_eq!((left, right), ([expected.0; 4], [expected.1; 4]));

                // Block 2: unrouted sidechain must receive zeros even after prior dirty writes.
                left = [1.; 4];
                right = [-1.; 4];
                assert!(build_audio_buffers(
                    &mut left,
                    &mut right,
                    None,
                    &mut buffers,
                    |input, output| {
                        let main = input.as_raw_buffers()[0];
                        let dst = output.as_raw_buffers()[0];
                        unsafe {
                            for ch in 0..2 {
                                let m = *main.data32.add(ch);
                                let y = *dst.data32.add(ch);
                                for i in 0..4 {
                                    let k = if let Some(aux) = aux_bus {
                                        let a = input.as_raw_buffers()[aux.index];
                                        assert_eq!(
                                            a.constant_mask,
                                            constant_mask_for(aux.channels)
                                        );
                                        let ap = *a.data32.add(ch % aux.channels as usize);
                                        assert_eq!(*ap.add(i), 0.);
                                        *ap.add(i)
                                    } else {
                                        0.
                                    };
                                    if port_count == 3 {
                                        let extra = input.as_raw_buffers()[1];
                                        assert_eq!(extra.constant_mask, 0b11);
                                        assert_eq!(*(*extra.data32.add(ch)).add(i), 0.);
                                    }
                                    *y.add(i) = *m.add(i) * 2. + k;
                                }
                            }
                        }
                        true
                    }
                ));
                assert_eq!((left, right), ([2.; 4], [-2.; 4]));

                // Block 3: length-mismatched sidechain falls back to silence.
                left = [1.; 4];
                right = [-1.; 4];
                assert!(build_audio_buffers(
                    &mut left,
                    &mut right,
                    Some((&[5.; 2], &[5.; 2])),
                    &mut buffers,
                    |input, output| {
                        let main = input.as_raw_buffers()[0];
                        let dst = output.as_raw_buffers()[0];
                        unsafe {
                            for ch in 0..2 {
                                let m = *main.data32.add(ch);
                                let y = *dst.data32.add(ch);
                                for i in 0..4 {
                                    let k = if let Some(aux) = aux_bus {
                                        let a = input.as_raw_buffers()[aux.index];
                                        assert_eq!(
                                            a.constant_mask,
                                            constant_mask_for(aux.channels)
                                        );
                                        *(*a.data32.add(ch % aux.channels as usize)).add(i)
                                    } else {
                                        0.
                                    };
                                    *y.add(i) = *m.add(i) * 2. + k;
                                }
                            }
                        }
                        true
                    }
                ));
                assert_eq!((left, right), ([2.; 4], [-2.; 4]));
            }
        }
    }

    #[test]
    fn insufficient_scratch_skips_native_call() {
        let mut stereo = Buffers {
            layout: InputPortLayout {
                channel_counts: vec![2],
                aux: None,
                in_place: false,
            },
            scratch: [Vec::new(), Vec::new()],
            aux: None,
            extra_planes: Vec::new(),
        };
        assert!(!build_audio_buffers(
            &mut [0.],
            &mut [0.],
            None,
            &mut stereo,
            |_, _| panic!("must not invoke plugin")
        ));

        let mut aux_short = Buffers {
            layout: InputPortLayout {
                channel_counts: vec![2, 2],
                aux: Some(AuxInput {
                    index: 1,
                    channels: 2,
                }),
                in_place: true,
            },
            scratch: [Vec::new(), Vec::new()],
            aux: Some(AuxBuffers::new(
                AuxInput {
                    index: 1,
                    channels: 2,
                },
                0,
            )),
            extra_planes: Vec::new(),
        };
        assert!(!build_audio_buffers(
            &mut [0.],
            &mut [0.],
            Some((&[1.], &[1.])),
            &mut aux_short,
            |_, _| panic!("must not invoke plugin")
        ));
    }
}
