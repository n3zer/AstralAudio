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

/// Enumerate installed ASIO driver names. Returns an empty list without `--features asio`.
pub fn list_asio_drivers() -> Vec<String> {
    #[cfg(feature = "asio")]
    {
        use cpal::traits::{DeviceTrait, HostTrait};
        let Ok(host) = cpal::host_from_id(cpal::HostId::Asio) else {
            return Vec::new();
        };
        let Ok(devices) = host.devices() else {
            return Vec::new();
        };
        let mut names: Vec<String> = devices.filter_map(|d| d.name().ok()).collect();
        names.sort_by_key(|n| n.to_lowercase());
        names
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
