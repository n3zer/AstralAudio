use super::{Result, Vst3Error, check};
use crate::window::{self, Window, WindowSlot};
use ::vst3::{
    Class, ComPtr, ComWrapper,
    Steinberg::{Vst::*, *},
};
use std::{
    ffi::c_void,
    ptr,
    sync::atomic::{AtomicBool, AtomicPtr, Ordering},
};

use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;

struct Frame {
    hwnd: AtomicPtr<c_void>,
    thread: std::thread::ThreadId,
    view: *mut IPlugView,
    resizing: AtomicBool,
}
impl Class for Frame {
    type Interfaces = (IPlugFrame,);
}
impl IPlugFrameTrait for Frame {
    unsafe fn resizeView(&self, view: *mut IPlugView, size: *mut ViewRect) -> tresult {
        let hwnd = self.hwnd.load(Ordering::Acquire);
        if self.thread != std::thread::current().id()
            || hwnd.is_null()
            || view != self.view
            || size.is_null()
        {
            return kInvalidArgument;
        }
        // SetWindowPos and onSize can both reenter resizeView on this thread.
        if self.resizing.swap(true, Ordering::Relaxed) {
            return kResultFalse;
        }
        let result = unsafe {
            if resize(hwnd, &*size) {
                let result = ::vst3::ComRef::from_raw_unchecked(view).onSize(size);
                if resize(hwnd, &*size) {
                    result
                } else {
                    kResultFalse
                }
            } else {
                kResultFalse
            }
        };
        self.resizing.store(false, Ordering::Relaxed);
        result
    }
}
fn resize(hwnd: *mut c_void, r: &ViewRect) -> bool {
    window::resize(
        hwnd,
        r.right.saturating_sub(r.left),
        r.bottom.saturating_sub(r.top),
    )
}

pub(super) fn run(
    edit: &ComPtr<IEditController>,
    owner: Option<isize>,
    slot: Option<&WindowSlot>,
    close: Option<&AtomicBool>,
    mut tick: impl FnMut() -> Result<std::time::Duration>,
) -> Result<()> {
    let parent = Window::new(owner, slot)?;
    unsafe {
        let view = ComPtr::from_raw(edit.createView(c"editor".as_ptr()))
            .ok_or(Vst3Error::Call("createView"))?;
        let platform = c"HWND".as_ptr();
        check(view.isPlatformTypeSupported(platform), "HWND")?;
        let frame = ComWrapper::new(Frame {
            hwnd: AtomicPtr::new(parent.hwnd),
            thread: std::thread::current().id(),
            view: view.as_ptr(),
            resizing: AtomicBool::new(false),
        });
        let interface = frame.as_com_ref::<IPlugFrame>().ok_or(Vst3Error::Missing)?;
        check(view.setFrame(interface.as_ptr()), "setFrame")?;
        let scale = view.cast::<IPlugViewContentScaleSupport>();
        let update_scale = |dpi: u32| {
            if dpi != 0
                && let Some(support) = &scale
            {
                support.setContentScaleFactor(dpi as f32 / 96.);
            }
        };
        let result = (|| {
            let mut dpi = GetDpiForWindow(parent.hwnd);
            update_scale(dpi);
            let mut rect = ViewRect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if view.getSize(&mut rect) == kResultOk {
                resize(parent.hwnd, &rect);
            }
            check(view.attached(parent.hwnd, platform), "attached")?;
            let result = (|| {
                let mut sync_size = || -> Result<()> {
                    check(view.getSize(&mut rect), "getSize")?;
                    check(
                        interface.resizeView(view.as_ptr(), &mut rect),
                        "editor size",
                    )
                };
                sync_size()?;
                parent.show();
                sync_size()?;
                let mut next = std::time::Instant::now();
                while parent.open() && !close.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
                    let current = GetDpiForWindow(parent.hwnd);
                    if current != dpi {
                        dpi = current;
                        update_scale(dpi);
                        sync_size()?;
                    }
                    let now = std::time::Instant::now();
                    if now >= next {
                        let period = tick()?;
                        // Don't replay missed blocks after a modal dialog.
                        next = (next + period).max(now);
                    }
                    let wait = next.saturating_duration_since(std::time::Instant::now());
                    if !window::pump(wait.as_micros().div_ceil(1000).min(10) as u32) {
                        break;
                    }
                }
                Ok(())
            })();
            result.and(check(view.removed(), "removed"))?;
            // Commit gestures completed during teardown before state capture.
            tick().map(|_| ())
        })();
        frame.hwnd.store(ptr::null_mut(), Ordering::Release);
        view.setFrame(ptr::null_mut());
        // Release the view before `frame` and before `parent` destroys the host HWND.
        drop(view);
        result
    }
}
