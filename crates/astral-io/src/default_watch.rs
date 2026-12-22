//! Windows default audio endpoint change watcher via `IMMNotificationClient`.

use std::{
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    thread::Thread,
    time::{Duration, Instant},
};
use thiserror::Error;

const INPUT_BIT: u8 = 1;
const OUTPUT_BIT: u8 = 2;

#[derive(Debug, Error)]
pub enum WatchError {
    #[error("default audio device watching requires Windows")]
    Unsupported,
    #[error("COM call failed during {op} (HRESULT 0x{code:08X})")]
    Com { op: &'static str, code: u32 },
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("watcher thread disconnected")]
    Disconnected,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DefaultChange {
    pub input: bool,
    pub output: bool,
}

impl DefaultChange {
    pub const NONE: Self = Self {
        input: false,
        output: false,
    };

    pub fn is_empty(self) -> bool {
        !self.input && !self.output
    }

    pub fn merge(&mut self, other: Self) {
        self.input |= other.input;
        self.output |= other.output;
    }

    fn bits(self) -> u8 {
        (u8::from(self.input) * INPUT_BIT) | (u8::from(self.output) * OUTPUT_BIT)
    }

    fn from_bits(bits: u8) -> Self {
        Self {
            input: bits & INPUT_BIT != 0,
            output: bits & OUTPUT_BIT != 0,
        }
    }
}

/// Filter `OnDefaultDeviceChanged(flow, role)` to `eConsole` render/capture only.
/// Windows ABI constants: `eRender = 0`, `eCapture = 1`, `eConsole = 0`.
pub fn classify_default_change(flow: i32, role: i32) -> Option<DefaultChange> {
    if role != 0 {
        return None;
    }
    match flow {
        0 => Some(DefaultChange {
            input: false,
            output: true,
        }),
        1 => Some(DefaultChange {
            input: true,
            output: false,
        }),
        _ => None,
    }
}

/// Collapses rapid bursts of default-device notifications into one rebind signal.
pub struct DefaultChangeDebouncer {
    window: Duration,
    pending: DefaultChange,
    deadline: Option<Instant>,
}

impl DefaultChangeDebouncer {
    pub fn new(window: Duration) -> Self {
        Self {
            window,
            pending: DefaultChange::NONE,
            deadline: None,
        }
    }

    pub fn record(&mut self, change: DefaultChange, now: Instant) {
        if change.is_empty() {
            return;
        }
        self.pending.merge(change);
        self.deadline = Some(now + self.window);
    }

    pub fn remaining(&self, now: Instant) -> Option<Duration> {
        self.deadline.map(|d| d.saturating_duration_since(now))
    }

    pub fn clear(&mut self) {
        self.pending = DefaultChange::NONE;
        self.deadline = None;
    }

    pub fn take_ready(&mut self, now: Instant) -> Option<DefaultChange> {
        let deadline = self.deadline?;
        if now < deadline {
            return None;
        }
        self.deadline = None;
        let ready = std::mem::replace(&mut self.pending, DefaultChange::NONE);
        (!ready.is_empty()).then_some(ready)
    }
}

pub struct DefaultDeviceWatcher {
    pending: Arc<AtomicU8>,
    #[cfg(windows)]
    stop: Option<std::sync::mpsc::SyncSender<()>>,
    #[cfg(windows)]
    thread: Option<std::thread::JoinHandle<()>>,
}

impl DefaultDeviceWatcher {
    pub fn start(wake: Option<Thread>) -> Result<Self, WatchError> {
        #[cfg(windows)]
        {
            win::start(wake)
        }
        #[cfg(not(windows))]
        {
            let _ = wake;
            Err(WatchError::Unsupported)
        }
    }

