//! Virtual audio driver and simulator. See driver/shared/astral_shm.h for the wire ABI.
//! Create, open and drop endpoints on a control thread. Move each endpoint to
//! one audio thread for both directions. Counts are stereo frames. An odd
//! trailing input sample is ignored, and unread output is always silenced.

use std::mem::{align_of, offset_of, size_of};
use std::sync::atomic::{
    AtomicU32,
    Ordering::{AcqRel, Acquire, Release},
};
use thiserror::Error;

pub mod v2;

pub const MAGIC: u32 = 0x41535452;
pub const ABI_VERSION: u32 = 1;
pub const SAMPLE_RATE: u32 = 48000;
pub const CHANNELS: usize = 2;
pub const CAPACITY: usize = 4096;
pub const SERVER: u32 = 1;
pub const CLIENT: u32 = 2;

#[repr(C, align(64))]
struct Counter(AtomicU32, [u8; 60]);

// Binary32 bits have the same representation as the C float slots. Atomic
// access also avoids data races if another view violates the SPSC protocol.
type Samples = [AtomicU32; CAPACITY * CHANNELS];

#[repr(C, align(64))]
struct AstralShm {
    magic: AtomicU32,
    abi_version: AtomicU32,
    sample_rate: AtomicU32,
    channels: AtomicU32,
    frame_capacity: AtomicU32,
    reserved: [u8; 44],
    render_write_pos: Counter,
    render_read_pos: Counter,
    capture_write_pos: Counter,
    capture_read_pos: Counter,
    heartbeat: Counter,
    active_flags: Counter,
    xrun_count: Counter,
    render_samples: Samples,
    capture_samples: Samples,
}

const _: () = {
    assert!(CAPACITY.is_power_of_two());
    assert!(size_of::<AtomicU32>() == 4 && align_of::<AtomicU32>() == 4);
    assert!(size_of::<Counter>() == 64 && align_of::<Counter>() == 64);
    assert!(offset_of!(Counter, 0) == 0 && offset_of!(Counter, 1) == 4);
    assert!(size_of::<Samples>() == 32768 && align_of::<AstralShm>() == 64);
    assert!(offset_of!(AstralShm, magic) == 0);
    assert!(offset_of!(AstralShm, abi_version) == 4);
    assert!(offset_of!(AstralShm, sample_rate) == 8);
    assert!(offset_of!(AstralShm, channels) == 12);
    assert!(offset_of!(AstralShm, frame_capacity) == 16);
    assert!(offset_of!(AstralShm, reserved) == 20);
    assert!(offset_of!(AstralShm, render_write_pos) == 64);
    assert!(offset_of!(AstralShm, render_read_pos) == 128);
    assert!(offset_of!(AstralShm, capture_write_pos) == 192);
    assert!(offset_of!(AstralShm, capture_read_pos) == 256);
    assert!(offset_of!(AstralShm, heartbeat) == 320);
    assert!(offset_of!(AstralShm, active_flags) == 384);
    assert!(offset_of!(AstralShm, xrun_count) == 448);
    assert!(offset_of!(AstralShm, render_samples) == 512);
    assert!(offset_of!(AstralShm, capture_samples) == 33280);
    assert!(size_of::<AstralShm>() == 66048);
};

#[derive(Debug, Error)]
pub enum ShmError {
    #[error("Windows named mappings are unavailable")]
    Unsupported,
    #[error("ERROR_FILE_NOT_FOUND: section missing, check that AstralAudioVad is running ({0})")]
    Missing(#[source] std::io::Error),
    #[error("ERROR_ACCESS_DENIED: check section permissions for this account ({0})")]
    AccessDenied(#[source] std::io::Error),
    #[error("shared mapping failed: {0}")]
    Mapping(#[from] std::io::Error),
    #[error("mapping exists or endpoint unavailable")]
    Busy,
    #[error("mapping is uninitialized or incompatible")]
    Incompatible,
}

struct Ring<'a> {
    write: &'a AtomicU32,
    read: &'a AtomicU32,
    samples: &'a Samples,
    xruns: &'a AtomicU32,
}

impl AstralShm {
    fn render(&self) -> Ring<'_> {
        Ring {
            write: &self.render_write_pos.0,
            read: &self.render_read_pos.0,
            samples: &self.render_samples,
            xruns: &self.xrun_count.0,
        }
    }

    fn capture(&self) -> Ring<'_> {
        Ring {
            write: &self.capture_write_pos.0,
            read: &self.capture_read_pos.0,
            samples: &self.capture_samples,
            xruns: &self.xrun_count.0,
        }
    }
}

