use crate::{Parameter, PluginInfo, scan};
use astral_engine::AudioPlugin;
use clack_extensions::{
    audio_ports::{AudioPortInfoBuffer, PluginAudioPorts},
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

struct Activation {
    processor: Exclusive,
    latency: usize,
    in_place: bool,
}

fn activate(
    instance: &mut PluginInstance<Host>,
    config: PluginAudioConfiguration,
) -> Result<Activation, ClapError> {
    let handle = instance.plugin_handle();
    let ports = handle
        .get_extension::<PluginAudioPorts>()
        .ok_or(ClapError::Layout)?;
    let port = |input| {
        let mut buffer = AudioPortInfoBuffer::new();
        if ports.count(&handle, input) != 1 {
            return Err(ClapError::Layout);
        }
        let p = ports
            .get(&handle, 0, input, &mut buffer)
            .filter(|p| p.channel_count == 2)
            .ok_or(ClapError::Layout)?;
        Ok((p.id, p.in_place_pair))
    };
    let (input, output_pair) = port(true)?;
    let (output, input_pair) = port(false)?;
    let in_place = output_pair == Some(output) && input_pair == Some(input);
    let stopped = instance
        .activate(|_, _| (), config)
        .map_err(|e| ClapError::Load(e.to_string()))?;
    let handle = instance.plugin_handle();
    let latency = handle
        .get_extension::<PluginLatency>()
        .map_or(0, |ext| ext.get(&handle) as usize);
    match stopped.start_processing() {
        Ok(processor) => Ok(Activation {
            processor: Exclusive(processor),
            latency,
            in_place,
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
        Sender<Result<Activation, ClapError>>,
    ),
    Retire(Exclusive),
    Control(ControlJob),
    #[cfg(windows)]
    Editor(Sender<Result<(), ClapError>>),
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
            Self::Editor(reply) => {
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
    config: (u32, usize),
    scratch: [Vec<f32>; 2],
    failed: Arc<AtomicBool>,
}

impl ClapPlugin {
    /// Loads trusted native code. Without an ID, selects the first descriptor.
    pub fn load(path: &Path, id: Option<&str>) -> Result<Self, ClapError> {
        let path = path.to_owned();
        let id = id.map(str::to_owned);
        let (commands, rx) = mpsc::channel();
        let (ready, loaded) = mpsc::channel();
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
            if ready
                .send(Ok((info, parameters(instance.plugin_handle()), snapshot)))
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
                if let Command::Editor(reply) = command {
                    let mut running = true;
                    let result = editor::run(&mut instance, |instance| {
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
        let (info, parameters, snapshot) = loaded.recv().map_err(|_| ClapError::Disconnected)??;
        Ok(Self {
            info,
            parameters,
            commands,
            worker: Some(worker),
            snapshot,
            active: None,
            config: (0, 0),
            scratch: [Vec::new(), Vec::new()],
            failed: Arc::default(),
        })
    }
    pub fn editor(&self) -> ClapEditor {
        ClapEditor {
            commands: self.commands.clone(),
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
}
impl ClapEditor {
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
        #[cfg(windows)]
        {
            let (tx, rx) = mpsc::channel();
            self.commands
                .send(Command::Editor(tx))
                .map_err(|_| ClapError::Disconnected)?;
            rx.recv().map_err(|_| ClapError::Disconnected)?
        }
        #[cfg(not(windows))]
        Err(ClapError::Editor)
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

    pub fn try_prepare(&mut self, rate: u32, max: usize) -> Result<(), ClapError> {
        if self.active.is_some() && self.config == (rate, max) {
            return Ok(());
        }
        self.retire();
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
        let active = rx.recv().map_err(|_| ClapError::Disconnected)??;
        if !active.in_place {
            for channel in &mut self.scratch {
                channel.resize(max, 0.);
            }
        }
        self.config = (rate, max);
        self.active = Some(active);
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
        let Some(active) = &mut self.active else {
            return;
        };
        let n = left.len();
        if n == 0 || n != right.len() || n > self.config.1 {
            return;
        }

        // Acknowledge only after a whole block that began after GUI teardown.
        let snapshot = self.snapshot.load(Ordering::Acquire);
        let ok = with_stereo_buffers(
            left,
            right,
            active.in_place,
            &mut self.scratch,
            |input, output| {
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
            },
        );
        if snapshot {
            self.snapshot.store(false, Ordering::Release);
        }
        if !ok {
            // No associated data is published with this diagnostic.
            self.failed.store(true, Ordering::Relaxed);
        }
    }
}

fn with_stereo_buffers(
    left: &mut [f32],
    right: &mut [f32],
    in_place: bool,
    scratch: &mut [Vec<f32>; 2],
    render: impl FnOnce(&InputAudioBuffers<'_>, &mut OutputAudioBuffers<'_>) -> bool,
) -> bool {
    let n = left.len();
    if n != right.len() {
        return false;
    }
    let mut inputs = [std::ptr::null_mut(); 2];
    if !in_place {
        // Preserve separate inputs when the plugin forbids aliasing.
        for ((src, dst), ptr) in [&*left, &*right].into_iter().zip(scratch).zip(&mut inputs) {
            let Some(block) = dst.get_mut(..n) else {
                return false;
            };
            block.copy_from_slice(src);
            *ptr = block.as_mut_ptr();
        }
    }
    let mut outputs = [left.as_mut_ptr(), right.as_mut_ptr()];
    if in_place {
        inputs = outputs;
    }
    let stereo = |data32| clap_audio_buffer {
        data32,
        data64: std::ptr::null_mut(),
        channel_count: 2,
        latency: 0,
        constant_mask: 0,
    };
    let ins = [stereo(inputs.as_mut_ptr())];
    let mut outs = [stereo(outputs.as_mut_ptr())];
    // Both pointer tables and their n-frame channels live through this
    // synchronous call. Only explicitly paired ports share sample memory.
    let input = unsafe { InputAudioBuffers::from_raw_buffers(&ins, n as u32) };
    let mut output = unsafe { OutputAudioBuffers::from_raw_buffers(&mut outs, n as u32) };
    render(&input, &mut output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stereo_ports_respect_pairing_and_block_length() {
        for paired in [false, true] {
            let mut scratch = [vec![0.; 8], vec![0.; 8]];
            let mut left = [1., 2.];
            let mut right = [3., 4.];
            assert!(with_stereo_buffers(
                &mut left,
                &mut right,
                paired,
                &mut scratch,
                |input, output| {
                    assert_eq!(input.frames_count(), Some(2));
                    let src = input.as_raw_buffers()[0];
                    let dst = output.as_raw_buffers()[0];
                    assert_eq!((src.channel_count, dst.channel_count), (2, 2));
                    // Both ports expose two valid f32 channels for this block.
                    unsafe {
                        for channel in 0..2 {
                            let x = *src.data32.add(channel);
                            let y = *dst.data32.add(channel);
                            assert_eq!(x == y, paired);
                            *y.add(1) = *x * 0.5;
                        }
                    }
                    true
                }
            ));
            assert_eq!(left, [1., 0.5]);
            assert_eq!(right, [3., 1.5]);
        }
    }

    #[test]
    fn insufficient_scratch_skips_native_call() {
        assert!(!with_stereo_buffers(
            &mut [0.],
            &mut [0.],
            false,
            &mut [vec![], vec![]],
            |_, _| true
        ));
    }
}
