//! One worker per insert. Only process() runs on the mixer thread.
use crate::{
    client::{Client, ClientError},
    protocol::{Payload, Request, Response, State},
    shm::{AudioClient, Probe},
};
use astral_engine::AudioPlugin;
use astral_plugin_host::{Vst3State, preset::PresetSlot};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{
    path::Path,
    sync::mpsc::{self, SyncSender},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

const LIMIT: Duration = Duration::from_secs(10);
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Cannot start {}: {source}. Install astral-vst-host.exe beside astral-app.exe or disable Sandbox VST3.",path.display())]
    Spawn {
        path: std::path::PathBuf,
        source: ClientError,
    },
    #[error(transparent)]
    Client(#[from] ClientError),
    #[error("Sandbox VST3: {0}")]
    Worker(String),
    #[error("Unexpected VST3 worker response")]
    Protocol,
    #[error("VST3 control thread stopped")]
    Closed,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    State(#[from] base64::DecodeError),
}
type Result<T> = std::result::Result<T, Error>;
type Command = (Request, SyncSender<Result<Payload>>);
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum Health {
    Ok,
    Reloading,
    Crashed { reason: String },
}

#[derive(Default)]
struct Monitor {
    failed: AtomicBool,
    editing: AtomicBool,
    has_sidechain: AtomicBool,
    editor_error: Mutex<Option<String>>,
    reason: Mutex<Option<String>>,
    reloading: AtomicBool,
    state: Mutex<Option<Arc<Vst3State>>>,
    changed: AtomicBool,
}
impl Monitor {
    fn editor_result(&self, reply: &Result<Payload>) {
        if let Ok(Payload::State(bytes)) = reply {
            let _ = self.cache(bytes);
        }
        let editing = matches!(reply, Ok(Payload::Editor(true)));
        if let Err(e) = reply {
            *self.editor_error.lock().unwrap_or_else(|e| e.into_inner()) = Some(e.to_string());
        }
        if self.editing.swap(editing, Ordering::AcqRel) != editing || reply.is_err() {
            self.changed.store(true, Ordering::Release);
        }
    }
    fn crash(&self, reason: String) {
        self.editing.store(false, Ordering::Release);
        *self.reason.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(reason.chars().take(200).collect());
        self.failed.store(true, Ordering::Release);
        self.changed.store(true, Ordering::Release);
    }
    fn cache(&self, bytes: &State) -> Result<()> {
        let snapshot = decode(bytes)?;
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.as_deref() != Some(&snapshot) {
            *state = Some(Arc::new(snapshot));
            self.changed.store(true, Ordering::Release);
        }
        Ok(())
    }
}
fn decode(bytes: &State) -> Result<Vst3State> {
    Ok(Vst3State {
        component_state: STANDARD.decode(&bytes.component)?,
        controller_state: bytes
            .controller
            .as_ref()
            .map(|c| STANDARD.decode(c))
            .transpose()?,
    })
}

#[derive(Clone)]
pub struct Handle {
    monitor: Arc<Monitor>,
    pid: u32,
    commands: std::sync::Weak<SyncSender<Command>>,
}
impl Handle {
    pub fn editing(&self) -> bool {
        self.monitor.editing.load(Ordering::Acquire)
    }
    pub fn has_sidechain(&self) -> bool {
        self.monitor.has_sidechain.load(Ordering::Acquire)
    }
    pub fn take_editor_error(&self) -> Option<String> {
        self.monitor
            .editor_error
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
    }
    pub fn toggle_editor(&self) -> Result<()> {
        let request = if self.editing() {
            Request::CloseEditor
        } else {
            Request::OpenEditor
        };
        let (reply, rx) = mpsc::sync_channel(1);
        self.commands
            .upgrade()
            .ok_or(Error::Closed)?
            .send((request, reply))
            .map_err(|_| Error::Closed)?;
        rx.recv().map_err(|_| Error::Closed)??;
        Ok(())
    }
    pub fn pid(&self) -> u32 {
        self.pid
    }
    pub fn health(&self) -> Health {
        if self.monitor.reloading.load(Ordering::Acquire) {
            return Health::Reloading;
        }
        match self
            .monitor
            .reason
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
        {
            None => Health::Ok,
            Some(reason) => Health::Crashed { reason },
        }
    }
    pub fn reload(
        &self,
        binary: &Path,
        slot: &PresetSlot,
        rate: u32,
        max: usize,
    ) -> Result<Reload> {
        // Crashed is published only after the supervisor reaps the old process.
        if !self.monitor.failed.load(Ordering::Acquire)
            || self.monitor.reloading.swap(true, Ordering::AcqRel)
        {
            return Err(Error::Worker("Insert is not awaiting reload".into()));
        }
        self.monitor.changed.store(true, Ordering::Release);
        let path = binary.to_owned();
        let mut preset = slot.clone();
        if let Some(state) = self.cached_state() {
            preset.component_state = Some(state.component_state.clone());
            preset.controller_state.clone_from(&state.controller_state);
        }
        match thread::Builder::new()
            .name("vst-reload".into())
            .spawn(move || Insert::load(&path, &mut preset, rate, max))
        {
            Ok(job) => Ok(Reload {
                job: Some(job),
                previous: self.clone(),
            }),
            Err(e) => {
                self.reload_failed(e.to_string());
                Err(e.into())
            }
        }
    }
    pub fn reload_failed(&self, reason: String) {
        self.monitor.crash(reason);
        self.monitor.reloading.store(false, Ordering::Release);
        self.monitor.changed.store(true, Ordering::Release);
    }
    pub fn cached_state(&self) -> Option<Arc<Vst3State>> {
        self.monitor
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
    pub fn take_changed(&self) -> bool {
        self.monitor.changed.swap(false, Ordering::AcqRel)
    }
}

pub struct Reload {
    previous: Handle,
    job: Option<thread::JoinHandle<Result<Insert>>>,
}
impl Reload {
    pub fn finished(&self) -> bool {
        self.job.as_ref().is_some_and(|job| job.is_finished())
    }
    pub fn finish(mut self) -> Result<Insert> {
        let result = self
            .job
            .take()
            .ok_or(Error::Closed)?
            .join()
            .unwrap_or(Err(Error::Closed));
        if let Err(e) = &result {
            self.previous.reload_failed(e.to_string());
        }
        result
    }
}
impl Drop for Reload {
    fn drop(&mut self) {
        // A removed slot or exiting app must not leave a spawn in flight.
        if let Some(job) = self.job.take() {
            let _ = job.join();
        }
    }
}

fn exchange(client: &mut Client, request: &Request, limit: Duration) -> Result<Payload> {
    match client.request(request, limit)? {
        Response::Ok(data) => Ok(data),
        Response::Err { code, message } => Err(Error::Worker(format!("{code}: {message}"))),
    }
}

fn supervise(
    client: &mut Client,
    rx: mpsc::Receiver<Command>,
    monitor: &Monitor,
    probe: Probe,
) -> Result<()> {
    let mut attached = false;
    let mut next = Instant::now();
    let mut pending = None;
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(()),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Ok((request, reply)) => {
                let result = exchange(client, &request, LIMIT);
                if matches!(request, Request::OpenEditor | Request::CloseEditor) {
                    monitor.editor_result(&result);
                }
                if let Ok(payload) = &result {
                    match (&request, payload) {
                        (Request::SetState { bytes }, _) | (_, Payload::State(bytes)) => {
                            let _ = monitor.cache(bytes);
                        }
                        (Request::AttachAudio { .. }, _) => {
                            attached = true;
                            next = Instant::now() + Duration::from_secs(2);
                        }
                        (Request::SetParam { .. }, _) => {
                            next = Instant::now() + Duration::from_millis(300)
                        }
                        _ => {}
                    }
                }
                let fatal = match &result {
                    Err(Error::Client(e)) => Some(e.to_string()),
                    _ => None,
                };
                let _ = reply.send(result);
                if let Some(reason) = fatal {
                    return Err(Error::Worker(reason));
                }
            }
        }
        if !attached {
            continue;
        }
        client.check()?;
        if probe.faulted() {
            return Err(Error::Worker("Audio processor faulted".into()));
        }
        // One outstanding sequence across many polls indicates a hung DSP,
        // unlike isolated block timeouts under scheduler pressure.
        pending = match (pending, probe.pending()) {
            (Some((old, since)), Some(seq)) if old == seq => {
                if Instant::now().duration_since(since) > Duration::from_secs(2) {
                    return Err(Error::Worker("Audio processor stopped responding".into()));
                }
                Some((seq, since))
            }
            (_, seq) => seq.map(|s| (s, Instant::now())),
        };
        if monitor.editing.load(Ordering::Acquire) {
            let status = exchange(client, &Request::EditorStatus, Duration::from_secs(2));
            monitor.editor_result(&status);
            if let Err(e @ Error::Client(_)) = status {
                return Err(e);
            }
        }
        if Instant::now() >= next {
            match exchange(client, &Request::GetState, Duration::from_secs(2)) {
                Ok(Payload::State(bytes)) => {
                    let _ = monitor.cache(&bytes);
                }
                Err(e @ Error::Client(_)) => return Err(e),
                _ => {} // A rejected capture must never replace the previous valid chunk.
            }
            next = Instant::now() + Duration::from_secs(2);
        }
    }
}

struct Control {
    handle: Handle,
    tx: Option<Arc<SyncSender<Command>>>,
    thread: Option<thread::JoinHandle<()>>,
}
impl Control {
    fn start(binary: &Path, probe: Probe) -> Result<Self> {
        // Client owns a blocking Tokio runtime. Never enter it from Tauri's runtime.
        let monitor = Arc::new(Monitor::default());
        let worker = Arc::clone(&monitor);
        let path = binary.to_owned();
        let (tx, rx) = mpsc::sync_channel::<Command>(0);
        let (started, status) = mpsc::sync_channel(1);
        let thread = thread::Builder::new()
            .name("vst-control".into())
            .spawn(move || {
                let mut client = match Client::spawn(&path, LIMIT) {
                    Ok(client) => client,
                    Err(source) => {
                        let _ = started.send(Err(Error::Spawn { path, source }));
                        return;
                    }
                };
                let _ = started.send(Ok(client.pid()));
                if let Err(err) = supervise(&mut client, rx, &worker, probe) {
                    client.terminate();
                    worker.crash(err.to_string());
                    return;
                }
                let _ = client.request(&Request::DetachAudio, Duration::from_secs(1));
                let _ = client.shutdown();
            })?;
        let pid = status.recv().map_err(|_| Error::Closed)??;
        let tx = Arc::new(tx);
        let control = Self {
            handle: Handle {
                monitor,
                pid,
                commands: Arc::downgrade(&tx),
            },
            tx: Some(tx),
            thread: Some(thread),
        };

        Ok(control)
    }
    fn request(&self, request: Request) -> Result<Payload> {
        let (reply, rx) = mpsc::sync_channel(1);
        self.tx
            .as_ref()
            .ok_or(Error::Closed)?
            .send((request, reply))
            .map_err(|_| Error::Closed)?;
        rx.recv().map_err(|_| Error::Closed)?
    }
    fn ack(&self, request: Request) -> Result<()> {
        match self.request(request)? {
            Payload::Ack => Ok(()),
            _ => Err(Error::Protocol),
        }
    }
}
impl Drop for Control {
    fn drop(&mut self) {
        // FxChain retirement occurs off the audio thread. Join before unmapping.
        self.tx.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
pub struct Insert {
    control: Control,
    audio: AudioClient,
    left: Vec<f32>,
    right: Vec<f32>,
    latency: usize,
    has_sidechain: bool,
}
impl Insert {
    pub fn load(binary: &Path, slot: &mut PresetSlot, rate: u32, max: usize) -> Result<Self> {
        let (audio, attach) = AudioClient::create_polling(
            rate,
            max.try_into()
                .map_err(|_| std::io::ErrorKind::InvalidInput)
                .map_err(std::io::Error::from)?,
        )?;
        let control = Control::start(binary, audio.probe())?;
        control.ack(Request::Load {
            path: slot.path.clone(),
            class_id: (!slot.id.is_empty()).then(|| slot.id.clone()),
            sample_rate: rate,
            block_size: max,
        })?;
        let mut insert = Self {
            control,
            audio,
            left: vec![0.; max],
            right: vec![0.; max],
            latency: 0,
            has_sidechain: false,
        };
        if let Some(component) = &slot.component_state {
            insert.set_state(component, slot.controller_state.as_deref())?;
        }
        let Payload::Info {
            name,
            latency_samples,
            has_sidechain,
            ..
        } = insert.control.request(Request::GetInfo)?
        else {
            return Err(Error::Protocol);
        };
        insert.latency = latency_samples;
        insert.has_sidechain = has_sidechain;
        insert
            .control
            .handle
            .monitor
            .has_sidechain
            .store(has_sidechain, Ordering::Release);
        // Stateless plugins may reject capture. Preserve any successful restore.
        let _ = insert.control.request(Request::GetState);
        insert.control.ack(attach)?;
        slot.name = name;
        Ok(insert)
    }
    pub fn has_sidechain(&self) -> bool {
        self.has_sidechain
    }
    pub fn handle(&self) -> Handle {
        self.control.handle.clone()
    }
    pub fn bypass_count(&self) -> u64 {
        self.audio.bypass_count()
    }
    pub fn set_param(&self, id: u32, value: f64) -> Result<()> {
        self.control.ack(Request::SetParam { id, value })
    }
    pub fn get_param(&self, id: u32) -> Result<f64> {
        match self.control.request(Request::GetParam { id })? {
            Payload::Value(value) => Ok(value),
            _ => Err(Error::Protocol),
        }
    }
    pub fn set_state(&self, component: &[u8], controller: Option<&[u8]>) -> Result<()> {
        self.control.ack(Request::SetState {
            bytes: State {
                component: STANDARD.encode(component),
                controller: controller.map(|c| STANDARD.encode(c)),
            },
        })
    }
    pub fn get_state(&self) -> Result<Vst3State> {
        let Payload::State(bytes) = self.control.request(Request::GetState)? else {
            return Err(Error::Protocol);
        };
        decode(&bytes)
    }
}
impl AudioPlugin for Insert {
    // Load already prepared the worker for this graph's exact rate and capacity.
    fn prepare(&mut self, _: u32, _: usize) {}
    fn reset(&mut self) {}
    fn latency_samples(&self) -> usize {
        self.latency
    }
    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.process_with_sidechain(left, right, None);
    }
    fn process_with_sidechain(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        sidechain: Option<(&[f32], &[f32])>,
    ) {
        if self.control.handle.monitor.failed.load(Ordering::Acquire) {
            return;
        }
        let n = left.len();
        if n != right.len() || n > self.left.len() {
            return;
        }
        let key = if self.has_sidechain { sidechain } else { None };
        // process_block_with_sidechain further clamps the budget to 75% of the actual block.
        if self.audio.process_block_with_sidechain(
            [left, right],
            [&mut self.left, &mut self.right],
            key,
            n,
            Duration::from_millis(4),
        ) {
            left.copy_from_slice(&self.left[..n]);
            right.copy_from_slice(&self.right[..n]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn handle() -> Handle {
        Handle {
            monitor: Arc::new(Monitor::default()),
            pid: 0,
            commands: std::sync::Weak::new(),
        }
    }
    #[test]
    fn serialized_health_tracks_retry_and_replacement() -> serde_json::Result<()> {
        let old = handle();
        assert_eq!(serde_json::to_value(old.health())?, json!({"status":"ok"}));
        old.monitor.crash("worker exited".into());
        assert_eq!(
            serde_json::to_value(old.health())?,
            json!({"status":"crashed","reason":"worker exited"})
        );
        old.monitor.reloading.store(true, Ordering::Release);
        assert_eq!(
            serde_json::to_value(old.health())?,
            json!({"status":"reloading"})
        );
        old.reload_failed("load failed".into());
        assert_eq!(
            serde_json::to_value(old.health())?,
            json!({"status":"crashed","reason":"load failed"})
        );
        old.monitor.reloading.store(true, Ordering::Release);
        assert_eq!(
            serde_json::to_value(old.health())?,
            json!({"status":"reloading"})
        );
        let replacement = handle();
        assert_eq!(
            serde_json::to_value(replacement.health())?,
            json!({"status":"ok"})
        );
        Ok(())
    }

    #[test]
    fn invalid_controller_cannot_replace_last_good_state() -> Result<()> {
        let handle = handle();
        let bytes = State {
            component: STANDARD.encode([1, 2]),
            controller: Some(STANDARD.encode([3])),
        };
        handle.monitor.cache(&bytes)?;
        assert!(handle.take_changed());
        let bad = State {
            component: STANDARD.encode([4]),
            controller: Some("!".into()),
        };
        assert!(handle.monitor.cache(&bad).is_err());
        assert!(!handle.take_changed());
        assert_eq!(handle.cached_state().as_deref(), Some(&decode(&bytes)?));
        Ok(())
    }
    #[test]
    fn editor_and_crash_notifications_are_independent() {
        let handle = handle();
        handle.monitor.editor_result(&Ok(Payload::Editor(true)));
        assert!(handle.editing() && handle.take_changed());
        handle.monitor.editor_result(&Ok(Payload::Editor(true)));
        assert!(!handle.take_changed());
        handle.monitor.editor_result(&Ok(Payload::Editor(false)));
        assert!(!handle.editing() && handle.take_changed());
        assert_eq!(handle.health(), Health::Ok);
        handle.monitor.editor_result(&Ok(Payload::Editor(true)));
        handle.monitor.crash("exit".into());
        assert!(!handle.editing());
        assert!(matches!(handle.health(), Health::Crashed { .. }));
    }
}
