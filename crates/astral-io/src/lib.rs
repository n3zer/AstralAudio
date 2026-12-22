pub mod apps;
mod backend;
pub mod cues;
pub mod default_watch;
pub mod shm;

pub use backend::{
    AudioBackend, asio_supported, list_asio_drivers, should_rebind_on_default_change,
};

use cpal::traits::{DeviceTrait, HostTrait};
use std::ops::RangeInclusive;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DeviceError {
    #[error(transparent)]
    Enumeration(#[from] cpal::DevicesError),
    #[error(transparent)]
    Name(#[from] cpal::DeviceNameError),
    #[error(transparent)]
    Formats(#[from] cpal::SupportedStreamConfigsError),
    #[error("{0}")]
    Backend(String),
}

#[derive(Clone, Copy, Debug)]
pub enum Direction {
    Input,
    Output,
}

#[derive(Debug, PartialEq)]
pub struct Format {
    pub channels: u16,
    pub sample_rates_hz: RangeInclusive<u32>,
    /// None when the backend does not report a range.
    pub buffer_frames: Option<RangeInclusive<u32>>,
}

/// Query on the control thread. Virtual endpoints can supply changing capabilities.
pub trait AudioDevice {
    fn name(&self) -> Result<String, DeviceError>;
    fn formats(&self, direction: Direction) -> Result<Vec<Format>, DeviceError>;
}

pub struct HardwareDevice(cpal::Device);

impl AudioDevice for HardwareDevice {
    fn name(&self) -> Result<String, DeviceError> {
        Ok(self.0.name()?)
    }
    fn formats(&self, direction: Direction) -> Result<Vec<Format>, DeviceError> {
        let mut formats = Vec::new();
        let mut add = |config: cpal::SupportedStreamConfigRange| {
            let format = Format {
                channels: config.channels(),
                sample_rates_hz: config.min_sample_rate().0..=config.max_sample_rate().0,
                buffer_frames: match config.buffer_size() {
                    cpal::SupportedBufferSize::Unknown
                    | cpal::SupportedBufferSize::Range {
                        min: 0,
                        max: u32::MAX,
                    } => None,
                    cpal::SupportedBufferSize::Range { min, max } => Some(*min..=*max),
                },
            };
            if !formats.contains(&format) {
                formats.push(format);
            }
        };
        match direction {
            Direction::Input => self.0.supported_input_configs()?.for_each(&mut add),
            Direction::Output => self.0.supported_output_configs()?.for_each(&mut add),
        }
        Ok(formats)
    }
}

pub fn default_device(direction: Direction) -> Option<HardwareDevice> {
    let host = cpal::default_host();
    match direction {
        Direction::Input => host.default_input_device(),
        Direction::Output => host.default_output_device(),
    }
    .map(HardwareDevice)
}

pub fn devices() -> Result<impl Iterator<Item = HardwareDevice>, DeviceError> {
    Ok(cpal::default_host().devices()?.map(HardwareDevice))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub sample_rate: Option<u32>,
    pub channels: Option<u16>,
}

pub type InputDeviceInfo = DeviceInfo;
pub type OutputDeviceInfo = DeviceInfo;

/// Usable f32 devices for one direction, system default first, then by name.
fn list_devices(direction: Direction) -> Result<Vec<DeviceInfo>, DeviceError> {
    let host = cpal::default_host();
    let (default_name, devices) = match direction {
        Direction::Input => (
            host.default_input_device().and_then(|d| d.name().ok()),
            host.input_devices()?,
        ),
        Direction::Output => (
            host.default_output_device().and_then(|d| d.name().ok()),
            host.output_devices()?,
        ),
    };
    let mut list = Vec::new();
    for device in devices {
        let Ok(name) = device.name() else {
            continue;
        };
        let config = match direction {
            Direction::Input => device
                .supported_input_configs()
                .ok()
                .and_then(live::best_config),
            Direction::Output => device
                .supported_output_configs()
                .ok()
                .and_then(live::best_config),
        };
        let Some(config) = config else {
            continue;
        };
        let is_default = default_name.as_deref() == Some(name.as_str());
        list.push(DeviceInfo {
            id: name.clone(),
            name,
            is_default,
            sample_rate: Some(config.sample_rate.0),
            channels: Some(config.channels),
        });
    }
    list.sort_by(|a, b| {
        b.is_default
            .cmp(&a.is_default)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(list)
}

pub fn input_devices() -> Result<Vec<InputDeviceInfo>, DeviceError> {
    list_devices(Direction::Input)
}

pub fn output_devices() -> Result<Vec<OutputDeviceInfo>, DeviceError> {
    list_devices(Direction::Output)
}

pub(crate) fn find_input_device(name: &str) -> Option<cpal::Device> {
    let host = cpal::default_host();
    host.input_devices()
        .ok()?
        .find(|d| d.name().ok().as_deref() == Some(name))
}

pub(crate) fn find_output_device(name: &str) -> Option<cpal::Device> {
    let host = cpal::default_host();
    host.output_devices()
        .ok()?
        .find(|d| d.name().ok().as_deref() == Some(name))
}

pub mod live;
