//! Windows COM DLL exports and `regsvr32` registration for `AstralAudio Virtual ASIO`.

use crate::{abi::*, driver::VirtualAsioDriver};
use std::{
    ffi::c_void,
    ptr,
    sync::atomic::{AtomicPtr, AtomicUsize, Ordering},
};
use windows_sys::Win32::{
    Foundation::{CLASS_E_CLASSNOTAVAILABLE, E_NOINTERFACE, E_POINTER, HMODULE, S_FALSE, S_OK},
    System::{
        LibraryLoader::GetModuleFileNameW,
        Registry::{
            HKEY, HKEY_CLASSES_ROOT, HKEY_LOCAL_MACHINE, KEY_WRITE, REG_SZ, RegCloseKey,
            RegCreateKeyExW, RegDeleteTreeW, RegSetValueExW,
        },
    },
};

pub static ACTIVE_OBJECTS: AtomicUsize = AtomicUsize::new(0);
static MODULE_HANDLE: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

#[repr(C)]
struct ClassFactoryVtbl {
    query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    create_instance:
        unsafe extern "system" fn(*mut c_void, *mut c_void, *const Guid, *mut *mut c_void) -> i32,
    lock_server: unsafe extern "system" fn(*mut c_void, i32) -> i32,
}

#[repr(C)]
struct ClassFactory {
    vtbl: *const ClassFactoryVtbl,
}

unsafe impl Sync for ClassFactory {}

static FACTORY_VTBL: ClassFactoryVtbl = ClassFactoryVtbl {
    query_interface: factory_qi,
    add_ref: factory_add_ref,
    release: factory_release,
    create_instance: factory_create_instance,
    lock_server: factory_lock_server,
};

static FACTORY: ClassFactory = ClassFactory {
    vtbl: &FACTORY_VTBL,
};

unsafe extern "system" fn factory_qi(
    this: *mut c_void,
    riid: *const Guid,
    out: *mut *mut c_void,
) -> i32 {
    if out.is_null() {
        return E_POINTER;
    }
    unsafe { *out = ptr::null_mut() };
    if riid.is_null() {
        return E_NOINTERFACE;
    }
    let iid = unsafe { *riid };
    if iid == IID_IUNKNOWN || iid == IID_ICLASS_FACTORY {
        unsafe { *out = this };
        return S_OK;
    }
    E_NOINTERFACE
}

unsafe extern "system" fn factory_add_ref(_this: *mut c_void) -> u32 {
    1
}

unsafe extern "system" fn factory_release(_this: *mut c_void) -> u32 {
    1
}

unsafe extern "system" fn factory_create_instance(
    _this: *mut c_void,
    outer: *mut c_void,
    riid: *const Guid,
    out: *mut *mut c_void,
) -> i32 {
    if out.is_null() {
        return E_POINTER;
    }
    unsafe { *out = ptr::null_mut() };
    if !outer.is_null() {
        return -2147221232; // CLASS_E_NOAGGREGATION
    }
    if riid.is_null() {
        return E_NOINTERFACE;
    }
    let iid = unsafe { *riid };
    if iid != IID_IUNKNOWN && iid != CLSID_ASTRAL_VIRTUAL_ASIO {
        return E_NOINTERFACE;
    }
    unsafe { *out = VirtualAsioDriver::new_raw().cast() };
    S_OK
}

