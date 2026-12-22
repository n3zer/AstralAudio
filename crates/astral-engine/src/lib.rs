mod delay;
use delay::DelayLine;
pub mod resample;
mod swap;
pub use swap::{AudioChain, ChainControl, ChainPublisher};

use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, Ordering},
};
use thiserror::Error;

/// Prepare on the control thread. Processing must be bounded, allocation-free,
/// nonblocking and panic-free, with no I/O or destruction of owned resources.
pub trait AudioPlugin: Send + Sync {
    fn prepare(&mut self, sample_rate: u32, max_block_size: usize);
    fn process(&mut self, left: &mut [f32], right: &mut [f32]);
    /// The mixer calls this only for routed inserts. Stereo effects may ignore the key.
    fn process_with_sidechain(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        _sidechain: Option<(&[f32], &[f32])>,
    ) {
        self.process(left, right);
    }
    fn latency_samples(&self) -> usize;
    fn reset(&mut self);
    /// Called off-thread when retaining a processor across a stream shutdown.
    fn suspend(&mut self) {}
}

pub struct SlotControls {
    keep_active: AtomicBool,
    // Only touched during off-thread chain retirement and reconstruction.
    parked: std::sync::Mutex<Option<Box<dyn AudioPlugin>>>,
    bypass: AtomicBool,
    wet_dry: AtomicU32,
}

// Each parameter is independent and publishes no other memory.
impl SlotControls {
    pub fn resume(self: &Arc<Self>) -> Option<FxSlot> {
        let plugin = self.parked.lock().ok()?.take()?;
        Some(FxSlot {
            plugin: Some(plugin),
            controls: Arc::clone(self),
            dry_delay: DelayLine::default(),
            latency: 0,
        })
    }
    /// Process even when dry and retain the instance across stream restarts.
    pub fn set_keep_active(&self, active: bool) {
        self.keep_active.store(active, Ordering::Relaxed);
        if !active && let Ok(mut parked) = self.parked.lock() {
            let plugin = parked.take();
            drop(parked);
            drop(plugin);
        }
    }
    pub fn set_bypass(&self, bypass: bool) {
        self.bypass.store(bypass, Ordering::Relaxed);
    }

    /// 0 is dry, 1 is wet. Ignore invalid non-finite automation.
    pub fn set_wet_dry(&self, wet: f32) {
        if wet.is_finite() {
            self.wet_dry
                .store(wet.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        }
    }
}

pub struct FxSlot {
    plugin: Option<Box<dyn AudioPlugin>>,
    dry_delay: DelayLine,
    latency: usize,
    pub controls: Arc<SlotControls>,
}

impl Drop for FxSlot {
    fn drop(&mut self) {
        // A monitor restart retires the chain but must preserve an open session.
        if self.controls.keep_active.load(Ordering::Relaxed)
            && let Some(mut plugin) = self.plugin.take()
        {
            plugin.suspend();
            if let Ok(mut parked) = self.controls.parked.lock() {
                *parked = Some(plugin);
            }
        }
    }
}
impl FxSlot {
    pub fn new(plugin: impl AudioPlugin + 'static) -> Self {
        Self::from_boxed(Box::new(plugin))
    }

