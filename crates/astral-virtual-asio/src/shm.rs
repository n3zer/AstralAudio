//! Lock-free shared-memory transport for `AstralAudio Virtual ASIO`.
//!
//! Layout (`Global\AstralAudio_VirtualAsio_v1`, with `Local\` fallback):
//! - `Header` (128 bytes)
//! - `to_host` (DAW playback -> AstralAudio mixer): `CHANNELS` planar `f32` rings of `RING_FRAMES`
//! - `from_host` (AstralAudio mixer -> DAW capture): `CHANNELS` planar `f32` rings of `RING_FRAMES`
//!
//! Distinct from `Global\AstralAudio_Shm_v2` (kernel WaveRT driver ABI).

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use thiserror::Error;

pub const MAGIC: [u8; 8] = *b"AVASIO01";
pub const ABI_VERSION: u32 = 1;
pub const CHANNELS: usize = 4; // 2 stereo pairs per direction
pub const RING_FRAMES: usize = 8192; // power of 2 for mask wrapping
pub const RING_MASK: usize = RING_FRAMES - 1;
pub const MIN_BUFFER_SIZE: u32 = 64;
pub const MAX_BUFFER_SIZE: u32 = 1024;
pub const PREFERRED_BUFFER_SIZE: u32 = 256;
pub const DEFAULT_SAMPLE_RATE: u32 = 48_000;

pub const SHM_NAME_GLOBAL: &str = r"Global\AstralAudio_VirtualAsio_v1";
pub const SHM_NAME_LOCAL: &str = r"Local\AstralAudio_VirtualAsio_v1";
pub const EVENT_NAME_GLOBAL: &str = r"Global\AstralAudio_VirtualAsio_BlockReady_v1";
pub const EVENT_NAME_LOCAL: &str = r"Local\AstralAudio_VirtualAsio_BlockReady_v1";

pub const TOTAL_BYTES: usize =
    std::mem::size_of::<Header>() + CHANNELS * 2 * RING_FRAMES * std::mem::size_of::<f32>();

#[derive(Debug, Error)]
pub enum ShmError {
    #[error("virtual ASIO shared memory unavailable (error {0})")]
    Os(u32),
    #[error("invalid virtual ASIO header")]
    InvalidHeader,
    #[error("virtual ASIO transport requires Windows")]
    Unsupported,
}

#[repr(C)]
pub struct Header {
    pub magic: [u8; 8],
    pub version: u32,
    pub sample_rate: AtomicU32,
    pub buffer_size: AtomicU32,
    pub in_channels: u32,
    pub out_channels: u32,
    pub ring_frames: u32,
    pub host_alive: AtomicU32,
    pub host_heartbeat: AtomicU64,
    pub daw_alive: AtomicU32,
    pub daw_buffer_size: AtomicU32,
    pub to_host_write: AtomicU64,
    pub to_host_read: AtomicU64,
    pub from_host_write: AtomicU64,
    pub from_host_read: AtomicU64,
    pub to_host_xruns: AtomicU64,
    pub from_host_xruns: AtomicU64,
    pub reserved: [u8; 24],
}

const _: () = assert!(std::mem::size_of::<Header>() == 128);
const _: () = assert!(RING_FRAMES.is_power_of_two());

impl Header {
    pub fn init(&self, sample_rate: u32, buffer_size: u32) {
        // Safety: only called by the creator on freshly mapped zeroed memory.
        unsafe {
            let magic = std::ptr::addr_of!(self.magic).cast_mut();
            *magic = MAGIC;
            *std::ptr::addr_of!(self.version).cast_mut() = ABI_VERSION;
            *std::ptr::addr_of!(self.in_channels).cast_mut() = CHANNELS as u32;
            *std::ptr::addr_of!(self.out_channels).cast_mut() = CHANNELS as u32;
            *std::ptr::addr_of!(self.ring_frames).cast_mut() = RING_FRAMES as u32;
        }
        self.sample_rate.store(sample_rate, Ordering::Release);
        self.buffer_size.store(buffer_size, Ordering::Release);
        self.host_alive.store(1, Ordering::Release);
    }