impl Ring<'_> {
    fn slots(&self, pos: u32, frames: usize) -> impl Iterator<Item = &AtomicU32> {
        let start = (pos as usize & (CAPACITY - 1)) * CHANNELS;
        self.samples
            .iter()
            .skip(start)
            .chain(self.samples)
            .take(frames * CHANNELS)
    }

    fn push(&self, input: &[f32]) -> usize {
        let pos = self.write.load(Acquire);
        // Acquire the consumer's release before reusing any slot.
        let used = pos.wrapping_sub(self.read.load(Acquire)) as usize;
        let requested = input.len() / CHANNELS;
        let count = requested.min(CAPACITY.saturating_sub(used));
        if count < requested {
            self.xruns.fetch_add(1, AcqRel);
        }
        for (slot, sample) in self.slots(pos, count).zip(input) {
            slot.store(sample.to_bits(), Release);
        }
        self.write.store(pos.wrapping_add(count as u32), Release);
        count
    }

    fn pop(&self, output: &mut [f32]) -> usize {
        let pos = self.read.load(Acquire);
        // Acquire the entire published batch. Reject impossible distances.
        let used = self.write.load(Acquire).wrapping_sub(pos) as usize;
        let available = if used <= CAPACITY { used } else { 0 };
        let count = available.min(output.len() / CHANNELS);
        let mut dst = output.iter_mut();
        for (slot, sample) in self.slots(pos, count).zip(&mut dst) {
            *sample = f32::from_bits(slot.load(Acquire));
        }
        self.read.store(pos.wrapping_add(count as u32), Release);
        dst.into_slice().fill(0.0);
        count
    }
}

pub struct AstralShmServer(mapping::View<AstralShm>);
pub struct AstralShmClient(mapping::View<AstralShm>);

/// Independently sampled counters. The driver may advance between loads.
#[derive(Debug)]
pub struct ShmSnapshot {
    pub render_write_pos: u32,
    pub render_read_pos: u32,
    pub capture_write_pos: u32,
    pub capture_read_pos: u32,
    pub heartbeat: u32,
    pub active_flags: u32,
    pub xrun_count: u32,
}

/// Validate the fixed ABI v1 format without claiming the client or moving cursors.
#[cfg(windows)]
pub fn probe() -> Result<ShmSnapshot, ShmError> {
    let view = mapping::View::<AstralShm>::observe()?;
    let shm = view.shared();
    Ok(ShmSnapshot {
        render_write_pos: shm.render_write_pos.0.load(Acquire),
        render_read_pos: shm.render_read_pos.0.load(Acquire),
        capture_write_pos: shm.capture_write_pos.0.load(Acquire),
        capture_read_pos: shm.capture_read_pos.0.load(Acquire),
        heartbeat: shm.heartbeat.0.load(Acquire),
        active_flags: shm.active_flags.0.load(Acquire),
        xrun_count: shm.xrun_count.0.load(Acquire),
    })
}

#[cfg(not(windows))]
pub fn probe() -> Result<ShmSnapshot, ShmError> {
    Err(ShmError::Unsupported)
}

impl AstralShmServer {
    pub fn create() -> Result<Self, ShmError> {
        mapping::View::create().map(Self)
    }

    pub fn write_render_frames(&mut self, input: &[f32]) -> usize {
        let shm = self.0.shared();
        let count = shm.render().push(input);
        shm.heartbeat.0.fetch_add(1, AcqRel);
        count
    }

    pub fn read_capture_frames(&mut self, output: &mut [f32]) -> usize {
        let capture = self.0.shared().capture();
        let count = capture.pop(output);
        // Capture must supply a full device period, including any inserted silence.
        if count < output.len() / CHANNELS {
            capture.xruns.fetch_add(1, AcqRel);
        }
        count
    }
}

impl AstralShmClient {
    pub fn open() -> Result<Self, ShmError> {
        mapping::View::open().map(Self)
    }

