use crate::{ClapError, PluginFormat, vst3};
use clack_host::{entry::PluginEntry, factory::plugin::PluginFactory};
use std::{
    collections::BTreeSet,
    env, fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct PluginInfo {
    pub format: PluginFormat,
    pub path: PathBuf,
    pub id: String,
    pub name: String,
    pub vendor: String,
}

fn is_audio_effect<'a>(features: impl IntoIterator<Item = &'a str>) -> bool {
    features
        .into_iter()
        .any(|feature| feature.eq_ignore_ascii_case("audio-effect"))
}

pub(crate) fn open(path: &Path) -> Result<(PluginEntry, Vec<PluginInfo>), ClapError> {
    open_filtered(path, false)
}

fn open_filtered(path: &Path, fx_only: bool) -> Result<(PluginEntry, Vec<PluginInfo>), ClapError> {
    let path = fs::canonicalize(path)?;
    // Native code boundary. Only scan trusted installations conforming to the CLAP ABI.
    let entry = unsafe { PluginEntry::load(&path) }.map_err(|e| ClapError::Load(e.to_string()))?;
    let factory = entry
        .get_factory::<PluginFactory>()
        .ok_or(ClapError::Missing)?;
    let plugins = factory
        .plugin_descriptors()
        .filter(|desc| !fx_only || is_audio_effect(desc.features().filter_map(|f| f.to_str().ok())))
        .filter_map(|desc| {
            Some(PluginInfo {
                format: PluginFormat::Clap,
                path: path.clone(),
                id: desc.id()?.to_str().ok()?.into(),
                name: desc.name()?.to_string_lossy().into_owned(),
                vendor: desc
                    .vendor()
                    .map(|v| v.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            })
        })
        .collect();
    Ok((entry, plugins))
}

fn discover(root: &Path, files: &mut BTreeSet<PathBuf>) {
    if PluginFormat::from_path(root).is_some() {
        if let Ok(path) = fs::canonicalize(root) {
            files.insert(path);
        }
        return;
    }
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|t| t.is_file() || t.is_dir()) {
            discover(&entry.path(), files);
        }
    }
}

/// Loads native libraries in-process. Only use trusted plugin directories.
pub fn scan_plugins(custom: Option<&Path>) -> Vec<PluginInfo> {
    let mut settings = Settings::read().unwrap_or_default();
    settings
        .plugin_search_paths
        .extend(custom.map(Path::to_owned));
    settings.scan()
}

fn default_true() -> bool {
    true
}

#[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
pub struct Settings {
    // Store only additions so relocating the config doesn't freeze system paths.
    #[serde(default)]
    pub plugin_search_paths: Vec<PathBuf>,
    #[serde(default)]
    pub start_with_windows: bool,
    #[serde(default = "default_true")]
    pub safety_limiter: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_scene: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            plugin_search_paths: Vec::new(),
            start_with_windows: false,
            safety_limiter: true,
            active_scene: None,
        }
    }
}

impl Settings {
    pub fn config_dir() -> std::io::Result<PathBuf> {
        let base = if cfg!(windows) {
            env::var_os("APPDATA").map(PathBuf::from)
        } else {
            env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
        };
        Ok(base
            .ok_or_else(|| std::io::Error::other("No config directory"))?
            .join("AstralAudio"))
    }
    fn path() -> std::io::Result<PathBuf> {
        Ok(Self::config_dir()?.join("settings.json"))
    }
    pub fn read() -> std::io::Result<Self> {
        Ok(Self::read_from(&Self::path()?))
    }
    fn read_from(path: &Path) -> Self {
        match Self::load(path) {
            Ok(settings) => settings,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(e) => {
                eprintln!(
                    "Failed to load settings ({}): {e}; using defaults",
                    path.display()
                );
                Self::default()
            }
        }
    }
    pub fn persist(&self) -> std::io::Result<()> {
        self.save(&Self::path()?)
    }
    pub fn load(path: &Path) -> std::io::Result<Self> {
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let bytes = serde_json::to_vec_pretty(self)?;
        write_atomic(path, &bytes)
    }
    pub fn scan(&self) -> Vec<PluginInfo> {
        let mut files = BTreeSet::new();
        for root in default_paths().iter().chain(&self.plugin_search_paths) {
            discover(root, &mut files);
        }
        index(files.into_iter().flat_map(inspect_effects))
    }
}

pub fn default_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    #[cfg(windows)]
    for (key, dir) in [
        ("COMMONPROGRAMFILES", "CLAP"),
        ("COMMONPROGRAMFILES", "VST3"),
        ("LOCALAPPDATA", "Programs/Common/VST3"),
        ("LOCALAPPDATA", "Programs/Common/CLAP"),
    ] {
        if let Some(base) = env::var_os(key) {
            paths.push(PathBuf::from(base).join(dir));
        }
    }
    #[cfg(target_os = "macos")]
    {
        paths.push(PathBuf::from("/Library/Audio/Plug-Ins/VST3"));
        paths.push(PathBuf::from("/Library/Audio/Plug-Ins/CLAP"));
        if let Some(home) = env::var_os("HOME") {
            paths.push(PathBuf::from(&home).join("Library/Audio/Plug-Ins/VST3"));
            paths.push(PathBuf::from(home).join("Library/Audio/Plug-Ins/CLAP"));
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        paths.push(PathBuf::from("/usr/lib/vst3"));
        paths.push(PathBuf::from("/usr/local/lib/vst3"));
        paths.push(PathBuf::from("/usr/lib/clap"));
        paths.push(PathBuf::from("/usr/local/lib/clap"));
        if let Some(home) = env::var_os("HOME") {
            paths.push(PathBuf::from(&home).join(".vst3"));
            paths.push(PathBuf::from(home).join(".clap"));
        }
    }
    paths
}

