use astral_engine::AudioPlugin;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginFormat {
    Clap,
    Vst3,
}

/// Loaders wrap native instances behind the engine's processing contract.
pub trait PluginLoader {
    type Error: std::error::Error;
    fn format(&self) -> PluginFormat;
    fn load(&self, path: &Path) -> Result<Box<dyn AudioPlugin>, Self::Error>;
}

mod clap;
pub mod preset;
pub mod scan;
mod vst3;
#[cfg(windows)]
mod window;
pub use clap::{ClapEditor, ClapError, ClapPlugin};
pub use scan::{PluginInfo, scan_plugins};
pub use vst3::{Vst3Editor, Vst3Error, Vst3Plugin, Vst3State};

pub struct ClapLoader;
impl PluginLoader for ClapLoader {
    type Error = ClapError;
    fn format(&self) -> PluginFormat {
        PluginFormat::Clap
    }
    fn load(&self, path: &Path) -> Result<Box<dyn AudioPlugin>, ClapError> {
        Ok(Box::new(ClapPlugin::load(path, None)?))
    }
}
#[derive(Debug)]
pub struct Parameter {
    pub id: u32,
    pub name: String,
    pub min: f64,
    pub max: f64,
    pub default: f64,
}

impl PluginFormat {
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?;
        if ext.eq_ignore_ascii_case("clap") {
            Some(Self::Clap)
        } else if ext.eq_ignore_ascii_case("vst3") {
            Some(Self::Vst3)
        } else {
            None
        }
    }
}
impl std::fmt::Display for PluginFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Clap => "CLAP",
            Self::Vst3 => "VST3",
        })
    }
}

pub struct Vst3Loader;
impl PluginLoader for Vst3Loader {
    type Error = Vst3Error;
    fn format(&self) -> PluginFormat {
        PluginFormat::Vst3
    }
    fn load(&self, path: &Path) -> Result<Box<dyn AudioPlugin>, Self::Error> {
        Ok(Box::new(Vst3Plugin::load(path, None)?))
    }
}

impl PluginInfo {
    /// Instantiate the exact class, including in multi-class modules.
    pub fn load(&self) -> Result<Box<dyn AudioPlugin>, Box<dyn std::error::Error>> {
        match self.format {
            PluginFormat::Clap => Ok(Box::new(ClapPlugin::load(&self.path, Some(&self.id))?)),
            PluginFormat::Vst3 => Ok(Box::new(Vst3Plugin::load(&self.path, Some(&self.id))?)),
        }
    }
}