    /// Polls available render frames and zero-fills the tail. A short poll is not an xrun.
    pub fn read_render_frames(&mut self, output: &mut [f32]) -> usize {
        self.0.shared().render().pop(output)
    }

    /// The sole producer can write at least this many frames until its next write.
    pub fn capture_free_frames(&self) -> usize {
        let ring = self.0.shared().capture();
        let used = ring
            .write
            .load(Acquire)
            .wrapping_sub(ring.read.load(Acquire));
        CAPACITY.saturating_sub(used as usize)
    }

    pub fn write_capture_frames(&mut self, input: &[f32]) -> usize {
        self.0.shared().capture().push(input)
    }
}

macro_rules! telemetry {
    ($endpoint:ty) => {
        impl $endpoint {
            pub fn xrun_count(&self) -> u32 {
                self.0.shared().xrun_count.0.load(Acquire)
            }
            pub fn heartbeat(&self) -> u32 {
                self.0.shared().heartbeat.0.load(Acquire)
            }
            pub fn active_flags(&self) -> u32 {
                self.0.shared().active_flags.0.load(Acquire)
            }
        }
    };
}
telemetry!(AstralShmServer);
telemetry!(AstralShmClient);

#[cfg(not(windows))]
mod mapping {
    use super::*;

    pub struct View<T>(std::convert::Infallible, std::marker::PhantomData<T>);
    impl<T> View<T> {
        pub fn shared(&self) -> &T {
            match self.0 {}
        }
        pub fn create() -> Result<Self, ShmError> {
            Err(ShmError::Unsupported)
        }
        pub fn open() -> Result<Self, ShmError> {
            Err(ShmError::Unsupported)
        }
        pub fn observe() -> Result<Self, ShmError> {
            Err(ShmError::Unsupported)
        }
    }
}

#[cfg(windows)]
mod mapping {
    use super::*;
    use std::os::windows::io::{FromRawHandle, OwnedHandle};
    use std::ptr::null;
    use windows_sys::Win32::{
        Foundation::{
            CloseHandle, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_FILE_NOT_FOUND,
            GetLastError, HANDLE, INVALID_HANDLE_VALUE,
        },
        System::Memory::{
            CreateFileMappingW, FILE_MAP_READ, FILE_MAP_WRITE, MEMORY_MAPPED_VIEW_ADDRESS,
            MapViewOfFile, OpenFileMappingW, PAGE_READWRITE, UnmapViewOfFile,
        },
    };
    use windows_sys::core::{PCWSTR, w};

    /// # Safety
    /// The layout must fit the view, require at most page alignment, accept
    /// any bit pattern and use atomic interior mutability for shared writes.
    /// NAME must point to a static, NUL-terminated UTF-16 string.
    pub(super) unsafe trait Layout {
        const NAME: PCWSTR;
        fn claim(&self) -> Result<(), ShmError>;
        fn release(&self, role: u32);
        fn initialize(&self);
        fn validate(&self) -> Result<(), ShmError>;
    }

    // SAFETY: repr(C), 64-byte alignment, only atomic words and padding.
    unsafe impl Layout for AstralShm {
        #[cfg(not(test))]
        const NAME: PCWSTR = w!("Global\\AstralAudio_Shm_v1");
        #[cfg(test)]
        const NAME: PCWSTR = w!("Local\\AstralAudio_Shm_v1_unit_test");

        fn claim(&self) -> Result<(), ShmError> {
            self.active_flags
                .0
                .compare_exchange(SERVER, SERVER | CLIENT, AcqRel, Acquire)
                .map(|_| ())
                .map_err(|_| ShmError::Busy)
        }
        fn release(&self, role: u32) {
            self.active_flags.0.fetch_and(!role, AcqRel);
        }
        fn initialize(&self) {
            self.abi_version.store(ABI_VERSION, Release);
            self.sample_rate.store(SAMPLE_RATE, Release);
            self.channels.store(CHANNELS as u32, Release);
            self.frame_capacity.store(CAPACITY as u32, Release);
            self.active_flags.0.store(SERVER, Release);
            // Clients can open the named section before initialization finishes.
            self.magic.store(MAGIC, Release);
        }
        fn validate(&self) -> Result<(), ShmError> {
            if self.magic.load(Acquire) != MAGIC
                || self.abi_version.load(Acquire) != ABI_VERSION
                || self.sample_rate.load(Acquire) != SAMPLE_RATE
                || self.channels.load(Acquire) != CHANNELS as u32
                || self.frame_capacity.load(Acquire) != CAPACITY as u32
            {
                return Err(ShmError::Incompatible);
            }
            Ok(())
        }
    }