pub fn inspect(path: PathBuf) -> Vec<PluginInfo> {
    match PluginFormat::from_path(&path) {
        Some(PluginFormat::Clap) => open(&path).ok().map(|(_, plugins)| plugins),
        Some(PluginFormat::Vst3) => vst3::inspect(path).ok(),
        None => None,
    }
    .unwrap_or_default()
}

fn inspect_effects(path: PathBuf) -> Vec<PluginInfo> {
    match PluginFormat::from_path(&path) {
        Some(PluginFormat::Clap) => open_filtered(&path, true).ok().map(|(_, plugins)| plugins),
        Some(PluginFormat::Vst3) => vst3::inspect_effects(path).ok(),
        None => None,
    }
    .unwrap_or_default()
}

pub fn normalize(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn index(plugins: impl Iterator<Item = PluginInfo>) -> Vec<PluginInfo> {
    let mut seen = BTreeSet::new();
    let mut entries: Vec<_> = plugins
        .filter(|p| seen.insert((p.format as u8, p.id.clone())))
        .collect();
    entries.sort_by_cached_key(|p| normalize(&p.name));
    entries
}

pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::{
        io::Write,
        sync::atomic::{AtomicU64, Ordering},
    };
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let tmp = path.with_extension(format!(
        "tmp.{}.{stamp}.{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let mut file = fs::File::create_new(&tmp)?;
    let result = (|| {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_clap_audio_effect_features() {
        assert!(is_audio_effect(["audio-effect", "equalizer"]));
        assert!(is_audio_effect(["Audio-Effect"]));
        assert!(!is_audio_effect(["instrument", "synthesizer"]));
        assert!(!is_audio_effect(std::iter::empty()));
    }

    #[test]
    fn settings_and_index() -> std::io::Result<()> {
        let path = env::temp_dir().join(format!("settings-{}.json", std::process::id()));
        let settings = Settings {
            plugin_search_paths: vec!["custom/fx".into()],
            start_with_windows: true,
            safety_limiter: false,
            active_scene: Some("Stream".into()),
        };
        settings.save(&path)?;
        assert_eq!(Settings::load(&path)?, settings);
        // Legacy settings without `safety_limiter` or `active_scene` default cleanly.
        let legacy: serde_json::Value = serde_json::json!({ "plugin_search_paths": [] });
        fs::write(&path, serde_json::to_vec_pretty(&legacy)?)?;
        let restored = Settings::load(&path)?;
        assert!(restored.safety_limiter);
        assert_eq!(restored.active_scene, None);
        // Missing `plugin_search_paths` defaults to empty vec cleanly.
        fs::write(&path, r#"{ "safety_limiter": false }"#)?;
        let missing_paths = Settings::read_from(&path);
        assert!(missing_paths.plugin_search_paths.is_empty());
        assert!(!missing_paths.safety_limiter);
        // Corrupt JSON falls back to defaults without failing startup.
        fs::write(&path, b"{not json")?;
        assert_eq!(Settings::read_from(&path), Settings::default());
        fs::remove_file(&path)?;
        // Atomic save leaves no leftover temp files in the directory.
        let dir = env::temp_dir().join(format!("astral-settings-atomic-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let atomic_path = dir.join("settings.json");
        settings.save(&atomic_path)?;
        assert_eq!(Settings::load(&atomic_path)?, settings);
        let entries: Vec<_> = fs::read_dir(&dir)?.collect::<std::io::Result<_>>()?;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].file_name(), "settings.json");
        fs::remove_dir_all(&dir)?;
        let plugin = PluginInfo {
            format: PluginFormat::Clap,
            id: "a".into(),
            path: "a.clap".into(),
            name: "A".into(),
            vendor: String::new(),
        };
        let copy = PluginInfo {
            path: "b.clap".into(),
            ..plugin.clone()
        };
        assert_eq!(index([plugin, copy].into_iter()).len(), 1);
        Ok(())
    }
    #[test]
    fn discovers_nested_files_and_treats_bundles_as_leaves() -> std::io::Result<()> {
        let root = env::temp_dir().join(format!("astral-scan-{}", std::process::id()));
        fs::create_dir(&root)?;
        let bundle = root.join("effect.VST3");
        let nested = root.join("vendor").join("gain.CLAP");
        fs::create_dir(&bundle)?;
        fs::create_dir(root.join("vendor"))?;
        fs::write(bundle.join("inner.clap"), [])?;
        fs::write(root.join("skip.dll"), [])?;
        fs::write(&nested, [])?;
        let mut files = BTreeSet::new();
        discover(&root, &mut files);
        discover(&nested, &mut files);
        let expected = BTreeSet::from([fs::canonicalize(bundle)?, fs::canonicalize(nested)?]);
        fs::remove_dir_all(root)?;
        assert_eq!(files, expected);
        Ok(())
    }
}
