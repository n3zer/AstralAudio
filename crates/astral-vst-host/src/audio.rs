use super::*;
use astral_vst_host::shm::{Render, Worker};
use std::{
    ptr,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicPtr, Ordering::*},
    },
};

// A null slot means the other thread owns the processor. Audio never waits
// for a controller/state operation and leaves pending edits for the next block.
struct Slot(AtomicPtr<Vst3Plugin>);
impl Slot {
    fn with<T>(&self, f: impl FnOnce(&mut Vst3Plugin) -> T) -> Option<T> {
        let p = self.0.swap(ptr::null_mut(), Acquire);
        if p.is_null() {
            return None;
        }
        struct Return<'a>(&'a Slot, *mut Vst3Plugin);
        impl Drop for Return<'_> {
            fn drop(&mut self) {
                self.0.0.store(self.1, Release);
            }
        }
        let _return = Return(self, p);
        // Only the successful swap owns the allocation until Return publishes it.
        Some(f(unsafe { &mut *p }))
    }
    fn take(&self) -> Option<Vst3Plugin> {
        let p = self.0.swap(ptr::null_mut(), Acquire);
        if p.is_null() {
            None
        } else {
            Some(*unsafe { Box::from_raw(p) })
        }
    }
}
impl Drop for Slot {
    fn drop(&mut self) {
        self.take();
    }
}
struct Editor {
    close: Arc<AtomicBool>,
    window: astral_plugin_host::Vst3Editor,
    thread: std::thread::JoinHandle<Result<astral_plugin_host::Vst3State, Vst3Error>>,
}
pub(super) struct Audio {
    editor: Option<Editor>,
    config: (u32, usize),
    worker: Worker,
    slot: Arc<Slot>,
}
impl Audio {
    pub fn attach(
        plugin: &mut Option<Vst3Plugin>,
        (rate, max): (u32, usize),
        request: &Request,
    ) -> Result<Self, Response> {
        let plugin_ref = plugin
            .as_ref()
            .ok_or_else(|| error("not_loaded", "load a plugin first"))?;
        let failed = plugin_ref.failure_flag();
        let slot = Arc::new(Slot(AtomicPtr::new(ptr::null_mut())));
        let processor = Arc::clone(&slot);
        let worker =
            Worker::attach_with_sidechain(request, rate, max, move |left, right, key, edits| {
                processor
                    .with(|p| {
                        for edit in edits {
                            p.queue_processor_edit(edit.id, edit.value);
                        }
                        if key.is_some() && p.has_sidechain() {
                            p.process_with_sidechain(left, right, key);
                        } else {
                            p.process_with_sidechain(left, right, None);
                        }
                        if failed.load(Relaxed) {
                            Render::Failed
                        } else {
                            Render::Processed
                        }
                    })
                    .unwrap_or(Render::Busy)
            })
            .map_err(|e| error("attach_failed", e))?;
        if let Some(p) = plugin.take() {
            slot.0.store(Box::into_raw(Box::new(p)), Release);
        }
        Ok(Self {
            worker,
            slot,
            editor: None,
            config: (rate, max),
        })
    }
    fn exclusive<T>(&self, mut f: impl FnMut(&mut Vst3Plugin) -> T) -> T {
        loop {
            if let Some(result) = self.slot.with(&mut f) {
                return result;
            }
            std::thread::yield_now();
        }
    }
    fn close_editor(&mut self) -> Result<Payload, Response> {
        let Some(editor) = self.editor.take() else {
            return Ok(Payload::Editor(false));
        };
        editor.close.store(true, Relaxed);
        let state = editor
            .thread
            .join()
            .map_err(|_| error("editor", "Editor thread failed"))?
            .map_err(plugin_error)?;
        self.exclusive(|p| p.set_state(&state.component_state, state.controller_state.as_deref()))
            .map_err(plugin_error)?;
        Ok(Payload::State(State {
            component: STANDARD.encode(state.component_state),
            controller: state.controller_state.map(|s| STANDARD.encode(s)),
        }))
    }
    pub fn control(&mut self, request: Request) -> Result<Payload, Response> {
        match request {
            Request::OpenEditor => {
                if let Some(editor) = &self.editor {
                    if !editor.thread.is_finished() {
                        editor.window.focus();
                        return Ok(Payload::Editor(true));
                    }
                    let _ = self.close_editor()?;
                }
                let (view, initial) = self.exclusive(|p| (p.editor(), p.get_state().ok()));
                let window = view.clone();
                let close = Arc::new(AtomicBool::new(false));
                let signal = Arc::clone(&close);
                let (rate, max) = self.config;
                // Keep the worker HWND unowned so a hung plugin cannot attach input queues
                // to astral-app; the host grants foreground rights via AllowSetForegroundWindow.
                let thread = std::thread::Builder::new()
                    .name("vst-editor".into())
                    .spawn(move || view.run_with_close(initial, rate, max, Some(signal)))
                    .map_err(|e| error("editor", e))?;
                self.editor = Some(Editor {
                    thread,
                    window,
                    close,
                });
                Ok(Payload::Editor(true))
            }
            Request::EditorStatus
                if self
                    .editor
                    .as_ref()
                    .is_some_and(|e| !e.thread.is_finished()) =>
            {
                Ok(Payload::Editor(true))
            }
            Request::EditorStatus | Request::CloseEditor => self.close_editor(),
            _ => {
                let mut request = Some(request);
                self.exclusive(|p| match request.take() {
                    Some(r) => control(p, r, true),
                    None => Err(error("invalid_request", "Already handled")),
                })
            }
        }
    }
    pub fn detach(mut self) -> Option<Vst3Plugin> {
        let _ = self.close_editor();
        drop(self.worker);
        self.slot.take()
    }
}
