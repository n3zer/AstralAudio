use std::{
    io, ptr,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicIsize, Ordering},
    },
};
use windows_sys::Win32::{
    Foundation::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow},
        WindowsAndMessaging::*,
    },
};

const STYLE: u32 = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;

// Defer destruction until the plugin has released its child windows.
unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if msg == WM_DPICHANGED && l != 0 {
            // Windows suggests an outer rectangle. The view negotiates its
            // new physical client size after the DPI transition.
            let r = *(l as *const RECT);
            SetWindowPos(
                hwnd,
                ptr::null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            return 0;
        }
        if msg == WM_CLOSE {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 1);
            return 0;
        }
        DefWindowProcW(hwnd, msg, w, l)
    }
}

fn owner_ex_style(topmost: bool) -> u32 {
    if topmost { WS_EX_TOPMOST } else { 0 }
}

unsafe fn is_topmost(hwnd: HWND) -> bool {
    unsafe { (GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST) != 0 }
}

unsafe fn valid_owner(owner: Option<isize>) -> HWND {
    match owner {
        Some(raw) if raw != 0 && unsafe { IsWindow(raw as HWND) } != 0 => raw as HWND,
        _ => ptr::null_mut(),
    }
}

/// Restores a minimized window and raises it to the top of its Z-order band without forcing topmost.
pub(crate) fn bring_to_front(hwnd: HWND) -> bool {
    if hwnd.is_null() {
        return false;
    }
    unsafe {
        if IsWindow(hwnd) == 0 || GetWindowLongPtrW(hwnd, GWLP_USERDATA) != 0 {
            return false;
        }
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        } else {
            ShowWindow(hwnd, SW_SHOW);
        }
        SetWindowPos(hwnd, HWND_TOP, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        SetForegroundWindow(hwnd);
        true
    }
}

#[derive(Clone, Default)]
pub(crate) struct WindowSlot(Arc<AtomicIsize>);

impl WindowSlot {
    pub(crate) fn focus(&self) -> bool {
        let raw = self.0.load(Ordering::Acquire);
        raw != 0 && bring_to_front(raw as HWND)
    }

    pub(crate) fn set_owner(&self, owner: Option<isize>) {
        let raw = self.0.load(Ordering::Acquire);
        if raw == 0 {
            return;
        }
        unsafe {
            let hwnd = raw as HWND;
            if IsWindow(hwnd) == 0 {
                return;
            }
            let owner_hwnd = valid_owner(owner);
            let topmost = !owner_hwnd.is_null() && is_topmost(owner_hwnd);
            SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, owner_hwnd as isize);
            // Match the owner's Z-order band so an owned window is never trapped behind a topmost owner.
            if topmost != is_topmost(hwnd) {
                SetWindowPos(
                    hwnd,
                    if topmost {
                        HWND_TOPMOST
                    } else {
                        HWND_NOTOPMOST
                    },
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    }
}

pub struct Window {
    pub hwnd: HWND,
    slot: Option<WindowSlot>,
}
impl Window {
    pub fn new(owner: Option<isize>, slot: Option<&WindowSlot>) -> io::Result<Self> {
        static CLASS: OnceLock<u16> = OnceLock::new();
        unsafe {
            let instance = GetModuleHandleW(ptr::null());
            let name = windows_sys::w!("AstralAudio Editor");
            if *CLASS.get_or_init(|| {
                RegisterClassW(&WNDCLASSW {
                    lpfnWndProc: Some(procedure),
                    hInstance: instance,
                    lpszClassName: name,
                    hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
                    ..Default::default()
                })
            }) == 0
            {
                return Err(io::Error::last_os_error());
            }
            let owner_hwnd = valid_owner(owner);
            let ex_style = owner_ex_style(!owner_hwnd.is_null() && is_topmost(owner_hwnd));
            let hwnd = CreateWindowExW(
                ex_style,
                name,
                name,
                STYLE,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                640,
                480,
                owner_hwnd,
                ptr::null_mut(),
                instance,
                ptr::null(),
            );
            if hwnd.is_null() {
                return Err(io::Error::last_os_error());
            }
            let slot = slot.cloned();
            if let Some(s) = &slot {
                s.0.store(hwnd as isize, Ordering::Release);
            }
            Ok(Self { hwnd, slot })
        }
    }
    pub fn show(&self) {
        bring_to_front(self.hwnd);
    }
    pub fn open(&self) -> bool {
        unsafe { IsWindow(self.hwnd) != 0 && GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) == 0 }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        if let Some(slot) = &self.slot {
            slot.0.store(0, Ordering::Release);
        }
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }
}

fn corrected_outer(outer: (i32, i32), client: (i32, i32), target: (i32, i32)) -> (i32, i32) {
    (
        outer.0 + (target.0 - client.0),
        outer.1 + (target.1 - client.1),
    )
}

pub fn resize(hwnd: HWND, width: i32, height: i32) -> bool {
    if !(1..=32767).contains(&width) || !(1..=32767).contains(&height) {
        return false;
    }
    let mut r = RECT {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    unsafe {
        let mut client = RECT::default();
        if GetClientRect(hwnd, &mut client) != 0 && (client.right, client.bottom) == (width, height)
        {
            return true;
        }
        let dpi = GetDpiForWindow(hwnd);
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if dpi == 0 || AdjustWindowRectExForDpi(&mut r, style, 0, ex_style, dpi) == 0 {
            return false;
        }
        let mut outer = (r.right - r.left, r.bottom - r.top);
        // A DPI transition can change non-client metrics during SetWindowPos.
        for _ in 0..3 {
            if SetWindowPos(
                hwnd,
                ptr::null_mut(),
                0,
                0,
                outer.0,
                outer.1,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            ) == 0
                || GetClientRect(hwnd, &mut r) == 0
            {
                return false;
            }
            if (r.right, r.bottom) == (width, height) {
                return true;
            }
            let actual = (r.right, r.bottom);
            if GetWindowRect(hwnd, &mut r) == 0 {
                return false;
            }
            outer = corrected_outer(
                (r.right - r.left, r.bottom - r.top),
                actual,
                (width, height),
            );
        }
        false
    }
}

pub fn pump(timeout_ms: u32) -> bool {
    unsafe {
        let mut msg = MSG::default();
        // Bound dispatch so busy windows cannot starve CLAP callbacks.
        for _ in 0..128 {
            if PeekMessageW(&mut msg, ptr::null_mut(), 0, 0, PM_REMOVE) == 0 {
                MsgWaitForMultipleObjects(0, ptr::null(), 0, timeout_ms, QS_ALLINPUT);
                break;
            }
            if msg.message == WM_QUIT {
                return false;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::{WS_EX_TOPMOST, WindowSlot, corrected_outer, owner_ex_style};
    #[test]
    fn client_correction_preserves_measured_chrome() {
        assert_eq!(
            corrected_outer((1012, 640), (996, 601), (1000, 600)),
            (1016, 639)
        );
        assert_eq!(
            corrected_outer((1016, 639), (1000, 600), (1000, 600)),
            (1016, 639)
        );
    }
    #[test]
    fn owner_style_only_matches_topmost_owner() {
        assert_eq!(owner_ex_style(false), 0);
        assert_eq!(owner_ex_style(true), WS_EX_TOPMOST);
    }
    #[test]
    fn empty_window_slot_is_safe_noop() {
        let slot = WindowSlot::default();
        assert!(!slot.focus());
        slot.set_owner(None);
        slot.set_owner(Some(0));
    }
}