    pub(super) struct View<T: Layout> {
        layout: std::marker::PhantomData<T>,
        // The name disappears when the last handle closes, even with live views.
        _handle: OwnedHandle,
        address: MEMORY_MAPPED_VIEW_ADDRESS,
        role: u32,
    }

    // A view is process-wide. Moving the sole owner transfers its SPSC role.
    unsafe impl<T: Layout + Send> Send for View<T> {}

    fn mapping_error(error: std::io::Error) -> ShmError {
        match error.raw_os_error().map(|code| code as u32) {
            Some(ERROR_FILE_NOT_FOUND) => ShmError::Missing(error),
            Some(ERROR_ACCESS_DENIED) => ShmError::AccessDenied(error),
            _ => ShmError::Mapping(error),
        }
    }

    impl<T: Layout> View<T> {
        fn map(handle: HANDLE, access: u32) -> Result<Self, ShmError> {
            if handle.is_null() {
                return Err(mapping_error(std::io::Error::last_os_error()));
            }
            // Both callers transfer a newly created or opened handle.
            unsafe {
                let owner = OwnedHandle::from_raw_handle(handle);
                let address = MapViewOfFile(handle, access, 0, 0, size_of::<T>());
                if address.Value.is_null() {
                    Err(mapping_error(std::io::Error::last_os_error()))
                } else {
                    Ok(Self {
                        _handle: owner,
                        address,
                        layout: std::marker::PhantomData,
                        role: 0,
                    })
                }
            }
        }

        pub fn shared(&self) -> &T {
            // Page-aligned, full-size, zero-backed view valid until Drop.
            // All mutable fields have interior mutability and accept any bits.
            unsafe { &*self.address.Value.cast::<T>() }
        }
    }

    impl<T: Layout> Drop for View<T> {
        fn drop(&mut self) {
            if self.role != 0 {
                self.shared().release(self.role);
            }
            // Only the owning View unmaps this address.
            unsafe {
                UnmapViewOfFile(self.address);
            }
        }
    }

    impl<T: Layout> View<T> {
        pub fn create() -> Result<Self, ShmError> {
            // Never reset a live peer's positions or samples.
            let handle = unsafe {
                let handle = CreateFileMappingW(
                    INVALID_HANDLE_VALUE,
                    null(),
                    PAGE_READWRITE,
                    0,
                    size_of::<T>() as u32,
                    T::NAME,
                );
                if !handle.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
                    CloseHandle(handle);
                    return Err(ShmError::Busy);
                }
                handle
            };
            let mut view = Self::map(handle, FILE_MAP_WRITE)?;
            view.shared().initialize();
            view.role = SERVER;
            Ok(view)
        }

        fn validated_view(access: u32) -> Result<Self, ShmError> {
            // NAME is a static, NUL-terminated UTF-16 string.
            let view = Self::map(unsafe { OpenFileMappingW(access, 0, T::NAME) }, access)?;
            view.shared().validate()?;
            Ok(view)
        }

        pub fn observe() -> Result<Self, ShmError> {
            Self::validated_view(FILE_MAP_READ)
        }

