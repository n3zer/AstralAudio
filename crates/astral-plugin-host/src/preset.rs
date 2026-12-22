//! Presets reference executable native libraries. Only instantiate trusted presets.
use crate::{
    PluginFormat, PluginInfo,
    scan::{inspect, normalize, write_atomic},
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PresetError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("Unsupported preset schema {0}")]
    Version(u32),
    #[error("Invalid slot {0} (identity, mix or state format)")]
    Invalid(usize),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChainPreset {
    #[serde(default = "version")]
    pub schema_version: u32,
    pub slots: Vec<PresetSlot>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PresetSlot {
    pub format: PluginFormat,
    pub name: String,
    pub id: String,
    pub path: PathBuf,
    pub bypass: bool,
    pub wet_dry: f32,
    #[serde(default, with = "blob", skip_serializing_if = "Option::is_none")]
    pub state: Option<Vec<u8>>,
    #[serde(default, with = "blob", skip_serializing_if = "Option::is_none")]
    pub component_state: Option<Vec<u8>>,
    #[serde(default, with = "blob", skip_serializing_if = "Option::is_none")]
    pub controller_state: Option<Vec<u8>>,
}

mod blob {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    pub fn serialize<S: Serializer>(bytes: &Option<Vec<u8>>, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_some(&STANDARD.encode(bytes.as_deref().unwrap_or_default()))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<u8>>, D::Error> {
        Option::<String>::deserialize(d)?
            .map(|s| STANDARD.decode(s).map_err(D::Error::custom))
            .transpose()
    }
}

fn version() -> u32 {
    1
}
impl Default for ChainPreset {
    fn default() -> Self {
        Self {
            schema_version: version(),
            slots: vec![],
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Role {
    Input,
    Group,
    Output,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Tap {
    Pre,
    Post,
}
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum SignalMode {
    #[default]
    Stereo,
    Left,
    Right,
    Mono,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SendPreset {
    pub destination: u32,
    pub gain: f32,
    pub mute: bool,
    pub tap: Tap,
}
/// Allowed muted studio header accents for channel strips.
pub const CHANNEL_COLORS: &[&str] = &[
    "#4A7BA7", // Steel Blue
    "#4E8A6E", // Sage / Emerald
    "#B0833E", // Amber
    "#A85458", // Rose / Crimson
    "#7B66A3", // Violet
    "#6E7B85", // Slate
    "#3F878C", // Teal
];

/// Returns the canonical uppercase hex code if `color` is in `CHANNEL_COLORS`.
pub fn sanitize_channel_color(color: Option<&str>) -> Option<String> {
    let raw = color?.trim();
    CHANNEL_COLORS
        .iter()
        .find(|allowed| allowed.eq_ignore_ascii_case(raw))
        .map(|allowed| (*allowed).to_owned())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(from = "RawChannelPreset")]
pub struct ChannelPreset {
    pub id: u32,
    pub name: String,
    pub role: Role,
    pub device_label: String,
    #[serde(default)]
    pub input_device: Option<String>,
    /// Output buses only: `None` follows the system default, `Some("")` is silent.
    #[serde(default)]
    pub output_device: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    pub gain: f32,
    pub mute: bool,
    #[serde(default)]
    pub solo: bool,
    #[serde(default)]
    pub fx_bypass: bool,
    #[serde(default)]
    pub pan: f32,
    #[serde(default)]
    pub signal_mode: SignalMode,
    pub pinned_right: bool,
    pub sends: Vec<SendPreset>,
    pub chain: ChainPreset,
}

#[derive(Deserialize)]
struct RawChannelPreset {
    id: u32,
    name: String,
    role: Role,
    device_label: String,
    #[serde(default)]
    input_device: Option<String>,
    #[serde(default)]
    output_device: Option<String>,
    #[serde(default)]
    color: Option<String>,
    gain: f32,
    mute: bool,
    #[serde(default)]
    solo: bool,
    #[serde(default)]
    fx_bypass: bool,
    #[serde(default)]
    pan: f32,
    #[serde(default)]
    signal_mode: SignalMode,
    #[serde(default)]
    pinned_right: Option<bool>,
    sends: Vec<SendPreset>,
    chain: ChainPreset,
}

impl From<RawChannelPreset> for ChannelPreset {
    fn from(raw: RawChannelPreset) -> Self {
        Self {
            id: raw.id,
            name: raw.name,
            pinned_right: raw.pinned_right.unwrap_or(raw.role == Role::Output),
            role: raw.role,
            device_label: raw.device_label,
            input_device: raw.input_device,
            output_device: raw.output_device,
            color: sanitize_channel_color(raw.color.as_deref()),
            gain: raw.gain,
            mute: raw.mute,
            solo: raw.solo,
            fx_bypass: raw.fx_bypass,
            pan: if raw.pan.is_finite() {
                raw.pan.clamp(-1.0, 1.0)
            } else {
                0.0
            },
            signal_mode: raw.signal_mode,
            sends: raw.sends,
            chain: raw.chain,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SessionPreset {
    pub schema_version: u32,
    pub channels: Vec<ChannelPreset>,
}
impl SessionPreset {
    fn validate(&self) -> Result<(), PresetError> {
        if self.schema_version != version() {
            return Err(PresetError::Version(self.schema_version));
        }
        for c in &self.channels {
            c.chain.validate()?;
        }
        Ok(())
    }
    pub fn load(path: &Path) -> Result<Self, PresetError> {
        let session: Self = serde_json::from_slice(&fs::read(path)?)?;
        session.validate()?;
        Ok(session)
    }
    pub fn save(&self, path: &Path) -> Result<(), PresetError> {
        self.validate()?;
        write_atomic(path, &serde_json::to_vec_pretty(self)?)?;
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
pub enum Resolution {
    Found,
    MissingPlugin,
}

impl PresetSlot {
    pub fn new(info: &PluginInfo) -> Self {
        Self {
            format: info.format,
            path: info.path.clone(),
            id: info.id.clone(),
            name: info.name.clone(),
            bypass: false,
            wet_dry: 1.,
            state: None,
            component_state: None,
            controller_state: None,
        }
    }
    pub fn bind(&mut self, info: &PluginInfo) {
        self.path.clone_from(&info.path);
        self.id.clone_from(&info.id);
        self.name.clone_from(&info.name);
    }
    /// Only resolve trusted presets. The final fallback may inspect a native module outside the index.
    pub fn resolve(&mut self, index: &[PluginInfo]) -> Resolution {
        let name = normalize(&self.name);
        let candidates = index.iter().filter(|p| p.format == self.format);
        let matched = candidates
            .clone()
            .find(|p| p.id == self.id)
            .or_else(|| {
                candidates
                    .clone()
                    .find(|p| !name.is_empty() && normalize(&p.name) == name)
            })
            .or_else(|| candidates.clone().find(|p| p.path == self.path));
        if let Some(info) = matched {
            self.bind(info);
            return Resolution::Found;
        }
        if let Ok(path) = self.path.canonicalize() {
            let plugins = inspect(path);
            if let Some(info) = plugins
                .iter()
                .find(|p| p.id == self.id)
                .or_else(|| plugins.iter().find(|p| normalize(&p.name) == name))
                .or_else(|| plugins.first())
                .filter(|p| p.format == self.format)
            {
                self.bind(info);
                return Resolution::Found;
            }
        }
        Resolution::MissingPlugin
    }
}

impl ChainPreset {
    fn validate(&self) -> Result<(), PresetError> {
        if self.schema_version != version() {
            return Err(PresetError::Version(self.schema_version));
        }
        for (i, s) in self.slots.iter().enumerate() {
            let valid = match s.format {
                PluginFormat::Clap => s.component_state.is_none() && s.controller_state.is_none(),
                PluginFormat::Vst3 => {
                    s.state.is_none()
                        && (s.controller_state.is_none() || s.component_state.is_some())
                }
            };
            if !valid
                || !(0.0..=1.0).contains(&s.wet_dry)
                || s.id.is_empty()
                || PluginFormat::from_path(&s.path) != Some(s.format)
            {
                return Err(PresetError::Invalid(i));
            }
        }
        Ok(())
    }
    pub fn load(path: &Path) -> Result<Self, PresetError> {
        let preset: Self = serde_json::from_slice(&fs::read(path)?)?;
        preset.validate()?;
        Ok(preset)
    }
    pub fn save(&self, path: &Path) -> Result<(), PresetError> {
        self.validate()?;
        write_atomic(path, &serde_json::to_vec_pretty(self)?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atomic_preset_saves() -> Result<(), PresetError> {
        let dir = std::env::temp_dir().join(format!("astral-presets-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let path = dir.join("preset.json");
        let session = SessionPreset {
            schema_version: version(),
            channels: vec![],
        };
        let chain = ChainPreset {
            schema_version: version(),
            slots: vec![],
        };

        session.save(&path)?;
        assert_eq!(SessionPreset::load(&path)?, session);
        // An in-place write would also change the contents of the hard link.
        let original = dir.join("original.json");
        fs::hard_link(&path, &original)?;
        chain.save(&path)?;
        assert_eq!(ChainPreset::load(&path)?, chain);
        assert_eq!(SessionPreset::load(&original)?, session);
        fs::remove_file(&original)?;
        fs::hard_link(&path, &original)?;
        session.save(&path)?;
        assert_eq!(ChainPreset::load(&original)?, chain);
        fs::remove_file(&original)?;
        fs::remove_file(&path)?;

        // A directory cannot be replaced by a file, forcing rename to fail.
        fs::create_dir(&path)?;
        assert!(session.save(&path).is_err());
        fs::remove_dir(&path)?;
        assert!(fs::read_dir(&dir)?.next().is_none());
        fs::remove_dir(dir)?;
        Ok(())
    }

    #[test]
    fn resolution_priority() {
        let info = |id: &str, name: &str, path: &str| PluginInfo {
            format: PluginFormat::Clap,
            id: id.into(),
            name: name.into(),
            path: path.into(),
            vendor: String::new(),
        };
        let entries = [
            info("path", "Other", "a.clap"),
            info("name", "  dELAy   FX ", "b.clap"),
            info("id", "Renamed", "c.clap"),
        ];
        for n in 1..=3 {
            let mut slot = PresetSlot::new(&info("id", "Delay FX", "a.clap"));
            assert_eq!(slot.resolve(&entries[..n]), Resolution::Found);
            assert_eq!(slot.id, entries[n - 1].id);
        }
    }
    #[test]
    fn mixed_chain_round_trip() -> Result<(), PresetError> {
        let path = std::env::temp_dir().join(format!("astral-chain-{}.json", std::process::id()));
        let chain = ChainPreset {
            schema_version: 1,
            slots: vec![
                PresetSlot {
                    format: PluginFormat::Vst3,
                    name: "EQ".into(),
                    path: "Filter.vst3".into(),
                    id: "abc".into(),
                    bypass: true,
                    wet_dry: 0.37,
                    state: None,
                    component_state: Some(vec![0, 255, 1]),
                    controller_state: Some(vec![128, 0]),
                },
                PresetSlot {
                    format: PluginFormat::Clap,
                    name: "Delay".into(),
                    path: "Delay.clap".into(),
                    id: "org.delay".into(),
                    bypass: false,
                    wet_dry: 1.0,
                    state: Some((0..=255).collect()),
                    component_state: None,
                    controller_state: None,
                },
            ],
        };
        chain.save(&path)?;
        let json = fs::read_to_string(&path)?;
        let restored = ChainPreset::load(&path);
        assert!(json.contains("\"component_state\": \"AP8B\""));
        let mut restored = restored?;
        for slot in &mut restored.slots {
            assert_eq!(slot.resolve(&[]), Resolution::MissingPlugin);
        }
        restored.save(&path)?;
        assert_eq!(ChainPreset::load(&path)?, chain);
        let session = SessionPreset {
            schema_version: 1,
            channels: [Role::Output, Role::Group, Role::Input]
                .into_iter()
                .enumerate()
                .map(|(i, role)| ChannelPreset {
                    id: i as u32,
                    name: format!("Ch {i}"),
                    role,
                    device_label: "Default".into(),
                    input_device: (role == Role::Input).then(|| "USB Mic".into()),
                    output_device: (role == Role::Output).then(|| "Headphones".into()),
                    color: (role == Role::Input).then(|| "#4A7BA7".into()),
                    gain: 0.5,
                    mute: i == 2,
                    solo: i == 1,
                    fx_bypass: i == 2,
                    pan: match i {
                        0 => -0.5,
                        1 => 0.0,
                        _ => 0.75,
                    },
                    signal_mode: match i {
                        0 => SignalMode::Stereo,
                        1 => SignalMode::Left,
                        _ => SignalMode::Mono,
                    },
                    pinned_right: role == Role::Output,
                    sends: if i == 0 {
                        vec![]
                    } else {
                        vec![SendPreset {
                            destination: i as u32 - 1,
                            tap: if i == 1 { Tap::Pre } else { Tap::Post },
                            gain: 0.7,
                            mute: true,
                        }]
                    },
                    chain: chain.clone(),
                })
                .collect(),
        };
        session.save(&path)?;
        assert_eq!(SessionPreset::load(&path)?, session);
        assert_eq!(
            SessionPreset::load(&path)?.channels[0]
                .output_device
                .as_deref(),
            Some("Headphones")
        );
        // Legacy preset without `pinned_right` or `input_device` defaults cleanly.
        let mut legacy: serde_json::Value = serde_json::from_slice(&fs::read(&path)?)?;
        if let Some(channels) = legacy["channels"].as_array_mut() {
            for ch in channels {
                if let Some(obj) = ch.as_object_mut() {
                    obj.remove("pinned_right");
                    obj.remove("input_device");
                    obj.remove("output_device");
                    obj.remove("color");
                    obj.remove("solo");
                    obj.remove("fx_bypass");
                    obj.remove("pan");
                }
            }
        }
        fs::write(&path, serde_json::to_vec_pretty(&legacy)?)?;
        let restored = SessionPreset::load(&path)?;
        assert!(restored.channels[0].pinned_right);
        assert!(!restored.channels[1].pinned_right);
        assert!(!restored.channels[2].pinned_right);
        assert!(restored.channels.iter().all(|c| c.input_device.is_none()));
        assert!(restored.channels.iter().all(|c| c.output_device.is_none()));
        assert!(restored.channels.iter().all(|c| c.color.is_none()));
        assert!(restored.channels.iter().all(|c| !c.solo));
        assert!(restored.channels.iter().all(|c| !c.fx_bypass));
        assert!(restored.channels.iter().all(|c| c.pan == 0.0));
        // Invalid color strings deserialize safely to None; valid hex normalizes case.
        if let Some(channels) = legacy["channels"].as_array_mut() {
            channels[0]["color"] = serde_json::json!("not-a-color");
            channels[1]["color"] = serde_json::json!("#4e8a6e");
        }
        fs::write(&path, serde_json::to_vec_pretty(&legacy)?)?;
        let sanitized = SessionPreset::load(&path)?;
        assert_eq!(sanitized.channels[0].color, None);
        assert_eq!(sanitized.channels[1].color.as_deref(), Some("#4E8A6E"));
        assert_eq!(sanitize_channel_color(Some("javascript:alert(1)")), None);
        assert_eq!(sanitize_channel_color(Some("#123456")), None);
        assert_eq!(
            sanitize_channel_color(Some(" #a85458 ")).as_deref(),
            Some("#A85458")
        );
        fs::remove_file(path)?;
        Ok(())
    }
}
