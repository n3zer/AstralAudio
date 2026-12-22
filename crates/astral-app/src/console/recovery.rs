//! A republished chain may reference the same prepared neighbors until the old
//! chain is retired. Only one chain processes a bus at a block boundary.
use super::*;
use astral_engine::AudioPlugin;
use astral_vst_host::insert::{Insert, Reload};
use std::sync::{
    Weak,
    atomic::{AtomicPtr, Ordering},
};

struct Processor {
    plugin: AtomicPtr<Box<dyn AudioPlugin>>,
    latency: usize,
}
impl Processor {
    fn new(mut plugin: Box<dyn AudioPlugin>, rate: u32, n: usize) -> Arc<Self> {
        plugin.prepare(rate, n);
        Arc::new(Self {
            latency: plugin.latency_samples(),
            plugin: AtomicPtr::new(Box::into_raw(Box::new(plugin))),
        })
    }
    fn with(&self, f: impl FnOnce(&mut dyn AudioPlugin)) {
        // Null transfers exclusive access without waiting. The final Arc cannot
        // be released during this borrow and retirement is off the callback.
        let ptr = self.plugin.swap(std::ptr::null_mut(), Ordering::Acquire);
        if !ptr.is_null() {
            f(unsafe { &mut **ptr });
            self.plugin.store(ptr, Ordering::Release);
        }
    }
}
impl Drop for Processor {
    fn drop(&mut self) {
        let ptr = *self.plugin.get_mut();
        if !ptr.is_null() {
            // Last owner of the allocation from Processor::new.
            unsafe {
                drop(Box::from_raw(ptr));
            }
        }
    }
}

struct Prepared {
    inner: Arc<Processor>,
    suspended: bool,
    latency: usize,
}
impl Prepared {
    fn slot(inner: Arc<Processor>) -> FxSlot {
        FxSlot::new(Self {
            latency: inner.latency,
            inner,
            suspended: false,
        })
    }
}
impl AudioPlugin for Prepared {
    fn prepare(&mut self, rate: u32, n: usize) {
        // A resumed editor may have crossed a device change. Ordinary reloads
        // must not reprepare a neighbor that is still rendering.
        if self.suspended {
            self.inner.with(|p| {
                p.prepare(rate, n);
                self.latency = p.latency_samples();
            });
            self.suspended = false;
        }
    }
    fn suspend(&mut self) {
        self.inner.with(|p| p.suspend());
        self.suspended = true;
    }
    fn reset(&mut self) {
        self.inner.with(|p| p.reset());
    }
    fn latency_samples(&self) -> usize {
        self.latency
    }
    fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        self.inner.with(|p| p.process(l, r));
    }
    fn process_with_sidechain(
        &mut self,
        l: &mut [f32],
        r: &mut [f32],
        sidechain: Option<(&[f32], &[f32])>,
    ) {
        self.inner
            .with(|p| p.process_with_sidechain(l, r, sidechain));
    }
}

type Key = (u32, usize);
#[derive(Default)]
pub(super) struct Recovery {
    processors: HashMap<Key, Weak<Processor>>,
    jobs: HashMap<Key, Reload>,
}
impl Recovery {
    pub(super) fn cancel(&mut self, editing: Option<Key>) {
        self.jobs.clear();
        self.processors.retain(|key, _| Some(*key) == editing);
    }
    pub(super) fn forget(&mut self, id: u32) {
        self.jobs.retain(|key, _| key.0 != id);
        self.processors.retain(|key, _| key.0 != id);
    }
    pub(super) fn prepare(
        &mut self,
        key: Key,
        plugin: Box<dyn AudioPlugin>,
        rate: u32,
        n: usize,
    ) -> FxSlot {
        let processor = Processor::new(plugin, rate, n);
        self.processors.insert(key, Arc::downgrade(&processor));
        Prepared::slot(processor)
    }
}