    /// Consume any `eConsole` render/capture default-device changes observed since last poll.
    pub fn take_changes(&self) -> DefaultChange {
        DefaultChange::from_bits(self.pending.swap(0, Ordering::AcqRel))
    }
}

#[cfg(windows)]
impl Drop for DefaultDeviceWatcher {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(windows)]
mod win {
    use super::{DefaultDeviceWatcher, WatchError, classify_default_change};
    use std::{
        ffi::c_void,
        ptr,
        sync::{
            Arc,
            atomic::{AtomicU8, AtomicU32, Ordering, fence},
            mpsc,
        },
        thread::{self, Thread},
    };
    use windows_sys::{
        Win32::{
            Foundation::{E_NOINTERFACE, PROPERTYKEY, RPC_E_CHANGED_MODE, S_FALSE, S_OK},
            Media::Audio::{EDataFlow, ERole},
            System::Com::{
                CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
            },
        },
        core::GUID,
    };

    const fn guid(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> GUID {
        GUID {
            data1,
            data2,
            data3,
            data4,
        }
    }

    const CLSID_MMDEVICE_ENUMERATOR: GUID = guid(
        0xBCDE_0395,
        0xE52F,
        0x467C,
        [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E],
    );
    const IID_IMMDEVICE_ENUMERATOR: GUID = guid(
        0xA956_64D2,
        0x9614,
        0x4F35,
        [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6],
    );
    const IID_IUNKNOWN: GUID = guid(
        0x0000_0000,
        0x0000,
        0x0000,
        [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    );
    const IID_IMMNOTIFICATION_CLIENT: GUID = guid(
        0x7991_EEC9,
        0x7E89,
        0x4D85,
        [0x83, 0x90, 0x6C, 0x70, 0x3C, 0xEC, 0x60, 0xC0],
    );

    const REGISTER_CALLBACK_SLOT: usize = 6;
    const UNREGISTER_CALLBACK_SLOT: usize = 7;

    fn check(op: &'static str, hr: i32) -> Result<(), WatchError> {
        if hr >= 0 {
            Ok(())
        } else {
            Err(WatchError::Com {
                op,
                code: hr as u32,
            })
        }
    }

    struct ComGuard(bool);
    impl ComGuard {
        fn init() -> Result<Self, WatchError> {
            let hr = unsafe { CoInitializeEx(ptr::null(), COINIT_MULTITHREADED as u32) };
            if hr == S_OK || hr == S_FALSE {
                Ok(Self(true))
            } else if hr == RPC_E_CHANGED_MODE {
                Ok(Self(false))
            } else {
                Err(WatchError::Com {
                    op: "CoInitializeEx",
                    code: hr as u32,
                })
            }
        }
    }
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    struct Enumerator(*mut c_void);
    impl Enumerator {
        fn create() -> Result<Self, WatchError> {
            let mut out = ptr::null_mut();
            let hr = unsafe {
                CoCreateInstance(
                    &CLSID_MMDEVICE_ENUMERATOR,
                    ptr::null_mut(),
                    CLSCTX_ALL,
                    &IID_IMMDEVICE_ENUMERATOR,
                    &mut out,
                )
            };
            check("CoCreateInstance(MMDeviceEnumerator)", hr)?;
            if out.is_null() {
                return Err(WatchError::Com {
                    op: "MMDeviceEnumerator",
                    code: 0,
                });
            }
            Ok(Self(out))
        }

        unsafe fn method(&self, index: usize) -> *const c_void {
            unsafe { *(*(self.0 as *const *const *const c_void)).add(index) }
        }

        fn register(&self, client: *mut NotificationClient) -> Result<(), WatchError> {
            type RegisterFn = unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32;
            let func: RegisterFn =
                unsafe { std::mem::transmute(self.method(REGISTER_CALLBACK_SLOT)) };
            check("RegisterEndpointNotificationCallback", unsafe {
                func(self.0, client.cast())
            })
        }

        fn unregister(&self, client: *mut NotificationClient) {
            type UnregisterFn = unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32;
            unsafe {
                let func: UnregisterFn = std::mem::transmute(self.method(UNREGISTER_CALLBACK_SLOT));
                let _ = func(self.0, client.cast());
            }
        }
    }
    impl Drop for Enumerator {
        fn drop(&mut self) {
            type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
            unsafe {
                let func: ReleaseFn = std::mem::transmute(self.method(2));
                func(self.0);
            }
        }
    }

    #[repr(C)]
    struct NotificationClientVtbl {
        query_interface:
            unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32,
        add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
        release: unsafe extern "system" fn(*mut c_void) -> u32,
        on_device_state_changed: unsafe extern "system" fn(*mut c_void, *const u16, u32) -> i32,
        on_device_added: unsafe extern "system" fn(*mut c_void, *const u16) -> i32,
        on_device_removed: unsafe extern "system" fn(*mut c_void, *const u16) -> i32,
        on_default_device_changed:
            unsafe extern "system" fn(*mut c_void, EDataFlow, ERole, *const u16) -> i32,
        on_property_value_changed:
            unsafe extern "system" fn(*mut c_void, *const u16, PROPERTYKEY) -> i32,
    }

    #[repr(C)]
    struct NotificationClient {
        vtbl: *const NotificationClientVtbl,
        refs: AtomicU32,
        pending: Arc<AtomicU8>,
        wake: Option<Thread>,
    }

    static VTBL: NotificationClientVtbl = NotificationClientVtbl {
        query_interface,
        add_ref,
        release,
        on_device_state_changed,
        on_device_added,
        on_device_removed,
        on_default_device_changed,
        on_property_value_changed,
    };

    fn guid_eq(a: &GUID, b: &GUID) -> bool {
        a.data1 == b.data1 && a.data2 == b.data2 && a.data3 == b.data3 && a.data4 == b.data4
    }

    unsafe extern "system" fn query_interface(
        this: *mut c_void,
        riid: *const GUID,
        out: *mut *mut c_void,
    ) -> i32 {
        if out.is_null() {
            return -2147467261; // E_POINTER
        }
        unsafe { *out = ptr::null_mut() };
        if riid.is_null() {
            return E_NOINTERFACE;
        }
        let iid = unsafe { &*riid };
        if guid_eq(iid, &IID_IUNKNOWN) || guid_eq(iid, &IID_IMMNOTIFICATION_CLIENT) {
            unsafe {
                add_ref(this);
                *out = this;
            }
            return S_OK;
        }
        E_NOINTERFACE
    }

    unsafe extern "system" fn add_ref(this: *mut c_void) -> u32 {
        let client = unsafe { &*this.cast::<NotificationClient>() };
        client.refs.fetch_add(1, Ordering::Relaxed) + 1
    }

    unsafe extern "system" fn release(this: *mut c_void) -> u32 {
        let client = unsafe { &*this.cast::<NotificationClient>() };
        // Release matches the Acquire fence before freeing so prior decrements are visible.
        let prev = client.refs.fetch_sub(1, Ordering::Release);
        if prev == 1 {
            fence(Ordering::Acquire);
            unsafe { drop(Box::from_raw(this.cast::<NotificationClient>())) };
        }
        prev - 1
    }

    unsafe extern "system" fn on_device_state_changed(
        _: *mut c_void,
        _: *const u16,
        _: u32,
    ) -> i32 {
        S_OK
    }

    unsafe extern "system" fn on_device_added(_: *mut c_void, _: *const u16) -> i32 {
        S_OK
    }

    unsafe extern "system" fn on_device_removed(_: *mut c_void, _: *const u16) -> i32 {
        S_OK
    }

    unsafe extern "system" fn on_default_device_changed(
        this: *mut c_void,
        flow: EDataFlow,
        role: ERole,
        _: *const u16,
    ) -> i32 {
        if let Some(change) = classify_default_change(flow, role) {
            let client = unsafe { &*this.cast::<NotificationClient>() };
            client.pending.fetch_or(change.bits(), Ordering::Release);
            if let Some(wake) = &client.wake {
                wake.unpark();
            }
        }
        S_OK
    }

    unsafe extern "system" fn on_property_value_changed(
        _: *mut c_void,
        _: *const u16,
        _: PROPERTYKEY,
    ) -> i32 {
        S_OK
    }

    pub(super) fn start(wake: Option<Thread>) -> Result<DefaultDeviceWatcher, WatchError> {
        let pending = Arc::new(AtomicU8::new(0));
        let shared = Arc::clone(&pending);
        let (stop_tx, stop_rx) = mpsc::sync_channel::<()>(1);
        let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<(), WatchError>>(1);
        let thread = thread::Builder::new()
            .name("default-device-watch".into())
            .spawn(move || {
                let _com = match ComGuard::init() {
                    Ok(guard) => guard,
                    Err(err) => {
                        let _ = ready_tx.send(Err(err));
                        return;
                    }
                };
                let enumerator = match Enumerator::create() {
                    Ok(e) => e,
                    Err(err) => {
                        let _ = ready_tx.send(Err(err));
                        return;
                    }
                };
                let client = Box::into_raw(Box::new(NotificationClient {
                    vtbl: &VTBL,
                    refs: AtomicU32::new(1),
                    pending: shared,
                    wake,
                }));
                if let Err(err) = enumerator.register(client) {
                    unsafe { release(client.cast()) };
                    let _ = ready_tx.send(Err(err));
                    return;
                }
                let _ = ready_tx.send(Ok(()));
                let _ = stop_rx.recv();
                enumerator.unregister(client);
                drop(enumerator);
                unsafe { release(client.cast()) };
            })?;
        match ready_rx.recv() {
            Ok(Ok(())) => Ok(DefaultDeviceWatcher {
                pending,
                stop: Some(stop_tx),
                thread: Some(thread),
            }),
            Ok(Err(err)) => {
                let _ = thread.join();
                Err(err)
            }
            Err(_) => {
                let _ = thread.join();
                Err(WatchError::Disconnected)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_flow_and_role_to_console_render_and_capture() {
        assert_eq!(
            classify_default_change(0, 0),
            Some(DefaultChange {
                input: false,
                output: true,
            })
        );
        assert_eq!(
            classify_default_change(1, 0),
            Some(DefaultChange {
                input: true,
                output: false,
            })
        );
        // Ignore eMultimedia (1), eCommunications (2), eAll (2), and invalid values.
        assert_eq!(classify_default_change(0, 1), None);
        assert_eq!(classify_default_change(0, 2), None);
        assert_eq!(classify_default_change(1, 1), None);
        assert_eq!(classify_default_change(1, 2), None);
        assert_eq!(classify_default_change(2, 0), None);
        assert_eq!(classify_default_change(-1, 0), None);
    }

    #[test]
    fn debouncer_merges_bursts_and_fires_once_after_window() {
        let start = Instant::now();
        let mut debouncer = DefaultChangeDebouncer::new(Duration::from_millis(350));
        assert_eq!(debouncer.take_ready(start), None);

        debouncer.record(
            DefaultChange {
                input: false,
                output: true,
            },
            start,
        );
        assert_eq!(debouncer.remaining(start), Some(Duration::from_millis(350)));
        assert_eq!(
            debouncer.take_ready(start + Duration::from_millis(200)),
            None
        );

        // Second event extends the deadline and merges input + output flags.
        debouncer.record(
            DefaultChange {
                input: true,
                output: false,
            },
            start + Duration::from_millis(200),
        );
        assert_eq!(
            debouncer.take_ready(start + Duration::from_millis(400)),
            None
        );
        assert_eq!(
            debouncer.take_ready(start + Duration::from_millis(550)),
            Some(DefaultChange {
                input: true,
                output: true,
            })
        );
        assert_eq!(
            debouncer.take_ready(start + Duration::from_millis(900)),
            None
        );
    }

    #[cfg(windows)]
    #[test]
    fn watcher_registers_and_unregisters_cleanly() -> Result<(), WatchError> {
        let watcher = DefaultDeviceWatcher::start(None)?;
        assert_eq!(watcher.take_changes(), DefaultChange::NONE);
        drop(watcher);
        Ok(())
    }
}
