#[cfg(windows)]
mod editor;
mod edits;
mod instance;
mod message;
mod mirror;
mod stream;

#[derive(Debug, PartialEq, Eq)]
pub struct Vst3State {
    pub component_state: Vec<u8>,
    pub controller_state: Option<Vec<u8>>,
}
mod module;

use crate::{Parameter, PluginInfo};
use ::vst3::{
    ComPtr,
    Steinberg::{Vst::*, kResultOk},
};
use astral_engine::AudioPlugin;
#[cfg(windows)]
use instance::EditorOptions;
use instance::{Instance, MODE, SAMPLE};
use module::Module;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Vst3Error {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Library(#[from] libloading::Error),
    #[error("Missing VST3 class or interface")]
    Missing,
    #[error("VST3 call failed: {0}")]
    Call(&'static str),
    #[error("VST3 call failed: {operation} (0x{code:08X})")]
    Status { operation: &'static str, code: i32 },
    #[error("Expected stereo main input and output")]
    Layout,
    #[error("Invalid sample rate or block size")]
    Config,
    #[error("VST3 control thread unavailable")]
    Disconnected,
}
type Result<T> = std::result::Result<T, Vst3Error>;
fn check(code: i32, operation: &'static str) -> Result<()> {
    if code == kResultOk {
        Ok(())
    } else {
        Err(Vst3Error::Status { operation, code })
    }
}

// All modules share one VST3 main thread, including discovery. Only DSP
// methods cross threads. A synchronous reply fences reconfiguration and drop.
struct Control {
    jobs: mpsc::Receiver<Job>,
    instances: HashMap<usize, Instance>,
    next: usize,
}
impl Control {
    fn module(&self, path: PathBuf) -> Result<Rc<Module>> {
        if let Some(i) = self.instances.values().find(|i| i.module.path == path) {
            return Ok(Rc::clone(&i.module));
        }
        Ok(Rc::new(Module::open(path)?))
    }
}
type Job = Box<dyn FnOnce(&mut Control) + Send>;
fn control<T: Send + 'static>(
    f: impl FnOnce(&mut Control) -> Result<T> + Send + 'static,
) -> Result<T> {
    static QUEUE: OnceLock<Option<mpsc::Sender<Job>>> = OnceLock::new();
    let queue = QUEUE
        .get_or_init(|| {
            let (tx, rx) = mpsc::channel::<Job>();
            std::thread::Builder::new()
                .name("VST3 control".into())
                .spawn(move || {
                    // Keep the plugin and its HWND in the same physical pixel space.
                    #[cfg(windows)]
                    unsafe {
                        use windows_sys::Win32::UI::HiDpi::*;
                        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
                    }
                    let mut state = Control {
                        jobs: rx,
                        instances: HashMap::new(),
                        next: 0,
                    };
                    while let Ok(job) = state.jobs.recv() {
                        job(&mut state);
                    }
                })
                .ok()?;
            Some(tx)
        })
        .as_ref()
        .ok_or(Vst3Error::Disconnected)?;
    let (tx, rx) = mpsc::channel();
    queue
        .send(Box::new(move |state| {
            let _ = tx.send(f(state));
        }))
        .map_err(|_| Vst3Error::Disconnected)?;
    rx.recv().map_err(|_| Vst3Error::Disconnected)?
}

pub(crate) fn inspect(path: PathBuf) -> Result<Vec<PluginInfo>> {
    inspect_filtered(path, false)
}

pub(crate) fn inspect_effects(path: PathBuf) -> Result<Vec<PluginInfo>> {
    inspect_filtered(path, true)
}

fn inspect_filtered(path: PathBuf, fx_only: bool) -> Result<Vec<PluginInfo>> {
    let path = module::normalize_path(path);
    control(move |state| {
        let module = state.module(path)?;
        let classes = if fx_only {
            module.effect_classes()
        } else {
            module.classes()
        };
        Ok(classes.into_iter().map(|(_, info)| info).collect())
    })
}

#[derive(Clone, Copy)]
struct AuxInput {
    index: usize,
    channels: i32,
}

struct AuxBuffers {
    bus: AuxInput,
    left: Vec<f32>,
    right: Vec<f32>,
    silent: bool,
}

impl AuxBuffers {
    // VST3 supplies writable pointers even for inputs. Isolate the borrowed
    // source and clear every disconnected block, including after a live feed.
    fn fill(&mut self, n: usize, source: Option<(&[f32], &[f32])>) {
        let left = &mut self.left[..n];
        let right = &mut self.right[..n];
        let Some((l, r)) = source.filter(|(l, r)| l.len() == n && r.len() == n) else {
            left.fill(0.);
            right.fill(0.);
            self.silent = true;
            return;
        };
        self.silent = false;
        if self.bus.channels == 1 {
            for ((out, l), r) in left.iter_mut().zip(l).zip(r) {
                *out = 0.5 * l + 0.5 * r;
            }
        } else {
            left.copy_from_slice(l);
            right.copy_from_slice(r);
        }
    }
}

struct Buffers {
    aux: Option<AuxBuffers>,
    inputs: Vec<AudioBusBuffers>,
    outputs: Vec<AudioBusBuffers>,
    data: ProcessData,
}
impl Buffers {
    fn new(ins: usize, outs: usize) -> Self {
        // Inactive buses and optional event/context pointers are all zero.
        let empty: AudioBusBuffers = unsafe { std::mem::zeroed() };
        let data = ProcessData {
            processMode: MODE,
            symbolicSampleSize: SAMPLE,
            numInputs: ins as i32,
            numOutputs: outs as i32,
            ..unsafe { std::mem::zeroed() }
        };
        Self {
            aux: None,
            inputs: vec![empty; ins],
            outputs: vec![empty; outs],
            data,
        }
    }
    fn render(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        render: impl FnOnce(&mut ProcessData) -> bool,
    ) -> bool {
        let (Some(input), Some(output)) = (self.inputs.first_mut(), self.outputs.first_mut())
        else {
            return false;
        };
        let mut src = [left.as_mut_ptr(), right.as_mut_ptr()];
        let mut dst = src;
        let stereo = |channels| AudioBusBuffers {
            numChannels: 2,
            silenceFlags: 0,
            __field0: AudioBusBuffers__type0 {
                channelBuffers32: channels,
            },
        };
        *input = stereo(src.as_mut_ptr());
        *output = stereo(dst.as_mut_ptr());
        let mut channels;
        if let Some(aux) = &mut self.aux {
            channels = [aux.left.as_mut_ptr(), aux.right.as_mut_ptr()];
            let bus = &mut self.inputs[aux.bus.index];
            *bus = stereo(channels.as_mut_ptr());
            bus.numChannels = aux.bus.channels;
            if aux.silent {
                bus.silenceFlags = (1 << bus.numChannels) - 1;
            }
        }
        let mut data = self.data;
        data.numSamples = left.len() as i32;
        data.inputs = self.inputs.as_mut_ptr();
        data.outputs = self.outputs.as_mut_ptr();
        // Both tables point to the same exclusive stereo block. The plugin
        // borrows them only for this synchronous VST3 process call.
        render(&mut data)
    }
}

#[derive(Clone)]
pub struct Vst3Editor {
    feed: Arc<mirror::Feed>,
    path: PathBuf,
    id: String,
    target: Arc<edits::Edits>,
    #[cfg(windows)]
    window: crate::window::WindowSlot,
}
impl Vst3Editor {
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

    #[cfg(windows)]
    pub fn run(self, initial: Option<Vst3State>, rate: u32, max: usize) -> Result<Vst3State> {
        self.run_with_owner(initial, rate, max, None, None)
    }

    #[cfg(windows)]
    pub fn run_with_close(
        self,
        initial: Option<Vst3State>,
        rate: u32,
        max: usize,
        close: Option<Arc<AtomicBool>>,
    ) -> Result<Vst3State> {
        self.run_with_owner(initial, rate, max, None, close)
    }

    #[cfg(windows)]
    pub fn run_with_owner(
        self,
        initial: Option<Vst3State>,
        rate: u32,
        max: usize,
        owner: Option<isize>,
        close: Option<Arc<AtomicBool>>,
    ) -> Result<Vst3State> {
        control(move |state| {
            let mut editor = Instance::for_editor(state.module(self.path)?, Some(&self.id))?;
            if let Some(data) = initial {
                editor.set_state(data)?;
            }
            let (ins, outs, _) = editor.prepare(rate, max)?;
            editor.connect(self.target)?;
            editor.open_editor(
                (ins, outs),
                rate,
                max,
                Some(self.feed.open()?),
                EditorOptions {
                    owner,
                    window: Some(&self.window),
                    close: close.as_deref(),
                },
                || {
                    // Monitor may retire or prepare processors while the view is modal.
                    if let Ok(job) = state.jobs.try_recv() {
                        job(state);
                    }
                },
            )?;
            editor.get_state()
        })
    }
}

/// Return the retired chain to the control side before dropping this handle.
pub struct Vst3Plugin {
    tap: mirror::Tap,
    key: usize,
    target: Arc<edits::Edits>,
    queues: ::vst3::ComWrapper<edits::Changes>,
    info: PluginInfo,
    parameters: Vec<Parameter>,
    processor: Option<ComPtr<IAudioProcessor>>,
    buffers: Option<Buffers>,
    has_sidechain: bool,
    config: (u32, usize),
    latency: usize,
    failed: Arc<AtomicBool>,
}
impl Vst3Plugin {
    /// Loads a trusted native module. With no UID, select the first audio class.
    pub fn load(path: &Path, id: Option<&str>) -> Result<Self> {
        let path = module::normalize_path(path.canonicalize()?);
        let id = id.map(str::to_owned);
        control(move |state| {
            let (instance, info) = Instance::new(state.module(path)?, id.as_deref())?;
            let has_sidechain = instance.aux_input().is_some();
            let parameters = instance.parameters();
            instance.init_edits(&parameters);
            let processor = Some(instance.processor.clone());
            let key = state.next;
            state.next += 1;
            state.instances.insert(key, instance);
            let target = Arc::new(edits::Edits::new(&parameters));
            Ok(Self {
                tap: mirror::Tap::new(),
                queues: target.queues(),
                target,
                key,
                info,
                parameters,
                processor,
                buffers: None,
                has_sidechain,
                config: (0, 0),
                latency: 0,
                failed: Arc::default(),
            })
        })
    }
    pub fn editor(&self) -> Vst3Editor {
        Vst3Editor {
            feed: Arc::clone(&self.tap.feed),
            path: self.info.path.clone(),
            id: self.info.id.clone(),
            target: Arc::clone(&self.target),
            #[cfg(windows)]
            window: crate::window::WindowSlot::default(),
        }
    }
    fn with_instance<T: Send + 'static>(
        &mut self,
        f: impl FnOnce(&mut Instance) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let key = self.key;
        control(move |state| f(state.instances.get_mut(&key).ok_or(Vst3Error::Missing)?))
    }
    /// Blocks the VST3 control thread until the native window closes.
    pub fn open_editor(&mut self) -> Result<()> {
        #[cfg(windows)]
        {
            let (rate, max) = if self.buffers.is_some() {
                self.config
            } else {
                (48000, 256)
            };
            let id = self.info.id.clone();
            let edited = self.with_instance(move |i| {
                if i.component_is_separate()
                    && let Ok(state) = i.get_state()
                {
                    let mut editor = i.editor_copy(&id, state)?;
                    let (ins, outs, _) = editor.prepare(rate, max)?;
                    editor.open_editor(
                        (ins, outs),
                        rate,
                        max,
                        None,
                        EditorOptions::default(),
                        || {},
                    )?;
                    i.set_state(editor.get_state()?)?;
                    return Ok(true);
                }
                Ok(false)
            })?;
            if edited {
                return Ok(());
            }
            self.try_prepare(rate, max)?;
            let buffers = self.buffers.as_ref().ok_or(Vst3Error::Missing)?;
            let buses = (buffers.inputs.len(), buffers.outputs.len());
            self.with_instance(move |i| {
                i.open_editor(buses, rate, max, None, EditorOptions::default(), || {})
            })
        }
        #[cfg(not(windows))]
        Err(Vst3Error::Call("editor requires Windows"))
    }
    pub fn get_state(&mut self) -> Result<Vst3State> {
        self.with_instance(|i| i.get_state())
    }
    pub fn set_state(&mut self, component: &[u8], controller: Option<&[u8]>) -> Result<()> {
        let data = Vst3State {
            component_state: component.to_vec(),
            controller_state: controller.map(<[u8]>::to_vec),
        };
        self.with_instance(move |i| i.set_state(data))
    }
    pub fn info(&self) -> &PluginInfo {
        &self.info
    }
    pub fn parameters(&self) -> &[Parameter] {
        &self.parameters
    }
    pub fn get_param(&mut self, id: u32) -> Result<f64> {
        if !self.parameters.iter().any(|p| p.id == id) {
            return Err(Vst3Error::Missing);
        }
        self.with_instance(move |i| {
            let value = unsafe { i.edit_controller()?.getParamNormalized(id) };
            if !(0.0..=1.0).contains(&value) {
                return Err(Vst3Error::Call("getParamNormalized"));
            }
            Ok(value)
        })
    }

    /// Update the controller only. Processor changes require a processing block.
    pub fn set_param(&mut self, id: u32, value: f64) -> Result<()> {
        if !self.parameters.iter().any(|p| p.id == id) || !(0.0..=1.0).contains(&value) {
            return Err(Vst3Error::Call("invalid parameter"));
        }
        self.with_instance(move |i| {
            check(
                unsafe { i.edit_controller()?.setParamNormalized(id, value) },
                "setParamNormalized",
            )
        })
    }

    /// Queue a normalized processor point for the next block without calling the controller.
    pub fn queue_processor_edit(&self, id: u32, value: f64) -> bool {
        self.target.record(id, value) == kResultOk
    }

    /// State restoration may change latency after the initial prepare.
    pub fn current_latency(&mut self) -> Result<usize> {
        self.with_instance(|i| Ok(unsafe { i.processor.getLatencySamples() as usize }))
    }

    pub fn failure_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.failed)
    }
    pub fn try_prepare(&mut self, rate: u32, max: usize) -> Result<()> {
        if self.buffers.is_some()
            && self.config == (rate, max)
            && !self.failed.load(Ordering::Relaxed)
        {
            return Ok(());
        }
        self.failed.store(true, Ordering::Relaxed);
        self.buffers = None;
        self.latency = 0;
        let key = self.key;
        self.has_sidechain = false;
        let ((ins, outs, latency), aux) = control(move |state| {
            state
                .instances
                .get_mut(&key)
                .ok_or(Vst3Error::Missing)?
                .prepare_buses(rate, max, true)
        })?;
        self.install_buffers(rate, max, ins, outs, aux);
        self.latency = latency;
        self.failed.store(false, Ordering::Relaxed);
        Ok(())
    }

    fn install_buffers(
        &mut self,
        rate: u32,
        max: usize,
        ins: usize,
        outs: usize,
        aux: Option<AuxInput>,
    ) {
        let mut buffers = Buffers::new(ins, outs);
        buffers.aux = aux.map(|bus| AuxBuffers {
            bus,
            left: vec![0.; max],
            right: vec![0.; max],
            silent: true,
        });
        self.has_sidechain = aux.is_some();
        self.buffers = Some(buffers);
        self.config = (rate, max);
    }
}
impl AudioPlugin for Vst3Plugin {
    fn process_with_sidechain(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        sidechain: Option<(&[f32], &[f32])>,
    ) {
        Vst3Plugin::process_with_sidechain(self, left, right, sidechain);
    }
    fn suspend(&mut self) {
        self.tap.stop();
    }
    fn prepare(&mut self, rate: u32, max: usize) {
        let _ = self.try_prepare(rate, max);
    }
    fn latency_samples(&self) -> usize {
        self.latency
    }
    fn reset(&mut self) {
        if self.buffers.is_some()
            && let Some(p) = &self.processor
            && (instance::processing(p, 0).is_err() || instance::processing(p, 1).is_err())
        {
            self.failed.store(true, Ordering::Relaxed);
        }
    }
    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.process_with_sidechain(left, right, None);
    }
}

