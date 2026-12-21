//! Windows per-app render session enumeration and persisted endpoint override.

use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppAudioSession {
    pub pid: u32,
    pub name: String,
    pub exe_path: Option<String>,
    pub persisted_endpoint_id: Option<String>,
}

#[derive(Debug, Error)]
pub enum AppAudioError {
    #[error("per-app audio routing requires Windows")]
    Unsupported,
    #[error("Windows audio policy interface unavailable (HRESULT 0x{0:08X})")]
    PolicyUnavailable(u32),
    #[error("COM call failed during {op} (HRESULT 0x{code:08X})")]
    Com { op: &'static str, code: u32 },
    #[error("invalid cable index {0}")]
    InvalidCable(u8),
    #[error("virtual cable {0} render endpoint not found")]
    CableEndpointNotFound(u8),
    #[error("endpoint ID contains unexpected NUL byte")]
    InvalidEndpoint,
}

#[cfg_attr(not(windows), allow(dead_code))]
fn matches_cable_number(friendly_name: &str, cable_number: u8) -> bool {
    let lower = friendly_name.to_ascii_lowercase();
    let suffix = cable_number.to_string();
    for prefix in [
        "astral virtual output ",
        "astralaudio virtual cable ",
        "astral virtual cable ",
    ] {
        let mut search = lower.as_str();
        while let Some(pos) = search.find(prefix) {
            let rest = &search[pos + prefix.len()..];
            if let Some(after) = rest.strip_prefix(suffix.as_str())
                && !after
                    .bytes()
                    .next()
                    .is_some_and(|b| b.is_ascii_alphanumeric())
            {
                return true;
            }
            search = rest;
        }
    }
    false
}

#[cfg_attr(not(windows), allow(dead_code))]
fn format_policy_endpoint_id(mmdev_id: &str) -> String {
    if mmdev_id
        .get(..16)
        .is_some_and(|p| p.eq_ignore_ascii_case(r"\\?\SWD#MMDEVAPI"))
    {
        return mmdev_id.to_owned();
    }
    format!(r"\\?\SWD#MMDEVAPI#{mmdev_id}#{{e6327cad-dcec-4949-ae8a-991e976a79d2}}")
}

#[cfg_attr(not(windows), allow(dead_code))]
fn session_display_name(display_name: &str, exe_path: Option<&str>, pid: u32) -> String {
    let trimmed = display_name.trim();
    if !trimmed.is_empty() && !trimmed.starts_with('@') {
        return trimmed.to_owned();
    }
    if let Some(path) = exe_path
        && let Some(stem) = std::path::Path::new(path)
            .file_stem()
            .and_then(|s| s.to_str())
        && !stem.is_empty()
    {
        return stem.to_owned();
    }
    format!("PID {pid}")
}

#[cfg(windows)]
mod win {
    use super::{
        AppAudioError, AppAudioSession, format_policy_endpoint_id, matches_cable_number,
        session_display_name,
    };
    use crate::shm::v2::CableId;
    use std::{collections::HashMap, ffi::c_void, ptr};
    use windows_sys::Win32::{
        Foundation::{CloseHandle, HANDLE, PROPERTYKEY, RPC_E_CHANGED_MODE, S_FALSE, S_OK},
        Media::Audio::{
            AudioSessionStateActive, AudioSessionStateExpired, DEVICE_STATE_ACTIVE,
            eCommunications, eConsole, eMultimedia, eRender,
        },
        System::{
            Com::{
                CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
                CoUninitialize, STGM_READ, StructuredStorage::PropVariantClear,
            },
            Threading::{
                OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
            },
            Variant::VT_LPWSTR,
        },
    };
    use windows_sys::core::GUID;

    type HString = *mut c_void;