impl Audio {
    pub fn reload_insert(&mut self, c: &ChannelPreset, j: usize) -> Result {
        let key = (c.id, j);
        let live = self.live.as_ref().ok_or("Engine stopped")?;
        let handle = self.sandbox(key).ok_or("Not a sandboxed insert")?;
        let binary = std::env::current_exe()?.with_file_name("astral-vst-host.exe");
        let job = handle.reload(&binary, &c.chain.slots[j], live.sample_rate, BLOCK as usize)?;
        self.recovery.jobs.insert(key, job);
        Ok(())
    }
    pub(super) fn finish_reloads(&mut self, s: &SessionPreset) -> bool {
        if self.editing.is_some() {
            return false;
        }
        let mut changed = false;
        while let Some(key) = self
            .recovery
            .jobs
            .iter()
            .find(|(_, job)| job.finished())
            .map(|(&key, _)| key)
        {
            let Some(job) = self.recovery.jobs.remove(&key) else {
                break;
            };
            changed = true;
            if let Ok(insert) = job.finish()
                && let Err(e) = self.replace_insert(s, key, insert)
                && let Some(handle) = self.sandbox(key)
            {
                handle.reload_failed(e.to_string());
            }
        }
        changed
    }
    fn replace_insert(&mut self, s: &SessionPreset, key: Key, insert: Insert) -> Result {
        let channel = s
            .channels
            .iter()
            .find(|c| c.id == key.0)
            .ok_or("Channel removed")?;
        let live = self.live.as_ref().ok_or("Engine stopped")?;
        let rate = live.sample_rate;
        // The graph retains BLOCK even when the device negotiates another size.
        let n = BLOCK as usize;
        let publisher = self.control(s, channel).ok_or("Offline")?.fx.publisher();
        let editor = Editor::Sandbox(insert.handle());
        let replacement = Processor::new(Box::new(insert), rate, n);
        let mut fx = Vec::new();
        let mut controls = Vec::new();
        for (j, preset) in channel.chain.slots.iter().enumerate() {
            let k = (key.0, j);
            if !self.slots.contains_key(&k) {
                continue;
            }
            let processor = if k == key {
                Arc::clone(&replacement)
            } else {
                self.recovery
                    .processors
                    .get(&k)
                    .and_then(Weak::upgrade)
                    .ok_or("Neighbor no longer available")?
            };
            let effect = Prepared::slot(processor);
            effect.controls.set_bypass(preset.bypass);
            effect.controls.set_wet_dry(preset.wet_dry);
            controls.push((k, Arc::clone(&effect.controls)));
            fx.push(effect);
        }
        // Only replace the FX chain. The mixer recalculates PDC on publication.
        publisher.publish(Arc::new(FxChain::new(fx, rate, n)?))?;
        self.reroute_pending |= !self.sidechains.is_empty();
        self.recovery
            .processors
            .insert(key, Arc::downgrade(&replacement));
        for (k, ctrl) in controls {
            if let Some((old, ed)) = self.slots.get_mut(&k) {
                if k == key {
                    *ed = editor.clone();
                }
                *old = ctrl;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Counter(usize);
    impl AudioPlugin for Counter {
        fn prepare(&mut self, _: u32, _: usize) {
            self.0 = 0;
        }
        fn reset(&mut self) {
            self.0 = 0;
        }
        fn latency_samples(&self) -> usize {
            0
        }
        fn process(&mut self, l: &mut [f32], _: &mut [f32]) {
            self.0 += 1;
            l.fill(self.0 as f32);
        }
    }
    #[test]
    fn publication_keeps_neighbor_dsp_state() -> Result {
        let adjacent = Processor::new(Box::new(Counter(0)), 48000, 256);
        let chain = || FxChain::new(vec![Prepared::slot(Arc::clone(&adjacent))], 48000, 256);
        let (mut control, mut audio) = astral_engine::ChainControl::new(chain()?);
        let mut l = [0.; 256];
        audio.process(&mut l, &mut [0.; 256])?;
        assert_eq!(l, [1.; 256]);
        control.publisher().publish(Arc::new(chain()?))?;
        control.flush();
        audio.process(&mut l, &mut [0.; 256])?;
        assert_eq!(l, [2.; 256]);
        assert!(control.collect_retired().is_some());
        Ok(())
    }
}
