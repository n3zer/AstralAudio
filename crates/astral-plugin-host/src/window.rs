use std::{io, ptr, sync::OnceLock};
use windows_sys::Win32::{
    Foundation::*, System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::*,
};

const STYLE: u32 = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;

// Defer destruction until the plugin has released its child windows.
unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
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
        AdjustWindowRect(&mut r, STYLE, 0) != 0
            && SetWindowPos(
                hwnd,
                ptr::null_mut(),
                0,
                0,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            ) != 0
    }
}

pub fn pump() -> bool {
    unsafe {
        let mut msg = MSG::default();
        // Bound dispatch so busy windows cannot starve CLAP callbacks.
        for _ in 0..128 {
            if PeekMessageW(&mut msg, ptr::null_mut(), 0, 0, PM_REMOVE) == 0 {
                MsgWaitForMultipleObjects(0, ptr::null(), 0, 10, QS_ALLINPUT);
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
