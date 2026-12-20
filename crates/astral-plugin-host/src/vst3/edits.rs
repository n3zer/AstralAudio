use super::{Result, Vst3Error, check};
use ::vst3::{
    Class, ComPtr, ComWrapper,
    Steinberg::{Vst::*, *},
};
use std::{
    ptr,
    sync::atomic::{AtomicU32, AtomicU64, Ordering},
};

const EMPTY: u64 = u64::MAX;
pub(super) struct Edits(Vec<(u32, AtomicU64)>);
impl Edits {
    pub fn new(params: &[crate::Parameter]) -> Self {
        Self(
            params
                .iter()
                .map(|p| (p.id, AtomicU64::new(EMPTY)))
                .collect(),
        )
    }
    pub fn record(&self, id: u32, value: f64) -> tresult {
        let Some((_, slot)) = self.0.iter().find(|(key, _)| *key == id) else {
            return kInvalidArgument;
        };
        // Each atomic is a complete normalized value. Intermediate UI gestures
        // coalesce while the synchronous editor owns the idle processor.
        slot.store(value.to_bits(), Ordering::Relaxed);
        kResultOk
    }
    pub fn queues(&self) -> ComWrapper<Changes> {
        ComWrapper::new(Changes {
            points: self
                .0
                .iter()
                .map(|_| ComWrapper::new(Point(AtomicU32::new(0), AtomicU64::new(0))))
                .collect(),
            count: AtomicU32::new(0),
        })
    }
    pub fn flush(
        &self,
        processor: &ComPtr<IAudioProcessor>,
        changes: &ComWrapper<Changes>,
    ) -> Result<()> {
        // All COM objects were allocated before opening the editor. Only the
        // control thread fills and synchronously hands these queues to the plugin.
        let mut count = 0;
        let mut points = changes.points.iter();
        for (id, slot) in &self.0 {
            let bits = slot.swap(EMPTY, Ordering::Relaxed);
            if bits == EMPTY {
                continue;
            }
            let point = points.next().ok_or(Vst3Error::Missing)?;
            point.0.store(*id, Ordering::Relaxed);
            point.1.store(bits, Ordering::Relaxed);
            count += 1;
        }
        changes.count.store(count, Ordering::Release);
        if count == 0 {
            return Ok(());
        }
        let input = changes
            .as_com_ref::<IParameterChanges>()
            .ok_or(Vst3Error::Missing)?;
        // VST3 parameter-only flush. No audio buses, samples or transport.
        let mut data = ProcessData {
            processMode: super::MODE,
            symbolicSampleSize: super::SAMPLE,
            inputParameterChanges: input.as_ptr(),
            ..unsafe { std::mem::zeroed() }
        };
        check(unsafe { processor.process(&mut data) }, "parameter flush")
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
