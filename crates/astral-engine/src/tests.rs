use super::*;

struct Affine(f32, f32);
impl AudioPlugin for Affine {
    fn prepare(&mut self, _: u32, _: usize) {}
    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        for sample in left.iter_mut().chain(right) {
            *sample = *sample * self.0 + self.1;
        }
    }
    fn latency_samples(&self) -> usize {
        0
    }
    fn reset(&mut self) {}
}

fn gain(value: f32) -> Result<FxChain, ChainError> {
    FxChain::new(vec![FxSlot::new(Affine(value, 0.))], 48000, 4)
}

#[test]
fn order_changes_output() -> Result<(), ChainError> {
    let mut chain = FxChain::new(
        vec![FxSlot::new(Affine(2., 0.)), FxSlot::new(Affine(1., 1.))],
        48000,
        4,
    )?;
    let mut l = [1.];
    chain.process(&mut l, &mut [-1.])?;
    assert_eq!(l, [3.]);
    chain.swap_slots(0, 1);
    l = [1.];
    chain.process(&mut l, &mut [-1.])?;
    assert_eq!(l, [4.]);
    Ok(())
}

#[test]
fn bypass_is_live() -> Result<(), ChainError> {
    let chain = gain(-1.)?;
    let controls = Arc::clone(&chain.slots[0].controls);
    let (_ui, mut audio) = ChainControl::new(chain);
    let mut l = [1.];
    let mut r = [-0.5];
    controls.set_bypass(true);
    audio.process(&mut l, &mut r)?;
    assert_eq!((l, r), ([1.], [-0.5]));
    controls.set_bypass(false);
    audio.process(&mut l, &mut r)?;
    assert_eq!((l, r), ([-1.], [0.5]));
    Ok(())
}

#[test]
fn mix_uses_each_slots_input() -> Result<(), ChainError> {
    let mut chain = FxChain::new(
        vec![FxSlot::new(Affine(2., 0.)), FxSlot::new(Affine(-1., 0.))],
        48000,
        4,
    )?;
    for slot in &chain.slots {
        slot.controls.set_wet_dry(0.25);
    }
    let mut l = [1., -0.5];
    let mut r = [-1., 0.25];
    chain.process(&mut l, &mut r)?;
    assert_eq!((l, r), ([0.625, -0.3125], [-0.625, 0.15625]));
    Ok(())
}

#[test]
fn backpressure_preserves_retired_chains() -> Result<(), ChainError> {
    let initial = gain(1.)?;
    let controls = Arc::downgrade(&initial.slots[0].controls);
    let (mut ui, mut audio) = ChainControl::new(initial);
    ui.publisher().publish(Arc::new(gain(2.)?))?;
    ui.flush();
    ui.publisher().publish(Arc::new(gain(3.)?))?;
    let mut l = [1.];
    audio.process(&mut l, &mut [0.])?;
    assert_eq!(l, [2.]);
    ui.flush();
    // The next edit is queued but there is no room to return the current chain.
    audio.process(&mut l, &mut [0.])?;
    assert_eq!(l, [4.]);
    let old = ui.collect_retired();
    assert!(old.is_some());
    assert!(controls.upgrade().is_some());
    drop(old);
    assert!(controls.upgrade().is_none());
    audio.process(&mut l, &mut [0.])?;
    assert_eq!(l, [12.]);
    assert!(ui.collect_retired().is_some());
    Ok(())
}

#[test]
fn invalid_inputs_are_rejected() -> Result<(), ChainError> {
    let mut chain = gain(2.)?;
    assert_eq!(
        chain.process(&mut [0.; 5], &mut [0.; 5]),
        Err(ChainError::InvalidBlock)
    );
    assert_eq!(
        chain.process(&mut [1.], &mut []),
        Err(ChainError::InvalidBlock)
    );
    let (ui, _audio) = ChainControl::new(chain);
    let next = Arc::new(gain(1.)?);
    assert_eq!(
        ui.publisher().publish(Arc::clone(&next)),
        Err(ChainError::Shared)
    );
    assert_eq!(
        ui.publisher()
            .publish(Arc::new(FxChain::new(vec![], 44100, 4)?)),
        Err(ChainError::Incompatible)
    );
    Ok(())
}

#[test]
fn retained_slot_pumps_when_dry_and_resumes_after_stream_stop() -> Result<(), ChainError> {
    struct Counter(u32);
    impl AudioPlugin for Counter {
        fn prepare(&mut self, _: u32, _: usize) {}
        fn latency_samples(&self) -> usize {
            0
        }
        fn reset(&mut self) {}
        fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
            self.0 += 1;
            l.fill(self.0 as f32);
            r.fill(self.0 as f32);
        }
    }
    let slot = FxSlot::new(Counter(0));
    let controls = Arc::clone(&slot.controls);
    controls.set_keep_active(true);
    controls.set_bypass(true);
    let mut chain = FxChain::new(vec![slot], 48000, 4)?;
    let mut l = [0.25; 4];
    let mut r = [-0.5; 4];
    chain.process(&mut l, &mut r)?;
    assert_eq!((l, r), ([0.25; 4], [-0.5; 4]));
    drop(chain);
    let slot = controls.resume().ok_or(ChainError::Shared)?;
    controls.set_bypass(false);
    let mut chain = FxChain::new(vec![slot], 48000, 4)?;
    controls.set_keep_active(false);
    chain.process(&mut l, &mut r)?;
    assert_eq!((l, r), ([2.; 4], [2.; 4]));
    drop(chain);
    assert!(controls.resume().is_none());
    Ok(())
}
