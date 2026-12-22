//! Audio backend selection and optional ASIO driver enumeration.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioBackend {
    #[default]
    Wasapi,
    Asio,
}

impl AudioBackend {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Wasapi => "wasapi",
            Self::Asio => "asio",
        }
    }
}

/// True only when `astral-io` was built with `--features asio`.
pub const fn asio_supported() -> bool {
    cfg!(feature = "asio")
}

/// OS default-device notifications only apply to WASAPI streams.
pub const fn should_rebind_on_default_change(backend: AudioBackend) -> bool {
    matches!(backend, AudioBackend::Wasapi)
}

#[cfg(any(test, all(feature = "asio", windows)))]
fn normalize_driver_names(mut names: Vec<String>) -> Vec<String> {
    let self_name = astral_virtual_asio::abi::DRIVER_NAME;
    names.retain(|n| !n.trim().is_empty() && !n.trim().eq_ignore_ascii_case(self_name));
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    names
}

/// Enumerate installed ASIO driver names from `HKLM\SOFTWARE\ASIO` without loading
/// any third-party ASIO COM DLL (which would disrupt a live process-global driver).
#[cfg(all(feature = "asio", windows))]
fn enumerate_asio_registry() -> Vec<String> {
    use windows_sys::Win32::{
        Foundation::{ERROR_NO_MORE_ITEMS, ERROR_SUCCESS},
        System::Registry::{
            HKEY, HKEY_LOCAL_MACHINE, KEY_READ, RegCloseKey, RegEnumKeyExW, RegOpenKeyExW,
        },
    };

    struct RegKey(HKEY);
    impl Drop for RegKey {
        fn drop(&mut self) {
            unsafe { RegCloseKey(self.0) };
        }
    }

    const SUBKEY: &[u16] = &[
        b'S' as u16,
        b'O' as u16,
        b'F' as u16,
        b'T' as u16,
        b'W' as u16,
        b'A' as u16,
        b'R' as u16,
        b'E' as u16,
        b'\\' as u16,
        b'A' as u16,
        b'S' as u16,
        b'I' as u16,
        b'O' as u16,
        0,
    ];
    let mut raw: HKEY = std::ptr::null_mut();
    let status =
        unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, SUBKEY.as_ptr(), 0, KEY_READ, &mut raw) };
    if status != ERROR_SUCCESS || raw.is_null() {
        return Vec::new();
    }
    let _key = RegKey(raw);
    let mut names = Vec::new();
    let mut buf = [0u16; 512];
    let mut index = 0u32;
    loop {
        let mut len = buf.len() as u32;
        let rc = unsafe {
            RegEnumKeyExW(
                raw,
                index,
                buf.as_mut_ptr(),
                &mut len,
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if rc == ERROR_NO_MORE_ITEMS {
            break;
        }
        if rc != ERROR_SUCCESS {
            index = index.saturating_add(1);
            continue;
        }
        names.push(String::from_utf16_lossy(&buf[..len as usize]));
        index = index.saturating_add(1);
    }
    normalize_driver_names(names)
}

/// Enumerate installed ASIO driver names. Returns an empty list without `--features asio`.
pub fn list_asio_drivers() -> Vec<String> {
    #[cfg(all(feature = "asio", windows))]
    {
        enumerate_asio_registry()
    }
    #[cfg(all(feature = "asio", not(windows)))]
    {
        Vec::new()
    }
    #[cfg(not(feature = "asio"))]
    {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    struct Holder {
        #[serde(default)]
        audio_backend: AudioBackend,
        #[serde(default)]
        asio_device: Option<String>,
    }

    #[test]
    fn audio_backend_serde_defaults_and_round_trip() -> Result<(), serde_json::Error> {
        let legacy: Holder = serde_json::from_str("{}")?;
        assert_eq!(legacy.audio_backend, AudioBackend::Wasapi);
        assert_eq!(legacy.asio_device, None);

        let asio: Holder =
            serde_json::from_str(r#"{"audio_backend":"asio","asio_device":"Focusrite USB ASIO"}"#)?;
        assert_eq!(asio.audio_backend, AudioBackend::Asio);
        assert_eq!(asio.asio_device.as_deref(), Some("Focusrite USB ASIO"));

        let encoded = serde_json::to_string(&asio)?;
        assert!(encoded.contains(r#""audio_backend":"asio""#));
        assert_eq!(AudioBackend::Wasapi.as_str(), "wasapi");
        assert_eq!(AudioBackend::Asio.as_str(), "asio");
        Ok(())
    }

    #[test]
    fn asio_driver_normalization_sorts_dedups_and_drops_blanks() {
        let out = normalize_driver_names(vec![
            "Komplete Audio ASIO Driver".into(),
            "AstralAudio Virtual ASIO".into(),
            "astralaudio virtual asio".into(),
            " ".into(),
            "FL Studio ASIO".into(),
            "fl studio asio".into(),
        ]);
        assert_eq!(out, vec!["FL Studio ASIO", "Komplete Audio ASIO Driver"]);
    }

    #[cfg(all(feature = "asio", windows))]
    #[test]
    fn asio_registry_enumeration_does_not_load_drivers_or_crash() {
        // Safe to call repeatedly even with an ASIO driver installed/active (no LoadLibrary/ASIOInit).
        let first = list_asio_drivers();
        let second = list_asio_drivers();
        assert_eq!(first, second);
    }

    #[test]
    fn asio_disabled_enumeration_and_default_watch_suppression() {
        #[cfg(not(feature = "asio"))]
        {
            assert!(!asio_supported());
            assert!(list_asio_drivers().is_empty());
        }
        #[cfg(feature = "asio")]
        assert!(asio_supported());

        assert!(should_rebind_on_default_change(AudioBackend::Wasapi));
        assert!(!should_rebind_on_default_change(AudioBackend::Asio));
    }
}
