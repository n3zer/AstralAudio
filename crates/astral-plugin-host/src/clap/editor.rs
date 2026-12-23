use super::*;
use crate::window;
use clack_extensions::gui::*;
use std::sync::atomic::{AtomicU8, AtomicU64};

#[derive(Default)]
pub(super) struct Requests {
    size: AtomicU64,
    closed: AtomicU8,
    embedded: AtomicBool,
}
impl HostGuiImpl for Host {
    fn resize_hints_changed(&self) {}
    fn request_resize(&self, size: GuiSize) -> Result<(), HostError> {
        if !self.gui.embedded.load(Ordering::Acquire)
            || !(1..=32767).contains(&size.width)
            || !(1..=32767).contains(&size.height)
        {
            return Err(HostError::Message("unsupported size"));
        }
        // Publish both dimensions together even if the callback arrives off-thread.
        self.gui.size.store(
            (u64::from(size.width) << 32) | u64::from(size.height),
            Ordering::Release,
        );
        Ok(())
    }
    fn request_show(&self) -> Result<(), HostError> {
        Err(HostError::Message("host controls visibility"))
    }
    fn request_hide(&self) -> Result<(), HostError> {
        self.closed(false);
        Ok(())
    }
    fn closed(&self, destroyed: bool) {
        self.gui
            .closed
            .fetch_max(if destroyed { 2 } else { 1 }, Ordering::Release);
    }
}
pub(super) fn run(
    instance: &mut PluginInstance<Host>,
    owner: Option<isize>,
    slot: Option<&window::WindowSlot>,
    mut service: impl FnMut(&mut PluginInstance<Host>) -> bool,
) -> Result<(), ClapError> {
    let handle = instance.plugin_handle();
    let gui = handle
        .get_extension::<PluginGui>()
        .ok_or(ClapError::Editor)?;
    let config = [false, true]
        .map(|is_floating| GuiConfiguration {
            api_type: GuiApiType::WIN32,
            is_floating,
        })
        .into_iter()
        .find(|c| gui.is_api_supported(&handle, *c))
        .ok_or(ClapError::Editor)?;
    let parent = if config.is_floating {
        None
    } else {
        Some(window::Window::new(owner, slot)?)
    };
    instance.access_shared_handler(|h| {
        h.gui.closed.store(0, Ordering::Release);
        h.gui.size.store(0, Ordering::Release);
        h.gui.embedded.store(parent.is_some(), Ordering::Release);
    });
    let handle = instance.plugin_handle();
    if gui.create(&handle, config).is_err() {
        instance.access_shared_handler(|h| h.gui.embedded.store(false, Ordering::Release));
        return Err(ClapError::Editor);
    }
    let result = (|| {
        let handle = instance.plugin_handle();
        if let Some(p) = &parent {
            let size = gui.get_size(&handle).ok_or(ClapError::Editor)?;
            if !window::resize(p.hwnd, size.width as i32, size.height as i32) {
                return Err(ClapError::Editor);
            }
            unsafe { gui.set_parent(&handle, Window::from_win32_hwnd(p.hwnd)) }
                .map_err(|_| ClapError::Editor)?;
            p.show();
        }
        gui.show(&handle).map_err(|_| ClapError::Editor)?;
        while parent.as_ref().is_none_or(window::Window::open) && window::pump(10) {
            if !service(instance) {
                break;
            }
            if instance.access_shared_handler(|h| h.flush.swap(false, Ordering::Acquire)) {
                flush_inactive(instance);
            }
            let (closed, size, callback) = instance.access_shared_handler(|h| {
                (
                    h.gui.closed.load(Ordering::Acquire),
                    h.gui.size.swap(0, Ordering::Acquire),
                    h.callback.swap(false, Ordering::Acquire),
                )
            });
            if closed != 0 {
                break;
            }
            if let Some(p) = &parent
                && size != 0
                && !window::resize(p.hwnd, (size >> 32) as i32, size as i32)
            {
                return Err(ClapError::Editor);
            }
            if callback {
                instance.call_on_main_thread_callback()
            }
        }
        Ok(())
    })();
    let destroyed = instance.access_shared_handler(|h| {
        h.gui.embedded.store(false, Ordering::Release);
        h.gui.closed.load(Ordering::Acquire) == 2
    });
    let handle = instance.plugin_handle();
    if !destroyed {
        let _ = gui.hide(&handle);
    }
    gui.destroy(&handle);
    if !destroyed && instance.inactive_plugin_handle().is_some() {
        flush_inactive(instance);
    } else if instance.inactive_plugin_handle().is_none() {
        // Bound the wait if the device stops concurrently. Only the control thread waits.
        let pending = instance.access_shared_handler(|h| Arc::clone(&h.snapshot));
        pending.store(true, Ordering::Release);
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(100);
        while pending.load(Ordering::Acquire) && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
    result
}

fn flush_inactive(instance: &mut PluginInstance<Host>) {
    if let Some(mut inactive) = instance.inactive_plugin_handle()
        && let Some(params) = inactive.get_extension::<PluginParams>()
    {
        params.flush(
            &mut inactive,
            &InputEvents::empty(),
            &mut OutputEvents::void(),
        );
    }
}