impl Vst3Plugin {
    /// Advertised at load time, confirmed by bus activation during preparation.
    pub fn has_sidechain(&self) -> bool {
        self.has_sidechain
    }

    /// Process the main stereo block in place. Missing or mismatched inputs are silent.
    pub fn process_with_sidechain(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        sidechain: Option<(&[f32], &[f32])>,
    ) {
        if left.is_empty()
            || left.len() != right.len()
            || left.len() > self.config.1
            || self.failed.load(Ordering::Relaxed)
        {
            return;
        }
        if let Some(aux) = self.buffers.as_mut().and_then(|b| b.aux.as_mut()) {
            aux.fill(left.len(), sidechain);
        }
        self.tap.capture(self.config.0, left, right);
        if let (Some(buffers), Some(processor)) = (&mut self.buffers, &self.processor)
            && self
                .target
                .render(&self.queues, buffers, left, right, |data| unsafe {
                    processor.process(data) == kResultOk
                })
                .is_err()
        {
            // Standalone diagnostic, no other state is published.
            self.failed.store(true, Ordering::Relaxed);
        }
    }
}
impl Drop for Vst3Plugin {
    fn drop(&mut self) {
        let key = self.key;
        let processor = self.processor.take();
        let _ = control(move |state| {
            drop(processor);
            state.instances.remove(&key);
            Ok(())
        });
    }
}