        pub fn open() -> Result<Self, ShmError> {
            let mut view = Self::validated_view(FILE_MAP_WRITE)?;
            view.shared().claim()?;
            view.role = CLIENT;
            Ok(view)
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::{
        thread,
        time::{Duration, Instant},
    };

    #[test]
    fn shm_duplex() -> Result<(), ShmError> {
        let mut server = AstralShmServer::create()?;
        assert!(matches!(AstralShmServer::create(), Err(ShmError::Busy)));
        let shm = server.0.shared();
        shm.abi_version.store(v2::ABI_VERSION, Release);
        assert!(matches!(probe(), Err(ShmError::Incompatible)));
        assert!(matches!(
            AstralShmClient::open(),
            Err(ShmError::Incompatible)
        ));
        shm.abi_version.store(ABI_VERSION, Release);
        // Exercise unsigned counter wrap as well as the physical ring boundary.
        for cursor in [
            &shm.render_write_pos,
            &shm.render_read_pos,
            &shm.capture_write_pos,
            &shm.capture_read_pos,
        ] {
            cursor.0.store(u32::MAX - 31, Release);
        }
        let mut client = AstralShmClient::open()?;
        assert!(matches!(AstralShmClient::open(), Err(ShmError::Busy)));
        assert_eq!(server.active_flags(), SERVER | CLIENT);

        let mut output = [1.0; 5];
        assert_eq!(client.read_render_frames(&mut output), 0);
        assert_eq!(output, [0.0; 5]);
        assert_eq!(client.xrun_count(), 0);
        assert_eq!(client.capture_free_frames(), CAPACITY);
        assert_eq!(
            client.write_capture_frames(&[0.5; CHANNELS * CAPACITY + 2]),
            CAPACITY
        );
        assert_eq!(client.write_capture_frames(&[1.0; 2]), 0);
        assert_eq!(client.capture_free_frames(), 0);
        assert_eq!(client.xrun_count(), 2);
        let mut full = [0.0; CHANNELS * CAPACITY];
        assert_eq!(server.read_capture_frames(&mut full), CAPACITY);
        assert_eq!(client.capture_free_frames(), CAPACITY);
        assert!(full.iter().all(|&x| x == 0.5));
        assert_eq!(server.write_render_frames(&[0.5, -0.5, 1.0]), 1);
        assert_eq!(client.read_render_frames(&mut output), 1);
        assert_eq!(output, [0.5, -0.5, 0.0, 0.0, 0.0]);
        assert_eq!(server.xrun_count(), 2);
        assert_eq!(server.read_capture_frames(&mut output), 0);
        assert_eq!(output, [0.0; 5]);
        assert_eq!(server.xrun_count(), 3);
        assert_eq!(client.heartbeat(), 1);
        let snapshot = probe()?;
        assert_eq!(snapshot.render_write_pos, u32::MAX - 30);
        assert_eq!(snapshot.active_flags, SERVER | CLIENT);
        assert_eq!(snapshot.xrun_count, 3);
        assert_eq!(server.active_flags(), SERVER | CLIENT);

        const TOTAL: usize = CAPACITY * 16;
        let deadline = Instant::now() + Duration::from_secs(10);
        let peer = thread::spawn(move || {
            let mut received = 0;
            let mut buf = [0.0; 2 * 173];
            while received < TOTAL {
                assert!(Instant::now() < deadline);
                let n = client.read_render_frames(&mut buf);
                let mut sent = 0;
                while sent < n {
                    assert!(Instant::now() < deadline);
                    sent += client.write_capture_frames(&buf[2 * sent..2 * n]);
                }
                received += n;
            }
        });
        let mut sent = 0;
        let mut received = 0;
        let mut buf = [0.0; 2 * 257];
        while received < TOTAL {
            assert!(Instant::now() < deadline);
            let count = (TOTAL - sent).min(257);
            for (i, frame) in buf.as_chunks_mut::<2>().0.iter_mut().enumerate() {
                let x = (sent + i) as f32 / TOTAL as f32;
                *frame = [x, -x];
            }
            sent += server.write_render_frames(&buf[..count * 2]);
            let n = server.read_capture_frames(&mut buf);
            for frame in buf[..2 * n].as_chunks::<2>().0 {
                let x = received as f32 / TOTAL as f32;
                assert_eq!(frame[0].to_bits(), x.to_bits());
                assert_eq!(frame[1].to_bits(), (-x).to_bits());
                received += 1;
            }
        }
        assert!(peer.join().is_ok());
        assert_eq!(server.active_flags(), SERVER);
        let client = AstralShmClient::open()?;
        drop(server);
        assert_eq!(client.active_flags(), CLIENT);
        drop(client);
        assert!(matches!(probe(), Err(ShmError::Missing(_))));
        assert_eq!(AstralShmServer::create()?.xrun_count(), 0);
        Ok(())
    }
}
