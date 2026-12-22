//! Single-flight stereo transport. Each mapping is used for one attachment.
use std::{
    cell::UnsafeCell,
    io,
    mem::size_of,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle},
    ptr::{self, NonNull},
    sync::atomic::{AtomicU32, AtomicU64, Ordering::*},
};

const MAGIC: u32 = u32::from_le_bytes(*b"AVST");
const VERSION: u32 = 3;
const CAP: u32 = 256;
// Stay responsive for back-to-back blocks before parking on the named event.
const WORKER_SPIN_BUDGET: Duration = Duration::from_micros(250);
const WORKER_EVENT_WAIT_MS: u32 = 100;
#[repr(u32)]
#[derive(Clone, Copy)]
enum State {
    Ready,
    Processing,
    Bypassed,
    Faulted,
    ShuttingDown,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParamChange {
    pub id: u32,
    pub value: f64,
}

#[repr(C)]
struct Ring {
    head: AtomicU32,
    tail: AtomicU32,
    slots: [UnsafeCell<ParamChange>; CAP as usize],
}
impl Ring {
    fn push(&self, edit: ParamChange) -> bool {
        let head = self.head.load(Relaxed);
        if head.wrapping_sub(self.tail.load(Acquire)) >= CAP {
            return false;
        }
        // Only the producer writes free slots. Publish after the whole point is visible.
        unsafe {
            self.slots[(head % CAP) as usize].get().write(edit);
        }
        self.head.store(head.wrapping_add(1), Release);
        true
    }
    fn pop(&self) -> Option<ParamChange> {
        let tail = self.tail.load(Relaxed);
        if self.head.load(Acquire) == tail {
            return None;
        }
        // The producer cannot reuse this slot until the consumer releases it.
        let edit = unsafe { self.slots[(tail % CAP) as usize].get().read() };
        self.tail.store(tail.wrapping_add(1), Release);
        Some(edit)
    }
}

#[repr(C)]
struct Header {
    magic: u32,
    version: u32,
    sample_rate: f64,
    max_channels: u32,
    max_block_size: u32,
    num_frames: AtomicU32,
    sidechain_present: AtomicU32,
    request_seq: AtomicU64,
    completed_seq: AtomicU64,
    worker_state: AtomicU32,
    claimed: AtomicU32,
    polling: AtomicBool,
    edits: Ring,
}
impl Header {
    fn valid(&self, rate: u32, max: u32) -> bool {
        self.magic == MAGIC
            && self.version == VERSION
            && self.sample_rate == rate as f64
            && self.max_channels == 2
            && self.max_block_size == max
    }
}

// Keep the platform ABI local to this crate. All handles are non-inheritable.
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateFileMappingW(
        file: RawHandle,
        attrs: RawHandle,
        protect: u32,
        high: u32,
        low: u32,
        name: *const u16,
    ) -> RawHandle;
    fn OpenFileMappingW(access: u32, inherit: i32, name: *const u16) -> RawHandle;
    fn MapViewOfFile(mapping: RawHandle, access: u32, high: u32, low: u32, len: usize)
    -> RawHandle;
    fn UnmapViewOfFile(view: RawHandle) -> i32;
    fn CreateEventW(attrs: RawHandle, manual: i32, initial: i32, name: *const u16) -> RawHandle;
    fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> RawHandle;
    fn SetEvent(event: RawHandle) -> i32;
    fn WaitForSingleObject(event: RawHandle, ms: u32) -> u32;
    fn GetLastError() -> u32;
}
fn wide(name: &str) -> io::Result<Vec<u16>> {
    if !name.starts_with("Local\\") || name.contains('\0') {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok(name.encode_utf16().chain([0]).collect())
}
// SAFETY: raw is the fresh return value of a named kernel object API.
unsafe fn owned(raw: RawHandle, create: bool) -> io::Result<OwnedHandle> {
    if raw.is_null() {
        return Err(io::Error::last_os_error());
    }
    let exists = create && unsafe { GetLastError() } == 183;
    let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
    if exists {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    Ok(handle)
}
struct Event(OwnedHandle);
impl Event {
    fn new(name: &str, create: bool) -> io::Result<Self> {
        let name = wide(name)?;
        unsafe {
            let raw = if create {
                CreateEventW(ptr::null_mut(), 0, 0, name.as_ptr())
            } else {
                OpenEventW(0x100002, 0, name.as_ptr())
            }; // SYNCHRONIZE | EVENT_MODIFY_STATE
            owned(raw, create).map(Self)
        }
    }
    fn signal(&self) -> bool {
        unsafe { SetEvent(self.0.as_raw_handle()) != 0 }
    }
    fn wait(&self, ms: u32) -> u32 {
        unsafe { WaitForSingleObject(self.0.as_raw_handle(), ms) }
    }
}
struct View {
    base: NonNull<Header>,
    _mapping: OwnedHandle,
    ready: Arc<Event>,
    done: Event,
    stride: usize,
}
// A view has a single local owner and no thread-affine resources.
unsafe impl Send for View {}
impl Drop for View {
    fn drop(&mut self) {
        unsafe {
            UnmapViewOfFile(self.base.as_ptr().cast());
        }
    }
}
impl View {
    fn new(names: [&str; 3], rate: u32, max: u32, create: bool) -> io::Result<Self> {
        if rate == 0 || !(1..=1 << 20).contains(&max) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let size = size_of::<Header>() + 6 * max as usize * size_of::<f32>();
        let name = wide(names[0])?;
        let ready = Arc::new(Event::new(names[1], create)?);
        let done = Event::new(names[2], create)?;
        const WRITE: u32 = 2;
        unsafe {
            let raw = if create {
                CreateFileMappingW(
                    (-1isize) as RawHandle,
                    ptr::null_mut(),
                    4,
                    0,
                    size as u32,
                    name.as_ptr(),
                )
            } else {
                OpenFileMappingW(WRITE, 0, name.as_ptr())
            };
            let mapping = owned(raw, create)?;
            // Map the entire expected length before reading any peer-supplied data.
            let base = NonNull::<Header>::new(
                MapViewOfFile(mapping.as_raw_handle(), WRITE, 0, 0, size).cast(),
            )
            .ok_or_else(io::Error::last_os_error)?;
            let view = Self {
                base,
                _mapping: mapping,
                ready,
                done,
                stride: max as usize,
            };
            if create {
                // Zero initializes the counters, empty ring and Ready state, and touches each page.
                ptr::write_bytes(base.as_ptr().cast::<u8>(), 0, size);
                let h = &mut *base.as_ptr();
                h.magic = MAGIC;
                h.version = VERSION;
                h.sample_rate = rate as f64;
                h.max_channels = 2;
                h.max_block_size = max;
            } else if !view.header().valid(rate, max) {
                return Err(io::ErrorKind::InvalidData.into());
            }
            Ok(view)
        }
    }
    fn header(&self) -> &Header {
        unsafe { self.base.as_ref() }
    }
    fn samples(&self) -> *mut f32 {
        unsafe { self.base.as_ptr().add(1).cast() }
    }
}

use crate::protocol::Request;
use std::{
    sync::{Arc, atomic::AtomicBool},
    thread,
};

pub enum Render {
    Processed,
    Busy,
    Failed,
}

pub struct Worker {
    stop: Arc<AtomicBool>,
    wake: Arc<Event>,
    thread: Option<thread::JoinHandle<View>>,
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.stop.store(true, Release);
        self.wake.signal();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
impl Worker {
    pub fn attach(
        request: &Request,
        rate: u32,
        limit: usize,
        mut render: impl FnMut(&mut [f32], &mut [f32], &mut dyn Iterator<Item = ParamChange>) -> Render
        + Send
        + 'static,
    ) -> io::Result<Self> {
        Self::attach_with_sidechain(request, rate, limit, move |left, right, _, edits| {
            render(left, right, edits)
        })
    }

    pub fn attach_with_sidechain(
        request: &Request,
        rate: u32,
        limit: usize,
        mut render: impl FnMut(
            &mut [f32],
            &mut [f32],
            Option<(&[f32], &[f32])>,
            &mut dyn Iterator<Item = ParamChange>,
        ) -> Render
        + Send
        + 'static,
    ) -> io::Result<Self> {
        let Request::AttachAudio {
            shm_name,
            work_ready_event,
            work_done_event,
            max_block_size,
            channels: 2,
        } = request
        else {
            return Err(io::ErrorKind::InvalidInput.into());
        };
        if *max_block_size as usize > limit {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let view = View::new(
            [shm_name, work_ready_event, work_done_event],
            rate,
            *max_block_size,
            false,
        )?;
        // A second consumer would violate the ring and audio-plane ownership rules.
        if view.header().claimed.swap(1, AcqRel) != 0 {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        let stop = Arc::new(AtomicBool::new(false));
        let quitting = Arc::clone(&stop);
        let wake = Arc::clone(&view.ready);
        let thread = thread::Builder::new()
            .name("vst-audio".into())
            .spawn(move || {
                let h = view.header();
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let mut spin_until: Option<Instant> = None;
                    while !quitting.load(Acquire) {
                        // Acquire pairs with the parent publishing all input planes.
                        let mut seq = h.request_seq.load(Acquire);
                        if seq == h.completed_seq.load(Relaxed) {
                            // Spin briefly only after processing a block so idle workers sleep.
                            if let Some(deadline) = spin_until {
                                if Instant::now() < deadline {
                                    std::hint::spin_loop();
                                    continue;
                                }
                                spin_until = None;
                            }
                            if h.polling.load(Acquire) {
                                thread::sleep(Duration::from_millis(1));
                                continue;
                            }
                            match view.ready.wait(WORKER_EVENT_WAIT_MS) {
                                0 | 258 => continue, // WAIT_OBJECT_0 | WAIT_TIMEOUT
                                _ => return State::Faulted,
                            }
                        }
                        seq = h.request_seq.load(Acquire);
                        if seq == h.completed_seq.load(Relaxed) {
                            continue;
                        }
                        let polling = h.polling.load(Acquire);
                        h.worker_state.store(State::Processing as u32, Release);
                        let n = (h.num_frames.load(Relaxed) as usize).min(view.stride);
                        let sc_present = h.sidechain_present.load(Relaxed) != 0;
                        let (left, right, sidechain) = unsafe {
                            let input = view.samples();
                            let output = input.add(2 * view.stride);
                            ptr::copy_nonoverlapping(input, output, n);
                            ptr::copy_nonoverlapping(
                                input.add(view.stride),
                                output.add(view.stride),
                                n,
                            );
                            let key = sc_present.then(|| {
                                let sc = input.add(4 * view.stride);
                                (
                                    std::slice::from_raw_parts(sc, n),
                                    std::slice::from_raw_parts(sc.add(view.stride), n),
                                )
                            });
                            (
                                std::slice::from_raw_parts_mut(output, n),
                                std::slice::from_raw_parts_mut(output.add(view.stride), n),
                                key,
                            )
                        };
                        // Bound work even if edits arrive continuously.
                        let mut edits = std::iter::from_fn(|| h.edits.pop()).take(CAP as usize);
                        let state = match render(left, right, sidechain, &mut edits) {
                            Render::Failed => return State::Faulted,
                            Render::Busy => State::Bypassed,
                            Render::Processed => State::Ready,
                        };
                        h.worker_state.store(state as u32, Release);
                        h.completed_seq.store(seq, Release);
                        if !polling && !view.done.signal() {
                            return State::Faulted;
                        }
                        spin_until = Some(Instant::now() + WORKER_SPIN_BUDGET);
                    }
                    State::ShuttingDown
                }));
                let state = result.unwrap_or(State::Faulted);
                h.worker_state.store(state as u32, Release);
                view.done.signal();
                view
            })?;
        Ok(Self {
            stop,
            wake,
            thread: Some(thread),
        })
    }
}

use std::time::{Duration, Instant};
// The control side observes only atomic header fields. The producer retains
// exclusive access to the sample planes and the parameter ring writer.
unsafe impl Sync for View {}
pub(crate) struct Probe(Arc<View>);
impl Probe {
    pub fn faulted(&self) -> bool {
        self.0.header().worker_state.load(Acquire) >= State::Faulted as u32
    }
    pub fn pending(&self) -> Option<u64> {
        let h = self.0.header();
        let seq = h.request_seq.load(Acquire);
        (seq != h.completed_seq.load(Acquire)).then_some(seq)
    }
}
pub struct AudioClient {
    view: Arc<View>,
    rate: u32,
    pending: bool,
    bypasses: u64,
}
impl AudioClient {
    pub(crate) fn probe(&self) -> Probe {
        Probe(Arc::clone(&self.view))
    }
    /// Select counter-only handoff before the worker opens the mapping.
    pub fn create_polling(rate: u32, max: u32) -> io::Result<(Self, Request)> {
        let pair = Self::create(rate, max)?;
        pair.0.view.header().polling.store(true, Release);
        Ok(pair)
    }

    /// Send the returned request on the control pipe before processing.
    pub fn create(rate: u32, max: u32) -> io::Result<(Self, Request)> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let shm_name = format!(
            r"Local\AstralVstShm_{}_{}",
            std::process::id(),
            NEXT.fetch_add(1, Relaxed)
        );
        let work_ready_event = format!("{shm_name}_ready");
        let work_done_event = format!("{shm_name}_done");
        let view = View::new(
            [&shm_name, &work_ready_event, &work_done_event],
            rate,
            max,
            true,
        )?;
        Ok((
            Self {
                view: Arc::new(view),
                rate,
                pending: false,
                bypasses: 0,
            },
            Request::AttachAudio {
                shm_name,
                work_ready_event,
                work_done_event,
                max_block_size: max,
                channels: 2,
            },
        ))
    }
    pub fn push_param(&mut self, edit: ParamChange) -> bool {
        (0.0..=1.0).contains(&edit.value) && self.view.header().edits.push(edit)
    }
    pub fn bypass_count(&self) -> u64 {
        self.bypasses
    }

    /// Returns true only for a timely matching completion. Short buffers
    /// receive as much dry audio as fits.
    pub fn process_block(
        &mut self,
        inputs: [&[f32]; 2],
        outputs: [&mut [f32]; 2],
        num_frames: usize,
        timeout: Duration,
    ) -> bool {
        self.process_block_with_sidechain(inputs, outputs, None, num_frames, timeout)
    }

    pub fn process_block_with_sidechain(
        &mut self,
        inputs: [&[f32]; 2],
        mut outputs: [&mut [f32]; 2],
        sidechain: Option<(&[f32], &[f32])>,
        num_frames: usize,
        timeout: Duration,
    ) -> bool {
        if num_frames > 0
            && num_frames <= self.view.stride
            && inputs.iter().all(|s| s.len() >= num_frames)
            && outputs.iter().all(|s| s.len() >= num_frames)
            && sidechain.is_none_or(|(l, r)| l.len() >= num_frames && r.len() >= num_frames)
            && self.transfer(inputs, &mut outputs, sidechain, num_frames, timeout)
        {
            return true;
        }
        for (src, dst) in inputs.into_iter().zip(outputs) {
            let n = num_frames.min(src.len()).min(dst.len());
            dst[..n].copy_from_slice(&src[..n]);
        }
        self.bypasses = self.bypasses.saturating_add(1);
        false
    }
    fn transfer(
        &mut self,
        inputs: [&[f32]; 2],
        outputs: &mut [&mut [f32]; 2],
        sidechain: Option<(&[f32], &[f32])>,
        n: usize,
        timeout: Duration,
    ) -> bool {
        let v = &self.view;
        let h = v.header();
        if h.worker_state.load(Acquire) >= State::Faulted as u32 {
            return false;
        }
        let previous = h.request_seq.load(Relaxed);
        // After a timeout consume the old event before publishing anything new.
        // Even a completed counter can precede its SetEvent by a context switch.
        let polling = h.polling.load(Acquire);
        if !polling && self.pending && v.done.wait(0) != 0 {
            return false;
        }
        if h.completed_seq.load(Acquire) != previous {
            return false;
        }
        // Leave 25% of the block for the rest of the audio graph.
        let budget = timeout.min(Duration::from_nanos(
            n as u64 * 750_000_000 / self.rate as u64,
        ));
        let start = Instant::now();
        for (i, src) in inputs.iter().enumerate() {
            unsafe {
                ptr::copy_nonoverlapping(src.as_ptr(), v.samples().add(i * v.stride), n);
            }
        }
        if let Some((sc_l, sc_r)) = sidechain {
            unsafe {
                ptr::copy_nonoverlapping(sc_l.as_ptr(), v.samples().add(4 * v.stride), n);
                ptr::copy_nonoverlapping(sc_r.as_ptr(), v.samples().add(5 * v.stride), n);
            }
            h.sidechain_present.store(1, Relaxed);
        } else {
            h.sidechain_present.store(0, Relaxed);
        }
        let seq = previous.wrapping_add(1);
        h.num_frames.store(n as u32, Relaxed);
        h.request_seq.store(seq, Release);
        self.pending = true;
        if !polling && !v.ready.signal() {
            return false;
        }
        // A millisecond Win32 wait can round up to a whole scheduler tick.
        // Poll the auto-reset event without changing global timer resolution.
        if polling {
            // Completion releases the output planes and returns both inputs.
            while h.completed_seq.load(Acquire) != seq {
                if start.elapsed() >= budget {
                    return false;
                }
                std::hint::spin_loop();
            }
        } else {
            loop {
                match v.done.wait(0) {
                    0 => break,
                    258 if start.elapsed() < budget => std::hint::spin_loop(),
                    _ => return false,
                }
            }
        }
        self.pending = false;
        if h.completed_seq.load(Acquire) != seq
            || start.elapsed() > budget
            || h.worker_state.load(Acquire) != State::Ready as u32
        {
            return false;
        }
        for (i, dst) in outputs.iter_mut().enumerate() {
            unsafe {
                ptr::copy_nonoverlapping(v.samples().add((2 + i) * v.stride), dst.as_mut_ptr(), n);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validate_header() -> io::Result<()> {
        let (mut client, _) = AudioClient::create(48000, 256)?;
        let h = unsafe {
            Arc::get_mut(&mut client.view)
                .ok_or(io::ErrorKind::InvalidData)?
                .base
                .as_mut()
        };
        assert!(h.valid(48000, 256));
        h.version += 1;
        assert!(!h.valid(48000, 256));
        h.version = VERSION;
        h.magic = 0;
        assert!(!h.valid(48000, 256));
        Ok(())
    }
    #[test]
    fn fifo_wrap() -> io::Result<()> {
        let (client, _) = AudioClient::create(48000, 256)?;
        let ring = &client.view.header().edits;
        ring.head.store(u32::MAX - 3, Relaxed);
        ring.tail.store(u32::MAX - 3, Relaxed);
        let edit = |id| ParamChange {
            id,
            value: id as f64 / 256.,
        };
        for _ in 0..2 {
            assert_eq!(ring.pop(), None);
            for i in 0..CAP {
                assert!(ring.push(edit(i)));
            }
            assert!(!ring.push(edit(0)));
            for i in 0..CAP {
                assert_eq!(ring.pop(), Some(edit(i)));
            }
            assert_eq!(ring.pop(), None);
        }
        Ok(())
    }
    #[test]
    fn attach_bounds_and_fault() -> io::Result<()> {
        let (mut client, request) = AudioClient::create(48000, 256)?;
        let attach = |rate, limit| Worker::attach(&request, rate, limit, |_, _, _| Render::Failed);
        assert!(attach(44100, 256).is_err());
        assert!(attach(48000, 128).is_err());
        let worker = attach(48000, 256)?;
        assert!(attach(48000, 256).is_err());
        let mut l = [0.; 256];
        let mut r = [0.; 256];
        let mut process = |client: &mut AudioClient| {
            client.process_block(
                [&[1.; 256], &[-1.; 256]],
                [&mut l, &mut r],
                256,
                Duration::from_millis(4),
            )
        };
        assert!(!process(&mut client));
        let deadline = Instant::now() + Duration::from_secs(1);
        while client.view.header().worker_state.load(Acquire) != State::Faulted as u32 {
            assert!(Instant::now() < deadline);
            thread::yield_now();
        }
        assert!(!process(&mut client));
        assert_eq!(client.view.header().request_seq.load(Relaxed), 1);
        assert_eq!(client.bypass_count(), 2);
        assert_eq!((l, r), ([1.; 256], [-1.; 256]));
        drop(worker);
        Ok(())
    }
    #[test]
    fn sidechain_crosses_shm_and_none_stays_silent() -> io::Result<()> {
        let (mut client, request) = AudioClient::create(48000, 256)?;
        let worker = Worker::attach_with_sidechain(&request, 48000, 256, |left, right, key, _| {
            if let Some((kl, kr)) = key {
                left.copy_from_slice(kl);
                right.copy_from_slice(kr);
            } else {
                left.fill(0.);
                right.fill(0.);
            }
            Render::Processed
        })?;
        let (mut l, mut r) = ([0.; 256], [0.; 256]);
        let key_l: [f32; 256] = std::array::from_fn(|i| (i as f32 / 256.0) - 0.5);
        let key_r: [f32; 256] = std::array::from_fn(|i| 0.5 - (i as f32 / 256.0));
        assert!(client.process_block_with_sidechain(
            [&[1.; 256], &[-1.; 256]],
            [&mut l, &mut r],
            Some((&key_l, &key_r)),
            256,
            Duration::from_millis(4),
        ));
        assert_eq!((l, r), (key_l, key_r));

        // Unset key must clear sidechain_present so stale samples cannot leak.
        assert!(client.process_block_with_sidechain(
            [&[1.; 256], &[-1.; 256]],
            [&mut l, &mut r],
            None,
            256,
            Duration::from_millis(4),
        ));
        assert_eq!((l, r), ([0.; 256], [0.; 256]));

        // Short sidechain slice bypasses dry immediately.
        assert!(!client.process_block_with_sidechain(
            [&[0.2; 256], &[-0.3; 256]],
            [&mut l, &mut r],
            Some((&[0.; 128], &[0.; 256])),
            256,
            Duration::from_millis(4),
        ));
        assert_eq!((l, r), ([0.2; 256], [-0.3; 256]));
        assert_eq!(client.bypass_count(), 1);
        drop(worker);
        Ok(())
    }

    #[test]
    fn hybrid_worker_drops_immediately_while_idle() -> io::Result<()> {
        let (_client, request) = AudioClient::create(48000, 256)?;
        let calls = Arc::new(AtomicU32::new(0));
        let count = Arc::clone(&calls);
        let worker = Worker::attach(&request, 48000, 256, move |_, _, _| {
            count.fetch_add(1, Relaxed);
            Render::Processed
        })?;
        // Wait past the initial idle interval so the worker is parked in WaitForSingleObject.
        thread::sleep(Duration::from_millis(120));
        let start = Instant::now();
        drop(worker);
        let elapsed = start.elapsed();
        assert_eq!(calls.load(Relaxed), 0);
        assert!(
            elapsed < Duration::from_millis(40),
            "idle drop took {elapsed:?}"
        );
        Ok(())
    }

    #[test]
    fn stale_signal_bypasses() -> io::Result<()> {
        let (mut client, _) = AudioClient::create(48000, 256)?;
        assert!(client.view.done.signal());
        let mut l = [0.; 256];
        let mut r = [0.; 256];
        assert!(!client.process_block(
            [&[1.; 256], &[-1.; 256]],
            [&mut l, &mut r],
            256,
            Duration::from_millis(4)
        ));
        assert_eq!((l, r), ([1.; 256], [-1.; 256]));
        assert_eq!(client.bypass_count(), 1);
        Ok(())
    }
}