#[cfg(test)]
mod sidechain_tests;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reuses_stereo_buses_and_resets_silence_flags() {
        let mut buffers = Buffers::new(2, 1);
        let mut left = [1., 2.];
        let mut right = [-1., -2.];
        let input = buffers.inputs.as_ptr();
        for n in [2, 1] {
            let ok = buffers.render(&mut left[..n], &mut right[..n], |data| {
                assert_eq!(data.inputs.cast_const(), input);
                assert_eq!(data.numSamples, n as i32);
                assert_eq!((data.numInputs, data.numOutputs), (2, 1));
                // The prepared bus counts and stereo channel arrays cover these reads.
                unsafe {
                    assert_eq!((*data.inputs.add(1)).numChannels, 0);
                    assert_eq!((*data.outputs).silenceFlags, 0);
                    (*data.outputs).silenceFlags = 3;
                    for i in 0..2 {
                        let src = *(*data.inputs).__field0.channelBuffers32.add(i);
                        let dst = *(*data.outputs).__field0.channelBuffers32.add(i);
                        assert_eq!(src, dst);
                        *dst.add(n - 1) = *src.add(n - 1) * 0.5;
                    }
                }
                true
            });
            assert!(ok);
        }
        assert_eq!(left, [0.5, 1.]);
        assert_eq!(right, [-0.5, -1.]);
    }
    #[test]
    #[ignore = "requires ASTRAL_PRO_Q4 pointing to a trusted Pro-Q 4 VST3"]
    fn pro_q_sidechain() -> Result<()> {
        let path = std::env::var_os("ASTRAL_PRO_Q4").ok_or(Vst3Error::Missing)?;
        let mut plugin = Vst3Plugin::load(Path::new(&path), None)?;
        plugin.try_prepare(48000, 256)?;
        assert!(plugin.has_sidechain());
        let signal: [f32; 256] = std::array::from_fn(|i| (i as f32 * 0.1).sin() * 0.1);
        let mut audible = false;
        for _ in 0..32 {
            let (mut l, mut r) = (signal, signal);
            AudioPlugin::process_with_sidechain(
                &mut plugin,
                &mut l,
                &mut r,
                Some((&signal, &signal)),
            );
            assert!(l.iter().chain(&r).all(|x| x.is_finite()));
            audible |= l.iter().chain(&r).any(|x| x.abs() > 0.001);
        }
        assert!(audible && !plugin.failed.load(Ordering::Relaxed));
        Ok(())
    }

    #[test]
    fn lifecycle_jobs_share_a_dedicated_thread() -> Result<()> {
        let first = control(|_| Ok(std::thread::current().id()))?;
        let second = control(|_| Ok(std::thread::current().id()))?;
        assert_eq!(first, second);
        assert_ne!(first, std::thread::current().id());
        Ok(())
    }
}
