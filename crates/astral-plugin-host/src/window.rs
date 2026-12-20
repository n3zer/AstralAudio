use std::{io, ptr, sync::OnceLock};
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

pub struct Window(pub HWND);
impl Window {
    pub fn new() -> io::Result<Self> {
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
            let hwnd = CreateWindowExW(
                0,
                name,
                name,
                STYLE,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                640,
                480,
                ptr::null_mut(),
                ptr::null_mut(),
                instance,
                ptr::null(),
            );
            if hwnd.is_null() {
                return Err(io::Error::last_os_error());
            }
            Ok(Self(hwnd))
        }
    }
    pub fn show(&self) {
        unsafe {
            ShowWindow(self.0, SW_SHOW);
        }
    }
    pub fn open(&self) -> bool {
        unsafe { IsWindow(self.0) != 0 && GetWindowLongPtrW(self.0, GWLP_USERDATA) == 0 }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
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
    use super::corrected_outer;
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
}