    pub fn validate(&self) -> Result<(), ShmError> {
        if self.magic != MAGIC
            || self.version != ABI_VERSION
            || self.in_channels != CHANNELS as u32
            || self.out_channels != CHANNELS as u32
            || self.ring_frames != RING_FRAMES as u32
        {
            return Err(ShmError::InvalidHeader);
        }
        Ok(())
    }
}

pub fn is_supported_buffer_size(frames: u32) -> bool {
    (MIN_BUFFER_SIZE..=MAX_BUFFER_SIZE).contains(&frames) && frames.is_power_of_two()
}

/// View over raw SHM bytes starting at `Header`.
pub struct ShmView {
    base: *mut u8,
}

unsafe impl Send for ShmView {}
unsafe impl Sync for ShmView {}

impl ShmView {
    /// # Safety
    /// `base` must point to at least `TOTAL_BYTES` of properly aligned writable memory.
    pub unsafe fn from_raw(base: *mut u8) -> Self {
        Self { base }
    }

    pub fn header(&self) -> &Header {
        unsafe { &*self.base.cast::<Header>() }
    }

    fn plane(&self, is_from_host: bool, ch: usize) -> *mut f32 {
        let base_idx = usize::from(is_from_host) * CHANNELS + ch;
        let offset = std::mem::size_of::<Header>() + base_idx * RING_FRAMES * 4;
        unsafe { self.base.add(offset).cast::<f32>() }
    }

    /// Host writes mixer audio for the DAW to capture (`from_host`).
    /// Returns frames written (drops overflow without blocking).
    pub fn write_from_host(&self, channels: &[&[f32]], frames: usize) -> usize {
        let h = self.header();
        let w = h.from_host_write.load(Ordering::Relaxed);
        let r = h.from_host_read.load(Ordering::Acquire);
        let used = w.saturating_sub(r) as usize;
        let free = RING_FRAMES.saturating_sub(used);
        let n = frames.min(free);
        if n < frames {
            h.from_host_xruns.fetch_add(1, Ordering::Relaxed);
        }
        if n == 0 {
            return 0;
        }
        for ch in 0..CHANNELS {
            let dst = self.plane(true, ch);
            let src = channels.get(ch).copied();
            for i in 0..n {
                let sample = src.and_then(|s| s.get(i).copied()).unwrap_or(0.0);
                unsafe { *dst.add((w as usize + i) & RING_MASK) = sample };
            }
        }
        h.from_host_write.store(w + n as u64, Ordering::Release);
        n
    }

    /// DAW reads mixer audio from `from_host`. Fills underrun tail with zeros.
    pub fn read_from_host(&self, outputs: &mut [&mut [f32]], frames: usize) -> usize {
        let h = self.header();
        let w = h.from_host_write.load(Ordering::Acquire);
        let r = h.from_host_read.load(Ordering::Relaxed);
        let avail = w.saturating_sub(r) as usize;
        let n = frames.min(avail);
        if n < frames {
            h.from_host_xruns.fetch_add(1, Ordering::Relaxed);
        }
        for (ch, dst) in outputs.iter_mut().enumerate().take(CHANNELS) {
            let src = self.plane(true, ch);
            for (i, out) in dst.iter_mut().enumerate().take(frames) {
                *out = if i < n {
                    unsafe { *src.add((r as usize + i) & RING_MASK) }
                } else {
                    0.0
                };
            }
        }
        h.from_host_read.store(r + n as u64, Ordering::Release);
        n
    }

    /// DAW writes playback audio for AstralAudio (`to_host`).
    pub fn write_to_host(&self, inputs: &[&[f32]], frames: usize) -> usize {
        let h = self.header();
        let w = h.to_host_write.load(Ordering::Relaxed);
        let r = h.to_host_read.load(Ordering::Acquire);
        let used = w.saturating_sub(r) as usize;
        let free = RING_FRAMES.saturating_sub(used);
        let n = frames.min(free);
        if n < frames {
            h.to_host_xruns.fetch_add(1, Ordering::Relaxed);
        }
        if n == 0 {
            return 0;
        }
        for ch in 0..CHANNELS {
            let dst = self.plane(false, ch);
            let src = inputs.get(ch).copied();
            for i in 0..n {
                let sample = src.and_then(|s| s.get(i).copied()).unwrap_or(0.0);
                unsafe { *dst.add((w as usize + i) & RING_MASK) = sample };
            }
        }
        h.to_host_write.store(w + n as u64, Ordering::Release);
        n
    }