    #[link(name = "combase", kind = "raw-dylib")]
    unsafe extern "system" {
        fn RoGetActivationFactory(
            activatable_class_id: HString,
            iid: *const GUID,
            factory: *mut *mut c_void,
        ) -> i32;
        fn WindowsCreateString(source_string: *const u16, length: u32, string: *mut HString)
        -> i32;
        fn WindowsDeleteString(string: HString) -> i32;
        fn WindowsGetStringRawBuffer(string: HString, length: *mut u32) -> *const u16;
    }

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
    const IID_IAUDIO_SESSION_MANAGER2: GUID = guid(
        0x77AA_99A0,
        0x1BD6,
        0x484F,
        [0x8B, 0xC7, 0x2C, 0x65, 0x4C, 0x9A, 0x9B, 0x6F],
    );
    const IID_IAUDIO_SESSION_CONTROL2: GUID = guid(
        0xBFB7_FF88,
        0x7239,
        0x4FC9,
        [0x8F, 0xA2, 0x07, 0xC9, 0x50, 0xBE, 0x9C, 0x6D],
    );
    // Undocumented WinRT activation factory IIDs for Windows.Media.Internal.AudioPolicyConfig.
    const POLICY_CONFIG_IIDS: [GUID; 3] = [
        // Windows 10 20H1+ and Windows 11 (21H2-24H2+).
        guid(
            0xAB3D_4648,
            0xE242,
            0x459F,
            [0xB0, 0x2F, 0x54, 0x1C, 0x70, 0x30, 0x63, 0x24],
        ),
        // Alternate Windows 11 Insider build IID.
        guid(
            0xA668_FB11,
            0x7E5A,
            0x40E2,
            [0x83, 0x0D, 0x68, 0x35, 0xB3, 0x9B, 0x87, 0x98],
        ),
        // Windows 10 1809-1909 downlevel IID.
        guid(
            0x2A59_116D,
            0x6C4F,
            0x45E0,
            [0xA7, 0x4F, 0x70, 0x7E, 0x3F, 0xEF, 0x92, 0x58],
        ),
    ];
    const PKEY_DEVICE_FRIENDLY_NAME: PROPERTYKEY = PROPERTYKEY {
        fmtid: guid(
            0xA45C_254E,
            0xDF1C,
            0x4EFD,
            [0x80, 0x20, 0x67, 0xD1, 0x46, 0xA8, 0x50, 0xE0],
        ),
        pid: 14,
    };

    const POLICY_SET_SLOT: usize = 25;
    const POLICY_GET_SLOT: usize = 26;

    fn check(op: &'static str, hr: i32) -> Result<(), AppAudioError> {
        if hr >= 0 {
            Ok(())
        } else {
            Err(AppAudioError::Com {
                op,
                code: hr as u32,
            })
        }
    }

