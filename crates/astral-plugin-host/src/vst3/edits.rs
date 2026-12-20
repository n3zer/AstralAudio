use super::{Result, Vst3Error, instance::signed};
use ::vst3::{
    Class, ComPtr, ComWrapper,
    Steinberg::{Vst::*, *},
};
use std::{
    ptr,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
    },
};

const EMPTY: u64 = u64::MAX;
pub(super) struct Edits {
    slots: Vec<(u32, AtomicU64)>,
    playback: OnceLock<Arc<Edits>>,
    dirty: AtomicBool,
    refresh_requested: AtomicBool,
}
impl Edits {
    pub fn new(params: &[crate::Parameter]) -> Self {
        Self {
            slots: params
                .iter()
                .map(|p| (p.id, AtomicU64::new(EMPTY)))
                .collect(),
            playback: Default::default(),
            dirty: AtomicBool::new(false),
            refresh_requested: AtomicBool::new(false),
        }
    }
    pub fn connect(&self, playback: Arc<Edits>) -> Result<()> {
        self.playback
            .set(playback)
            .map_err(|_| Vst3Error::Call("already connected"))
    }
    fn publish(&self, id: u32, value: f64) {
        // Release publishes the complete point to the next block. Repeated
        // edits coalesce per ID, so one busy knob cannot starve another.
        self.dirty.store(true, Ordering::Release);
        if let Some(target) = self.playback.get() {
            target.record(id, value);
        }
    }
    pub fn record(&self, id: u32, value: f64) -> tresult {
        if !(0.0..=1.0).contains(&value) {
            return kInvalidArgument;
        }
        let Some((_, slot)) = self.slots.iter().find(|(key, _)| *key == id) else {
            return kInvalidArgument;
        };
        // Each atomic is a complete normalized value. Intermediate UI gestures
        // coalesce while the synchronous editor owns the idle processor.
        slot.store(value.to_bits(), Ordering::Relaxed);
        self.publish(id, value);
        kResultOk
    }
    pub fn queues(&self) -> ComWrapper<Changes> {
        ComWrapper::new(Changes {
            points: self
                .slots
                .iter()
                .map(|_| ComWrapper::new(Point(AtomicU32::new(0), AtomicU64::new(0))))
                .collect(),
            count: AtomicU32::new(0),
        })
    }
    pub fn restart(&self, flags: i32) -> tresult {
        if flags & signed(RestartFlags_::kParamValuesChanged) == 0 {
            return kNotImplemented;
        }
        // Defer controller calls until outside the potentially reentrant callback.
        self.refresh_requested.store(true, Ordering::Relaxed);
        kResultOk
    }
    pub fn refresh(&self, controller: &ComPtr<IEditController>) {
        if !self.refresh_requested.swap(false, Ordering::Relaxed) {
            return;
        }
        unsafe {
            for index in 0..controller.getParameterCount() {
                let mut info: ParameterInfo = std::mem::zeroed();
                if controller.getParameterInfo(index, &mut info) == kResultOk
                    && info.flags & signed(ParameterInfo_::ParameterFlags_::kIsReadOnly) == 0
                {
                    let value = controller.getParamNormalized(info.id);
                    if (0.0..=1.0).contains(&value)
                        && let Some((_, slot)) = self.slots.iter().find(|(id, _)| *id == info.id)
                    {
                        // A pending performEdit takes precedence over a bulk refresh.
                        if slot
                            .compare_exchange(
                                EMPTY,
                                value.to_bits(),
                                Ordering::Relaxed,
                                Ordering::Relaxed,
                            )
                            .is_ok()
                        {
                            self.publish(info.id, value);
                        }
                    }
                }
            }
        }
    }
    pub fn render(
        &self,
        changes: &ComWrapper<Changes>,
        buffers: &mut super::Buffers,
        left: &mut [f32],
        right: &mut [f32],
        process: impl FnOnce(&mut ProcessData) -> bool,
    ) -> Result<()> {
        let mut count = 0;
        let mut points = changes.points.iter();
        if self.dirty.swap(false, Ordering::Acquire) {
            for (id, slot) in &self.slots {
                if slot.load(Ordering::Relaxed) == EMPTY {
                    continue;
                }
                let bits = slot.swap(EMPTY, Ordering::Relaxed);
                if bits == EMPTY {
                    continue;
                }
                let point = points.next().ok_or(Vst3Error::Missing)?;
                point.0.store(*id, Ordering::Relaxed);
                point.1.store(bits, Ordering::Relaxed);
                count += 1;
            }
        }
        changes.count.store(count, Ordering::Release);
        let input = changes
            .as_com_ref::<IParameterChanges>()
            .ok_or(Vst3Error::Missing)?;
        if buffers.render(left, right, |data| {
            data.inputParameterChanges = input.as_ptr();
            process(data)
        }) {
            Ok(())
        } else {
            Err(Vst3Error::Call("process"))
        }
    }
}
struct Point(AtomicU32, AtomicU64);
impl Class for Point {
    type Interfaces = (IParamValueQueue,);
}
impl IParamValueQueueTrait for Point {
    unsafe fn getParameterId(&self) -> u32 {
        self.0.load(Ordering::Relaxed)
    }
    unsafe fn getPointCount(&self) -> i32 {
        1
    }
    unsafe fn getPoint(&self, index: i32, offset: *mut i32, value: *mut f64) -> tresult {
        if index != 0 || offset.is_null() || value.is_null() {
            return kInvalidArgument;
        }
        unsafe {
            offset.write(0);
            value.write(f64::from_bits(self.1.load(Ordering::Relaxed)));
        }
        kResultOk
    }
    unsafe fn addPoint(&self, _: i32, _: f64, _: *mut i32) -> tresult {
        kNotImplemented
    }
}
pub(super) struct Changes {
    points: Vec<ComWrapper<Point>>,
    count: AtomicU32,
}
impl Class for Changes {
    type Interfaces = (IParameterChanges,);
}
impl IParameterChangesTrait for Changes {
    unsafe fn getParameterCount(&self) -> i32 {
        self.count.load(Ordering::Acquire) as i32
    }
    unsafe fn getParameterData(&self, i: i32) -> *mut IParamValueQueue {
        if i as u32 >= self.count.load(Ordering::Acquire) {
            return ptr::null_mut();
        }
        self.points
            .get(i as usize)
            .and_then(|q| q.as_com_ref::<IParamValueQueue>())
            .map_or(ptr::null_mut(), |q| q.as_ptr())
    }
    unsafe fn addParameterData(&self, _: *const u32, _: *mut i32) -> *mut IParamValueQueue {
        ptr::null_mut()
    }
}