    /// Host reads DAW playback audio from `to_host` (fills underrun tail with zeros).
    pub fn read_to_host(&self, outputs: &mut [&mut [f32]], frames: usize) -> usize {
        let h = self.header();
        let w = h.to_host_write.load(Ordering::Acquire);
        let r = h.to_host_read.load(Ordering::Relaxed);
        let avail = w.saturating_sub(r) as usize;
        let n = frames.min(avail);
        if n < frames {
            h.to_host_xruns.fetch_add(1, Ordering::Relaxed);
        }
        for (ch, dst) in outputs.iter_mut().enumerate().take(CHANNELS) {
            let src = self.plane(false, ch);
            for (i, out) in dst.iter_mut().enumerate().take(frames) {
                *out = if i < n {
                    unsafe { *src.add((r as usize + i) & RING_MASK) }
                } else {
                    0.0
                };
            }
        }
        h.to_host_read.store(r + n as u64, Ordering::Release);
        n
    }

    pub fn from_host_available(&self) -> usize {
        let h = self.header();
        let w = h.from_host_write.load(Ordering::Acquire);
        let r = h.from_host_read.load(Ordering::Relaxed);
        w.saturating_sub(r) as usize
    }
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::ffi::c_void;
    use windows_sys::Win32::{
        Foundation::{CloseHandle, GetLastError, HANDLE, INVALID_HANDLE_VALUE},
        System::{
            Memory::{
                CreateFileMappingW, FILE_MAP_ALL_ACCESS, MapViewOfFile, OpenFileMappingW,
                PAGE_READWRITE, UnmapViewOfFile,
            },
            Threading::{CreateEventW, OpenEventW, SetEvent, WaitForSingleObject},
        },
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub struct Mapping {
        handle: HANDLE,
        view: *mut c_void,
    }

    unsafe impl Send for Mapping {}
    unsafe impl Sync for Mapping {}

    impl Mapping {
        pub fn create() -> Result<(Self, bool), ShmError> {
            for name in [SHM_NAME_GLOBAL, SHM_NAME_LOCAL] {
                let w = wide(name);
                let handle = unsafe {
                    CreateFileMappingW(
                        INVALID_HANDLE_VALUE,
                        std::ptr::null(),
                        PAGE_READWRITE,
                        0,
                        TOTAL_BYTES as u32,
                        w.as_ptr(),
                    )
                };
                if handle.is_null() {
                    continue;
                }
                let existed = unsafe { GetLastError() } == 183; // ERROR_ALREADY_EXISTS
                let view =
                    unsafe { MapViewOfFile(handle, FILE_MAP_ALL_ACCESS, 0, 0, TOTAL_BYTES) }.Value;
                if view.is_null() {
                    let err = unsafe { GetLastError() };
                    unsafe { CloseHandle(handle) };
                    return Err(ShmError::Os(err));
                }
                return Ok((Self { handle, view }, existed));
            }
            Err(ShmError::Os(unsafe { GetLastError() }))
        }

        pub fn open() -> Result<Self, ShmError> {
            for name in [SHM_NAME_GLOBAL, SHM_NAME_LOCAL] {
                let w = wide(name);
                let handle = unsafe { OpenFileMappingW(FILE_MAP_ALL_ACCESS, 0, w.as_ptr()) };
                if handle.is_null() {
                    continue;
                }
                let view =
                    unsafe { MapViewOfFile(handle, FILE_MAP_ALL_ACCESS, 0, 0, TOTAL_BYTES) }.Value;
                if view.is_null() {
                    let err = unsafe { GetLastError() };
                    unsafe { CloseHandle(handle) };
                    return Err(ShmError::Os(err));
                }
                return Ok(Self { handle, view });
            }
            Err(ShmError::Os(unsafe { GetLastError() }))
        }

        pub fn shm_view(&self) -> ShmView {
            unsafe { ShmView::from_raw(self.view.cast()) }
        }
    }

    impl Drop for Mapping {
        fn drop(&mut self) {
            unsafe {
                UnmapViewOfFile(
                    windows_sys::Win32::System::Memory::MEMORY_MAPPED_VIEW_ADDRESS {
                        Value: self.view,
                    },
                );
                CloseHandle(self.handle);
            }
        }
    }

    pub struct BlockEvent(HANDLE);

    unsafe impl Send for BlockEvent {}
    unsafe impl Sync for BlockEvent {}

    impl BlockEvent {
        pub fn create() -> Result<Self, ShmError> {
            for name in [EVENT_NAME_GLOBAL, EVENT_NAME_LOCAL] {
                let w = wide(name);
                let handle = unsafe { CreateEventW(std::ptr::null(), 0, 0, w.as_ptr()) };
                if !handle.is_null() {
                    return Ok(Self(handle));
                }
            }
            Err(ShmError::Os(unsafe { GetLastError() }))
        }

        pub fn open() -> Result<Self, ShmError> {
            for name in [EVENT_NAME_GLOBAL, EVENT_NAME_LOCAL] {
                let w = wide(name);
                // SYNCHRONIZE | EVENT_MODIFY_STATE
                let handle = unsafe { OpenEventW(0x0010_0002, 0, w.as_ptr()) };
                if !handle.is_null() {
                    return Ok(Self(handle));
                }
            }
            Err(ShmError::Os(unsafe { GetLastError() }))
        }

        pub fn signal(&self) {
            unsafe { SetEvent(self.0) };
        }

        /// Wait up to `timeout_ms`. Returns `true` when signaled, `false` on timeout.
        pub fn wait(&self, timeout_ms: u32) -> bool {
            unsafe { WaitForSingleObject(self.0, timeout_ms) == 0 }
        }
    }

    impl Drop for BlockEvent {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }
}

/// Owned host-side endpoint created by AstralAudio's live stream.
pub struct HostEndpoint {
    #[cfg(windows)]
    mapping: win::Mapping,
    #[cfg(windows)]
    event: win::BlockEvent,
}

impl HostEndpoint {
    pub fn create(sample_rate: u32, buffer_size: u32) -> Result<Self, ShmError> {
        #[cfg(windows)]
        {
            let (mapping, existed) = win::Mapping::create()?;
            let event = win::BlockEvent::create()?;
            let view = mapping.shm_view();
            if !existed || view.header().validate().is_err() {
                view.header().init(sample_rate, buffer_size);
            } else {
                let h = view.header();
                h.sample_rate.store(sample_rate, Ordering::Release);
                h.buffer_size.store(buffer_size, Ordering::Release);
                h.host_alive.store(1, Ordering::Release);
            }
            Ok(Self { mapping, event })
        }
        #[cfg(not(windows))]
        {
            let _ = (sample_rate, buffer_size);
            Err(ShmError::Unsupported)
        }
    }

