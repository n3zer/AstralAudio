#[cfg(windows)]
mod imp {
    use std::{env, io, ptr};
    use windows_sys::Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
        System::Registry::{
            HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_SZ, RegCloseKey, RegDeleteValueW,
            RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
        },
    };

    const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    const VALUE_NAME: &str = "AstralAudio";

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn startup_command() -> io::Result<String> {
        let exe = env::current_exe()?;
        Ok(format!("\"{}\" --minimized", exe.display()))
    }

    pub fn is_enabled() -> bool {
        let key_name = wide(RUN_KEY);
        let value_name = wide(VALUE_NAME);
        let mut key: HKEY = ptr::null_mut();
        // SAFETY: `key_name` is NUL-terminated UTF-16 and `key` is valid for write.
        let status =
            unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, key_name.as_ptr(), 0, KEY_READ, &mut key) };
        if status != ERROR_SUCCESS {
            return false;
        }
        let mut value_type = 0u32;
        let mut len = 0u32;
        // SAFETY: Querying size only with null data buffer; handle is valid and closed below.
        let query = unsafe {
            RegQueryValueExW(
                key,
                value_name.as_ptr(),
                ptr::null_mut(),
                &mut value_type,
                ptr::null_mut(),
                &mut len,
            )
        };
        // SAFETY: `key` was successfully opened above and is closed exactly once.
        unsafe { RegCloseKey(key) };
        query == ERROR_SUCCESS && value_type == REG_SZ && len > 2
    }

    pub fn set_enabled(enabled: bool) -> io::Result<()> {
        let key_name = wide(RUN_KEY);
        let value_name = wide(VALUE_NAME);
        let mut key: HKEY = ptr::null_mut();
        // SAFETY: `key_name` is NUL-terminated UTF-16 and `key` is valid for write.
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                key_name.as_ptr(),
                0,
                KEY_SET_VALUE,
                &mut key,
            )
        };
        if status != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
        let status = if enabled {
            let cmd = startup_command()?;
            let data = wide(&cmd);
            let bytes = (data.len() * std::mem::size_of::<u16>()) as u32;
            // SAFETY: `data` is NUL-terminated UTF-16 whose byte length is `bytes`.
            unsafe {
                RegSetValueExW(
                    key,
                    value_name.as_ptr(),
                    0,
                    REG_SZ,
                    data.as_ptr().cast(),
                    bytes,
                )
            }
        } else {
            // SAFETY: `value_name` is NUL-terminated UTF-16; handle is valid.
            let res = unsafe { RegDeleteValueW(key, value_name.as_ptr()) };
            if res == ERROR_FILE_NOT_FOUND {
                ERROR_SUCCESS
            } else {
                res
            }
        };
        // SAFETY: `key` was successfully opened above and is closed exactly once.
        unsafe { RegCloseKey(key) };
        if status != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod imp {
    use std::io;

    pub fn is_enabled() -> bool {
        false
    }

    pub fn set_enabled(_enabled: bool) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Launch on startup is only supported on Windows",
        ))
    }
}

pub use imp::{is_enabled, set_enabled};