    struct ComGuard(bool);
    impl ComGuard {
        fn init() -> Result<Self, AppAudioError> {
            let hr = unsafe { CoInitializeEx(ptr::null(), COINIT_MULTITHREADED as u32) };
            if hr == S_OK || hr == S_FALSE {
                Ok(Self(true))
            } else if hr == RPC_E_CHANGED_MODE {
                // Thread already initialized as STA; do not uninitialize it on drop.
                Ok(Self(false))
            } else {
                Err(AppAudioError::Com {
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

    struct ComPtr(*mut c_void);
    impl ComPtr {
        fn raw(&self) -> *mut c_void {
            self.0
        }
        unsafe fn vtable(&self) -> *const *const c_void {
            unsafe { *(self.0 as *const *const *const c_void) }
        }
        unsafe fn method(&self, index: usize) -> *const c_void {
            unsafe { *self.vtable().add(index) }
        }
        unsafe fn query(&self, iid: &GUID, op: &'static str) -> Result<Self, AppAudioError> {
            type QueryFn =
                unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32;
            let func: QueryFn = unsafe { std::mem::transmute(self.method(0)) };
            let mut out = ptr::null_mut();
            check(op, unsafe { func(self.0, iid, &mut out) })?;
            if out.is_null() {
                return Err(AppAudioError::Com { op, code: 0 });
            }
            Ok(Self(out))
        }
    }
    impl Drop for ComPtr {
        fn drop(&mut self) {
            type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
            unsafe {
                let func: ReleaseFn = std::mem::transmute(self.method(2));
                func(self.0);
            }
        }
    }

    struct OwnedHString(HString);
    impl OwnedHString {
        fn new(text: &str) -> Result<Self, AppAudioError> {
            if text.contains('\0') {
                return Err(AppAudioError::InvalidEndpoint);
            }
            let wide: Vec<u16> = text.encode_utf16().collect();
            let mut handle = ptr::null_mut();
            let hr = unsafe { WindowsCreateString(wide.as_ptr(), wide.len() as u32, &mut handle) };
            check("WindowsCreateString", hr)?;
            Ok(Self(handle))
        }
        fn raw(&self) -> HString {
            self.0
        }
        fn empty() -> Self {
            Self(ptr::null_mut())
        }
    }
    impl Drop for OwnedHString {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { WindowsDeleteString(self.0) };
            }
        }
    }

    struct ProcessHandle(HANDLE);
    impl Drop for ProcessHandle {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }

    unsafe fn utf16_ptr_to_string(ptr: *const u16) -> String {
        if ptr.is_null() {
            return String::new();
        }
        let mut len = 0usize;
        while unsafe { *ptr.add(len) } != 0 {
            len += 1;
        }
        let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
        String::from_utf16_lossy(slice)
    }

    unsafe fn take_cotask_string(ptr: *mut u16) -> String {
        if ptr.is_null() {
            return String::new();
        }
        let text = unsafe { utf16_ptr_to_string(ptr) };
        unsafe { CoTaskMemFree(ptr.cast()) };
        text
    }

    fn take_hstring(handle: HString) -> Option<String> {
        if handle.is_null() {
            return None;
        }
        let mut len = 0u32;
        let ptr = unsafe { WindowsGetStringRawBuffer(handle, &mut len) };
        let text = if ptr.is_null() || len == 0 {
            None
        } else {
            let slice = unsafe { std::slice::from_raw_parts(ptr, len as usize) };
            let s = String::from_utf16_lossy(slice);
            (!s.is_empty()).then_some(s)
        };
        unsafe { WindowsDeleteString(handle) };
        text
    }

    fn process_exe_path(pid: u32) -> Option<String> {
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if handle.is_null() {
            return None;
        }
        let _guard = ProcessHandle(handle);
        let mut buf = vec![0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = unsafe { QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len) };
        if ok == 0 || len == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }

    fn create_enumerator() -> Result<ComPtr, AppAudioError> {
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
            return Err(AppAudioError::Com {
                op: "MMDeviceEnumerator",
                code: 0,
            });
        }
        Ok(ComPtr(out))
    }

    fn active_render_devices(enumerator: &ComPtr) -> Result<Vec<ComPtr>, AppAudioError> {
        type EnumFn = unsafe extern "system" fn(*mut c_void, i32, u32, *mut *mut c_void) -> i32;
        type GetCountFn = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
        type ItemFn = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;

        let mut coll_raw = ptr::null_mut();
        let enum_fn: EnumFn = unsafe { std::mem::transmute(enumerator.method(3)) };
        check("EnumAudioEndpoints", unsafe {
            enum_fn(
                enumerator.raw(),
                eRender,
                DEVICE_STATE_ACTIVE,
                &mut coll_raw,
            )
        })?;
        if coll_raw.is_null() {
            return Ok(Vec::new());
        }
        let coll = ComPtr(coll_raw);
        let mut count = 0u32;
        let count_fn: GetCountFn = unsafe { std::mem::transmute(coll.method(3)) };
        check("IMMDeviceCollection::GetCount", unsafe {
            count_fn(coll.raw(), &mut count)
        })?;
        let item_fn: ItemFn = unsafe { std::mem::transmute(coll.method(4)) };
        let mut devices = Vec::with_capacity(count as usize);
        for i in 0..count {
            let mut dev = ptr::null_mut();
            if unsafe { item_fn(coll.raw(), i, &mut dev) } >= 0 && !dev.is_null() {
                devices.push(ComPtr(dev));
            }
        }
        Ok(devices)
    }

    fn device_id(device: &ComPtr) -> Result<String, AppAudioError> {
        type GetIdFn = unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> i32;
        let mut raw = ptr::null_mut();
        let func: GetIdFn = unsafe { std::mem::transmute(device.method(5)) };
        check("IMMDevice::GetId", unsafe { func(device.raw(), &mut raw) })?;
        Ok(unsafe { take_cotask_string(raw) })
    }

    fn device_friendly_name(device: &ComPtr) -> Result<String, AppAudioError> {
        use windows_sys::Win32::System::Com::StructuredStorage::PROPVARIANT;
        type OpenStoreFn = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
        type GetValueFn =
            unsafe extern "system" fn(*mut c_void, *const PROPERTYKEY, *mut PROPVARIANT) -> i32;

        let mut store_raw = ptr::null_mut();
        let open_fn: OpenStoreFn = unsafe { std::mem::transmute(device.method(4)) };
        check("IMMDevice::OpenPropertyStore", unsafe {
            open_fn(device.raw(), STGM_READ, &mut store_raw)
        })?;
        if store_raw.is_null() {
            return Ok(String::new());
        }
        let store = ComPtr(store_raw);
        let mut value: PROPVARIANT = unsafe { std::mem::zeroed() };
        let get_fn: GetValueFn = unsafe { std::mem::transmute(store.method(5)) };
        let hr = unsafe { get_fn(store.raw(), &PKEY_DEVICE_FRIENDLY_NAME, &mut value) };
        if hr < 0 {
            return Ok(String::new());
        }
        let text = unsafe {
            if value.Anonymous.Anonymous.vt == VT_LPWSTR {
                utf16_ptr_to_string(value.Anonymous.Anonymous.Anonymous.pwszVal)
            } else {
                String::new()
            }
        };
        unsafe { PropVariantClear(&mut value) };
        Ok(text)
    }

    pub(super) struct PolicyConfig {
        com: ComPtr,
        // Keep an enumerator warmed with GetDefaultAudioEndpoint; Windows 11
        // returns E_INVALIDARG (0x80070057) on first PolicyConfig calls without it.
        _enumerator: ComPtr,
    }

    impl PolicyConfig {
        pub(super) fn open() -> Result<Self, AppAudioError> {
            type GetDefaultFn =
                unsafe extern "system" fn(*mut c_void, i32, i32, *mut *mut c_void) -> i32;
            let enumerator = create_enumerator()?;
            let mut default_dev = ptr::null_mut();
            let get_default: GetDefaultFn = unsafe { std::mem::transmute(enumerator.method(4)) };
            if unsafe { get_default(enumerator.raw(), eRender, eConsole, &mut default_dev) } >= 0
                && !default_dev.is_null()
            {
                let _ = ComPtr(default_dev);
            }
            let class_id = OwnedHString::new("Windows.Media.Internal.AudioPolicyConfig")?;
            let mut last_hr = 0u32;
            for iid in &POLICY_CONFIG_IIDS {
                let mut raw = ptr::null_mut();
                let hr = unsafe { RoGetActivationFactory(class_id.raw(), iid, &mut raw) };
                if hr >= 0 && !raw.is_null() {
                    return Ok(Self {
                        com: ComPtr(raw),
                        _enumerator: enumerator,
                    });
                }
                last_hr = hr as u32;
            }
            Err(AppAudioError::PolicyUnavailable(last_hr))
        }

        pub(super) fn set_endpoint(
            &self,
            pid: u32,
            role: i32,
            endpoint_id: Option<&str>,
        ) -> Result<(), AppAudioError> {
            type SetFn = unsafe extern "system" fn(*mut c_void, u32, i32, i32, HString) -> i32;
            let hstr = match endpoint_id {
                Some(id) => OwnedHString::new(id)?,
                None => OwnedHString::empty(),
            };
            let func: SetFn = unsafe { std::mem::transmute(self.com.method(POLICY_SET_SLOT)) };
            let hr = unsafe { func(self.com.raw(), pid, eRender, role, hstr.raw()) };
            eprintln!(
                "[app-audio] {} pid={pid} role={role} endpoint={} hr=0x{:08X}",
                if endpoint_id.is_some() {
                    "set"
                } else {
                    "clear"
                },
                endpoint_id.unwrap_or("<default>"),
                hr as u32
            );
            check("SetPersistedDefaultAudioEndpoint", hr)
        }

        pub(super) fn get_endpoint(
            &self,
            pid: u32,
            role: i32,
        ) -> Result<Option<String>, AppAudioError> {
            type GetFn = unsafe extern "system" fn(*mut c_void, u32, i32, i32, *mut HString) -> i32;
            let mut out: HString = ptr::null_mut();
            let func: GetFn = unsafe { std::mem::transmute(self.com.method(POLICY_GET_SLOT)) };
            let hr = unsafe { func(self.com.raw(), pid, eRender, role, &mut out) };
            // 0x80070490 (ERROR_NOT_FOUND) means no override is stored for this PID.
            if hr == 0x8007_0490u32 as i32 {
                return Ok(None);
            }
            check("GetPersistedDefaultAudioEndpoint", hr)?;
            Ok(take_hstring(out))
        }
    }

    fn for_each_app_session(
        mut visit: impl FnMut(u32, i32, String, Option<String>),
    ) -> Result<(), AppAudioError> {
        type ActivateFn = unsafe extern "system" fn(
            *mut c_void,
            *const GUID,
            u32,
            *mut c_void,
            *mut *mut c_void,
        ) -> i32;
        type GetEnumFn = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
        type GetCountFn = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
        type GetSessionFn = unsafe extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> i32;
        type GetStateFn = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
        type GetDisplayNameFn = unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> i32;
        type GetPidFn = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
        type IsSystemFn = unsafe extern "system" fn(*mut c_void) -> i32;

        let self_pid = std::process::id();
        let enumerator = create_enumerator()?;
        let devices = active_render_devices(&enumerator)?;

        for device in devices {
            let mut mgr_raw = ptr::null_mut();
            let activate: ActivateFn = unsafe { std::mem::transmute(device.method(3)) };
            if unsafe {
                activate(
                    device.raw(),
                    &IID_IAUDIO_SESSION_MANAGER2,
                    CLSCTX_ALL,
                    ptr::null_mut(),
                    &mut mgr_raw,
                )
            } < 0
                || mgr_raw.is_null()
            {
                continue;
            }
            let mgr = ComPtr(mgr_raw);
            let mut enum_raw = ptr::null_mut();
            let get_enum: GetEnumFn = unsafe { std::mem::transmute(mgr.method(5)) };
            if unsafe { get_enum(mgr.raw(), &mut enum_raw) } < 0 || enum_raw.is_null() {
                continue;
            }
            let sessions = ComPtr(enum_raw);
            let mut count = 0i32;
            let get_count: GetCountFn = unsafe { std::mem::transmute(sessions.method(3)) };
            if unsafe { get_count(sessions.raw(), &mut count) } < 0 || count <= 0 {
                continue;
            }
            let get_session: GetSessionFn = unsafe { std::mem::transmute(sessions.method(4)) };
            for i in 0..count {
                let mut ctrl_raw = ptr::null_mut();
                if unsafe { get_session(sessions.raw(), i, &mut ctrl_raw) } < 0
                    || ctrl_raw.is_null()
                {
                    continue;
                }
                let ctrl = ComPtr(ctrl_raw);
                let Ok(ctrl2) =
                    (unsafe { ctrl.query(&IID_IAUDIO_SESSION_CONTROL2, "QI Control2") })
                else {
                    continue;
                };
                let is_system: IsSystemFn = unsafe { std::mem::transmute(ctrl2.method(15)) };
                if unsafe { is_system(ctrl2.raw()) } == S_OK {
                    continue;
                }
                let mut state = 0i32;
                let get_state: GetStateFn = unsafe { std::mem::transmute(ctrl2.method(3)) };
                if unsafe { get_state(ctrl2.raw(), &mut state) } < 0
                    || state == AudioSessionStateExpired
                {
                    continue;
                }
                let mut pid = 0u32;
                let get_pid: GetPidFn = unsafe { std::mem::transmute(ctrl2.method(14)) };
                if unsafe { get_pid(ctrl2.raw(), &mut pid) } < 0 || pid == 0 || pid == self_pid {
                    continue;
                }
                let mut disp_raw = ptr::null_mut();
                let get_disp: GetDisplayNameFn = unsafe { std::mem::transmute(ctrl2.method(4)) };
                let display_name = if unsafe { get_disp(ctrl2.raw(), &mut disp_raw) } >= 0 {
                    unsafe { take_cotask_string(disp_raw) }
                } else {
                    String::new()
                };
                let exe_path = process_exe_path(pid);
                visit(pid, state, display_name, exe_path);
            }
        }
        Ok(())
    }

    pub(super) fn list_app_audio_sessions() -> Result<Vec<AppAudioSession>, AppAudioError> {
        let _com = ComGuard::init()?;
        let policy = PolicyConfig::open().ok();
        let mut by_key: HashMap<String, (bool, AppAudioSession)> = HashMap::new();

        for_each_app_session(|pid, state, display_name, exe_path| {
            let name = session_display_name(&display_name, exe_path.as_deref(), pid);
            let key = exe_path
                .as_deref()
                .map_or_else(|| format!("pid:{pid}"), str::to_ascii_lowercase);
            let active = state == AudioSessionStateActive;
            // Keep the active session PID when a multi-process app exposes several entries.
            if let Some((existing_active, _)) = by_key.get(&key)
                && (*existing_active || !active)
            {
                return;
            }
            let persisted_endpoint_id = policy
                .as_ref()
                .and_then(|p| p.get_endpoint(pid, eConsole).ok().flatten());
            by_key.insert(
                key,
                (
                    active,
                    AppAudioSession {
                        pid,
                        name,
                        exe_path,
                        persisted_endpoint_id,
                    },
                ),
            );
        })?;

        let mut list: Vec<AppAudioSession> = by_key.into_values().map(|(_, s)| s).collect();
        list.sort_by(|a, b| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
                .then_with(|| a.pid.cmp(&b.pid))
        });
        Ok(list)
    }

