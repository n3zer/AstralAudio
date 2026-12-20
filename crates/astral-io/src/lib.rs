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
pub mod live;