    pub fn from_boxed(plugin: Box<dyn AudioPlugin>) -> Self {
        Self {
            plugin: Some(plugin),
            dry_delay: DelayLine::default(),
            latency: 0,
            controls: Arc::new(SlotControls {
                parked: Default::default(),
                keep_active: AtomicBool::new(false),
                bypass: AtomicBool::new(false),
                wet_dry: AtomicU32::new(1.0f32.to_bits()),
            }),
        }
    }
}

#[derive(Debug, Error, PartialEq)]
pub enum ChainError {
    #[error("sample rate and block capacity must be positive")]
    InvalidConfig,
    #[error("stereo block has unequal channels or exceeds prepared capacity")]
    InvalidBlock,
    #[error("replacement must match the active sample rate and block capacity")]
    Incompatible,
    #[error("chain must have one owner and no weak references")]
    Shared,
}

pub struct FxChain {
    slots: Vec<FxSlot>,
    sample_rate: u32,
    dry_left: Vec<f32>,
    dry_right: Vec<f32>,
}

impl FxChain {
    pub fn new(
        mut slots: Vec<FxSlot>,
        sample_rate: u32,
        max_block_size: usize,
    ) -> Result<Self, ChainError> {
        if sample_rate == 0 || max_block_size == 0 {
            return Err(ChainError::InvalidConfig);
        }
        for slot in &mut slots {
            let Some(plugin) = slot.plugin.as_mut() else {
                continue;
            };
            plugin.prepare(sample_rate, max_block_size);
            slot.latency = plugin.latency_samples();
            slot.dry_delay = DelayLine::new(slot.latency.min(delay::DEFAULT_MAX_PDC));
        }
        Ok(Self {
            slots,
            sample_rate,
            dry_left: vec![0.; max_block_size],
            dry_right: vec![0.; max_block_size],
        })
    }

    /// Prepared latency is stable across bypass and wet/dry automation.
    /// Republish a prepared chain if a plugin changes its reported latency.
    pub fn latency_samples(&self) -> usize {
        self.slots
            .iter()
            .fold(0usize, |sum, slot| sum.saturating_add(slot.latency))
    }

    /// Reorder prepared slots off-thread before publishing the chain.
    pub fn swap_slots(&mut self, a: usize, b: usize) {
        self.slots.swap(a, b)
    }

    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) -> Result<(), ChainError> {
        self.process_slots(left, right, |_| None)
    }

    fn process_slots<'a>(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        sidechain: impl Fn(usize) -> Option<(&'a [f32], &'a [f32])>,
    ) -> Result<(), ChainError> {
        let n = left.len();
        if right.len() != n || n > self.dry_left.len() {
            return Err(ChainError::InvalidBlock);
        }
        if n == 0 {
            return Ok(());
        }
        let dry_l = &mut self.dry_left[..n];
        let dry_r = &mut self.dry_right[..n];
        for (index, slot) in self.slots.iter_mut().enumerate() {
            let Some(plugin) = slot.plugin.as_mut() else {
                continue;
            };
            let mut process = |l: &mut [f32], r: &mut [f32]| match sidechain(index) {
                Some(key) => plugin.process_with_sidechain(l, r, Some(key)),
                None => plugin.process(l, r),
            };
            let wet = if slot.controls.bypass.load(Ordering::Relaxed) {
                0.
            } else {
                f32::from_bits(slot.controls.wet_dry.load(Ordering::Relaxed))
            };
            // Keep dry history warm even while fully wet so bypass retains timing.
            if slot.latency != 0 {
                for i in 0..n {
                    [dry_l[i], dry_r[i]] = slot.dry_delay.tick([left[i], right[i]]);
                }
            } else if wet != 0. && wet != 1. {
                dry_l.copy_from_slice(left);
                dry_r.copy_from_slice(right);
            }
            if wet == 0. {
                let pump = slot.controls.keep_active.load(Ordering::Relaxed);
                if pump {
                    if slot.latency == 0 {
                        dry_l.copy_from_slice(left);
                        dry_r.copy_from_slice(right);
                    }
                    process(left, right);
                }
                if pump || slot.latency != 0 {
                    left.copy_from_slice(dry_l);
                    right.copy_from_slice(dry_r);
                }
                continue;
            }
            if wet == 1. {
                process(left, right);
                continue;
            }
            process(left, right);
            for (out, dry) in left
                .iter_mut()
                .chain(right.iter_mut())
                .zip(dry_l.iter().chain(dry_r.iter()))
            {
                *out = *dry * (1. - wet) + *out * wet;
            }
        }
        Ok(())
    }
}

pub mod mixer;
#[cfg(test)]
mod tests;