    pub(super) fn find_app_session_pids_by_exe(exe_path: &str) -> Result<Vec<u32>, AppAudioError> {
        let _com = ComGuard::init()?;
        let target = exe_path.to_ascii_lowercase();
        let mut pids = Vec::new();
        for_each_app_session(|pid, _, _, exe| {
            if exe.is_some_and(|p| p.eq_ignore_ascii_case(&target)) && !pids.contains(&pid) {
                pids.push(pid);
            }
        })?;
        Ok(pids)
    }

    pub(super) fn cable_render_endpoint_id(cable_index: u8) -> Result<String, AppAudioError> {
        let id = CableId::new(cable_index).ok_or(AppAudioError::InvalidCable(cable_index))?;
        let cable_number = id.index() as u8 + 1;
        let _com = ComGuard::init()?;
        let enumerator = create_enumerator()?;
        for device in active_render_devices(&enumerator)? {
            let Ok(name) = device_friendly_name(&device) else {
                continue;
            };
            if matches_cable_number(&name, cable_number) {
                return Ok(format_policy_endpoint_id(&device_id(&device)?));
            }
        }
        Err(AppAudioError::CableEndpointNotFound(cable_number))
    }

    pub(super) fn set_app_render_endpoint(
        pid: u32,
        endpoint_id: Option<&str>,
    ) -> Result<(), AppAudioError> {
        let _com = ComGuard::init()?;
        let policy = PolicyConfig::open()?;
        policy.set_endpoint(pid, eConsole, endpoint_id)?;
        policy.set_endpoint(pid, eMultimedia, endpoint_id)?;
        // Clear eCommunications as well so no leftover override traps call/WebRTC apps.
        if endpoint_id.is_none() {
            policy.set_endpoint(pid, eCommunications, None)?;
            if let Ok(Some(remaining)) = policy.get_endpoint(pid, eConsole) {
                eprintln!(
                    "[app-audio] warning: pid={pid} still reports persisted endpoint={remaining} after clear"
                );
            }
        }
        Ok(())
    }

