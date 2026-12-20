use super::{Result, Vst3Error, check};
use crate::window::{self, Window};
use ::vst3::{
    Class, ComPtr, ComWrapper,
    Steinberg::{Vst::*, *},
};
use std::{
    ffi::c_void,
    ptr,
    sync::atomic::{AtomicBool, AtomicPtr, Ordering},
};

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
                ::vst3::ComRef::from_raw_unchecked(view).onSize(size)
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

pub(super) fn run(edit: &ComPtr<IEditController>, flush: impl Fn() -> Result<()>) -> Result<()> {
    let parent = Window::new()?;
    unsafe {
        let view = ComPtr::from_raw(edit.createView(c"editor".as_ptr()))
            .ok_or(Vst3Error::Call("createView"))?;
        let platform = c"HWND".as_ptr();
        check(view.isPlatformTypeSupported(platform), "HWND")?;
        let frame = ComWrapper::new(Frame {
            hwnd: AtomicPtr::new(parent.0),
            thread: std::thread::current().id(),
            view: view.as_ptr(),
            resizing: AtomicBool::new(false),
        });
        let interface = frame.as_com_ref::<IPlugFrame>().ok_or(Vst3Error::Missing)?;
        check(view.setFrame(interface.as_ptr()), "setFrame")?;
        let result = (|| {
            let mut rect = ViewRect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if view.getSize(&mut rect) == kResultOk {
                resize(parent.0, &rect);
            }
            check(view.attached(parent.0, platform), "attached")?;
            let result = if view.getSize(&mut rect) == kResultOk && resize(parent.0, &rect) {
                parent.show();
                (|| {
                    while parent.open() && window::pump() {
                        flush()?;
                    }
                    flush()
                })()
            } else {
                Err(Vst3Error::Call("editor size"))
            };
            result.and(check(view.removed(), "removed"))
        })();
        frame.hwnd.store(ptr::null_mut(), Ordering::Release);
        view.setFrame(ptr::null_mut());
        result
    }
}