    #[cfg(windows)]
    pub fn view(&self) -> ShmView {
        self.mapping.shm_view()
    }

    /// Exchange one host audio block: send mixer audio to DAW and pull DAW playback if active.
    pub fn exchange(
        &self,
        from_host: &[&[f32]],
        to_host: &mut [&mut [f32]],
        frames: usize,
    ) -> bool {
        #[cfg(windows)]
        {
            let view = self.view();
            let h = view.header();
            let daw_active = h.daw_alive.load(Ordering::Acquire) != 0;
            if daw_active {
                view.write_from_host(from_host, frames);
                view.read_to_host(to_host, frames);
            } else {
                // Keep `to_host` drained/zeroed cleanly when no DAW is active.
                for ch in to_host.iter_mut() {
                    let n = frames.min(ch.len());
                    ch[..n].fill(0.0);
                }
            }
            h.host_heartbeat.fetch_add(1, Ordering::Release);
            if daw_active {
                self.event.signal();
            }
            daw_active
        }
        #[cfg(not(windows))]
        {
            let _ = (from_host, to_host, frames);
            false
        }
    }
}

#[cfg(windows)]
impl Drop for HostEndpoint {
    fn drop(&mut self) {
        self.view().header().host_alive.store(0, Ordering::Release);
        self.event.signal();
    }
}

/// Owned DAW-side endpoint opened by `astral_virtual_asio.dll`.
pub struct DawEndpoint {
    #[cfg(windows)]
    mapping: win::Mapping,
    #[cfg(windows)]
    event: win::BlockEvent,
}

impl DawEndpoint {
    pub fn open() -> Result<Self, ShmError> {
        #[cfg(windows)]
        {
            let mapping = win::Mapping::open()?;
            let view = mapping.shm_view();
            view.header().validate()?;
            let event = win::BlockEvent::open()?;
            Ok(Self { mapping, event })
        }
        #[cfg(not(windows))]
        {
            Err(ShmError::Unsupported)
        }
    }