    pub(super) fn get_app_render_endpoint(pid: u32) -> Result<Option<String>, AppAudioError> {
        let _com = ComGuard::init()?;
        let policy = PolicyConfig::open()?;
        policy.get_endpoint(pid, eConsole)
    }
}

pub fn list_app_audio_sessions() -> Result<Vec<AppAudioSession>, AppAudioError> {
    #[cfg(windows)]
    {
        win::list_app_audio_sessions()
    }
    #[cfg(not(windows))]
    {
        Err(AppAudioError::Unsupported)
    }
}

pub fn find_app_session_pids_by_exe(exe_path: &str) -> Result<Vec<u32>, AppAudioError> {
    #[cfg(windows)]
    {
        win::find_app_session_pids_by_exe(exe_path)
    }
    #[cfg(not(windows))]
    {
        let _ = exe_path;
        Err(AppAudioError::Unsupported)
    }
}

pub fn cable_render_endpoint_id(cable_index: u8) -> Result<String, AppAudioError> {
    #[cfg(windows)]
    {
        win::cable_render_endpoint_id(cable_index)
    }
    #[cfg(not(windows))]
    {
        let _ = cable_index;
        Err(AppAudioError::Unsupported)
    }
}

pub fn set_app_render_endpoint(pid: u32, endpoint_id: Option<&str>) -> Result<(), AppAudioError> {
    #[cfg(windows)]
    {
        win::set_app_render_endpoint(pid, endpoint_id)
    }
    #[cfg(not(windows))]
    {
        let _ = (pid, endpoint_id);
        Err(AppAudioError::Unsupported)
    }
}

pub fn get_app_render_endpoint(pid: u32) -> Result<Option<String>, AppAudioError> {
    #[cfg(windows)]
    {
        win::get_app_render_endpoint(pid)
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
        Err(AppAudioError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_cable_names_with_word_boundaries() {
        assert!(matches_cable_number(
            "Speakers (Astral Virtual Output 1)",
            1
        ));
        assert!(matches_cable_number("AstralAudio Virtual Cable 8", 8));
        assert!(matches_cable_number(
            "Speakers (AstralAudio Virtual Cable 3)",
            3
        ));
        assert!(!matches_cable_number("Astral Virtual Output 10", 1));
        assert!(!matches_cable_number("Astral Virtual Output 12", 1));
        assert!(!matches_cable_number("Headphones (USB Audio)", 1));
    }

    #[test]
    fn formats_policy_endpoint_id_idempotently() {
        let raw = "{0.0.0.00000000}.{11111111-2222-3333-4444-555555555555}";
        let expected = r"\\?\SWD#MMDEVAPI#{0.0.0.00000000}.{11111111-2222-3333-4444-555555555555}#{e6327cad-dcec-4949-ae8a-991e976a79d2}";
        assert_eq!(format_policy_endpoint_id(raw), expected);
        assert_eq!(format_policy_endpoint_id(expected), expected);
    }

    #[test]
    fn display_name_prefers_literal_then_exe_stem_then_pid() {
        assert_eq!(
            session_display_name("Spotify", Some(r"C:\Apps\Spotify.exe"), 42),
            "Spotify"
        );
        assert_eq!(
            session_display_name(
                "@%SystemRoot%\\System32\\AudioSrv.Dll,-202",
                Some(r"C:\Apps\chrome.exe"),
                42
            ),
            "chrome"
        );
        assert_eq!(session_display_name("", None, 99), "PID 99");
    }

    #[cfg(windows)]
    #[test]
    fn policy_config_read_only_probe() -> Result<(), AppAudioError> {
        let sessions = list_app_audio_sessions()?;
        assert!(sessions.iter().all(|s| s.pid != std::process::id()));
        let self_get = get_app_render_endpoint(std::process::id())?;
        assert!(self_get.is_none() || self_get.as_deref().is_some_and(|s| !s.is_empty()));
        set_app_render_endpoint(std::process::id(), None)?;
        assert!(matches!(
            cable_render_endpoint_id(99),
            Err(AppAudioError::InvalidCable(99))
        ));
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "writes own-PID override in HKCU Audio DefaultEndpoint"]
    fn diag_probe() -> Result<(), AppAudioError> {
        let pid = std::process::id();
        let cable = cable_render_endpoint_id(2)?;
        // Must succeed on the very first call without calling list_app_audio_sessions first.
        set_app_render_endpoint(pid, Some(&cable))?;
        assert_eq!(
            get_app_render_endpoint(pid)?.as_deref(),
            Some(cable.as_str())
        );
        set_app_render_endpoint(pid, None)?;
        assert_eq!(get_app_render_endpoint(pid)?, None);
        Ok(())
    }
}