unsafe extern "system" fn factory_lock_server(_this: *mut c_void, lock: i32) -> i32 {
    if lock != 0 {
        ACTIVE_OBJECTS.fetch_add(1, Ordering::Relaxed);
    } else {
        ACTIVE_OBJECTS.fetch_sub(1, Ordering::Relaxed);
    }
    S_OK
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn set_sz(root: HKEY, subkey: &str, name: Option<&str>, value: &str) -> Result<(), i32> {
    let w_sub = wide(subkey);
    let mut key: HKEY = ptr::null_mut();
    let rc = unsafe {
        RegCreateKeyExW(
            root,
            w_sub.as_ptr(),
            0,
            ptr::null_mut(),
            0,
            KEY_WRITE,
            ptr::null(),
            &mut key,
            ptr::null_mut(),
        )
    };
    if rc != 0 {
        return Err(-2147467259); // E_FAIL
    }
    let w_name = name.map(wide);
    let w_val = wide(value);
    let set_rc = unsafe {
        RegSetValueExW(
            key,
            w_name.as_ref().map_or(ptr::null(), |v| v.as_ptr()),
            0,
            REG_SZ,
            w_val.as_ptr().cast(),
            (w_val.len() * 2) as u32,
        )
    };
    unsafe { RegCloseKey(key) };
    if set_rc != 0 {
        return Err(-2147467259);
    }
    Ok(())
}

fn dll_path() -> Result<String, i32> {
    let hmod = MODULE_HANDLE.load(Ordering::Acquire) as HMODULE;
    let mut buf = [0u16; 1024];
    let len = unsafe { GetModuleFileNameW(hmod, buf.as_mut_ptr(), buf.len() as u32) };
    if len == 0 {
        return Err(-2147467259);
    }
    Ok(String::from_utf16_lossy(&buf[..len as usize]))
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(hinst: HMODULE, reason: u32, _reserved: *mut c_void) -> i32 {
    if reason == 1 {
        // DLL_PROCESS_ATTACH
        MODULE_HANDLE.store(hinst.cast(), Ordering::Release);
    }
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const Guid,
    riid: *const Guid,
    out: *mut *mut c_void,
) -> i32 {
    if out.is_null() {
        return E_POINTER;
    }
    unsafe { *out = ptr::null_mut() };
    if rclsid.is_null() || riid.is_null() {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    if unsafe { *rclsid } != CLSID_ASTRAL_VIRTUAL_ASIO {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    let iid = unsafe { *riid };
    if iid != IID_IUNKNOWN && iid != IID_ICLASS_FACTORY {
        return E_NOINTERFACE;
    }
    unsafe { *out = ptr::addr_of!(FACTORY).cast_mut().cast() };
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllCanUnloadNow() -> i32 {
    if ACTIVE_OBJECTS.load(Ordering::Acquire) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllRegisterServer() -> i32 {
    let path = match dll_path() {
        Ok(p) => p,
        Err(hr) => return hr,
    };
    let clsid_key = format!(r"CLSID\{CLSID_STR}");
    let inproc_key = format!(r"CLSID\{CLSID_STR}\InprocServer32");
    let asio_key = format!(r"SOFTWARE\ASIO\{DRIVER_NAME}");
    if let Err(hr) = set_sz(HKEY_CLASSES_ROOT, &clsid_key, None, DRIVER_NAME)
        .and_then(|()| set_sz(HKEY_CLASSES_ROOT, &inproc_key, None, &path))
        .and_then(|()| {
            set_sz(
                HKEY_CLASSES_ROOT,
                &inproc_key,
                Some("ThreadingModel"),
                "Apartment",
            )
        })
        .and_then(|()| set_sz(HKEY_LOCAL_MACHINE, &asio_key, Some("CLSID"), CLSID_STR))
        .and_then(|()| {
            set_sz(
                HKEY_LOCAL_MACHINE,
                &asio_key,
                Some("Description"),
                DRIVER_NAME,
            )
        })
    {
        return hr;
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllUnregisterServer() -> i32 {
    let clsid_key = wide(&format!(r"CLSID\{CLSID_STR}"));
    let asio_key = wide(&format!(r"SOFTWARE\ASIO\{DRIVER_NAME}"));
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CLASSES_ROOT, clsid_key.as_ptr());
        let _ = RegDeleteTreeW(HKEY_LOCAL_MACHINE, asio_key.as_ptr());
    }
    S_OK
}