    #[cfg(windows)]
    pub fn view(&self) -> ShmView {
        self.mapping.shm_view()
    }

    #[cfg(windows)]
    pub fn wait_block(&self, timeout_ms: u32) -> bool {
        self.event.wait(timeout_ms)
    }

    #[cfg(windows)]
    pub fn set_daw_active(&self, active: bool, buffer_size: u32) {
        let view = self.view();
        let h = view.header();
        h.daw_buffer_size.store(buffer_size, Ordering::Release);
        if active {
            // Reset ring cursors to current write head so startup starts cleanly without stale audio.
            let fw = h.from_host_write.load(Ordering::Acquire);
            h.from_host_read.store(fw, Ordering::Release);
            let tr = h.to_host_read.load(Ordering::Acquire);
            h.to_host_write.store(tr, Ordering::Release);
        }
        h.daw_alive.store(u32::from(active), Ordering::Release);
    }
}

#[cfg(windows)]
impl Drop for DawEndpoint {
    fn drop(&mut self) {
        self.view().header().daw_alive.store(0, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local_buf() -> Vec<u8> {
        vec![0u8; TOTAL_BYTES]
    }

    #[test]
    fn header_layout_and_validation() {
        let mut buf = local_buf();
        let view = unsafe { ShmView::from_raw(buf.as_mut_ptr()) };
        assert!(matches!(
            view.header().validate(),
            Err(ShmError::InvalidHeader)
        ));
        view.header().init(48_000, 256);
        assert!(view.header().validate().is_ok());
        assert_eq!(view.header().sample_rate.load(Ordering::Acquire), 48_000);
        assert_eq!(view.header().buffer_size.load(Ordering::Acquire), 256);
        assert_eq!(view.header().in_channels, CHANNELS as u32);
        assert_eq!(view.header().out_channels, CHANNELS as u32);
        assert!(is_supported_buffer_size(64));
        assert!(is_supported_buffer_size(256));
        assert!(is_supported_buffer_size(1024));
        assert!(!is_supported_buffer_size(100));
        assert!(!is_supported_buffer_size(2048));
    }

    #[test]
    fn variable_buffer_size_round_trip_and_wrap() {
        let mut buf = local_buf();
        let view = unsafe { ShmView::from_raw(buf.as_mut_ptr()) };
        view.header().init(48_000, 256);

        for daw_block in [64usize, 128, 256, 512, 1024] {
            let src_l: Vec<f32> = (0..daw_block)
                .map(|i| i as f32 / daw_block as f32)
                .collect();
            let src_r: Vec<f32> = src_l.iter().map(|v| -*v).collect();
            assert_eq!(view.write_to_host(&[&src_l, &src_r], daw_block), daw_block);
            let mut out_l = vec![0.0; daw_block];
            let mut out_r = vec![0.0; daw_block];
            assert_eq!(
                view.read_to_host(&mut [&mut out_l, &mut out_r], daw_block),
                daw_block
            );
            assert_eq!(out_l, src_l);
            assert_eq!(out_r, src_r);

            assert_eq!(
                view.write_from_host(&[&src_l, &src_r], daw_block),
                daw_block
            );
            assert_eq!(
                view.read_from_host(&mut [&mut out_l, &mut out_r], daw_block),
                daw_block
            );
            assert_eq!(out_l, src_l);
            assert_eq!(out_r, src_r);
        }

        // Force wrap past RING_FRAMES (8192).
        let chunk = vec![0.25_f32; 1024];
        for _ in 0..10 {
            assert_eq!(view.write_from_host(&[&chunk], 1024), 1024);
            let mut dst = vec![0.0; 1024];
            assert_eq!(view.read_from_host(&mut [&mut dst], 1024), 1024);
            assert_eq!(dst, chunk);
        }

        // Underrun fills silence instead of stale samples.
        let mut stale = vec![9.0_f32; 128];
        assert_eq!(view.read_from_host(&mut [&mut stale], 128), 0);
        assert!(stale.iter().all(|&s| s == 0.0));
    }
}
