//! Eight full-duplex cables in one section. Open and drop on a control
//! thread. Serialize enable changes with client audio calls via &mut self.
//! As in v1, all transfer counts are complete stereo frames.

use super::{AcqRel, Acquire, AtomicU32, Counter, Release, Ring, Samples, mapping};
pub use super::{CAPACITY, CHANNELS, CLIENT, MAGIC, SAMPLE_RATE, SERVER, ShmError};
use std::mem::{align_of, offset_of, size_of};
use std::sync::atomic::AtomicU64;

pub const ABI_VERSION: u32 = 2;
pub const CABLE_COUNT: usize = 8;
pub const SLOT_STRIDE: u32 = 66_176;
pub const MAPPING_SIZE: u32 = 529_472;
pub const ENABLED: u32 = 1;
pub const RENDER_ACTIVE: u32 = 1;
pub const CAPTURE_ACTIVE: u32 = 2;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct CableId(u8);

impl CableId {
    pub const fn new(index: u8) -> Option<Self> {
        if index < CABLE_COUNT as u8 {
            Some(Self(index))
        } else {
            None
        }
    }

    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

#[repr(C, align(64))]
struct Pool {
    magic: AtomicU32,
    abi_version: AtomicU32,
    sample_rate: AtomicU32,
    channels: AtomicU32,
    frame_capacity: AtomicU32,
    cable_count: AtomicU32,
    slot_stride: AtomicU32,
    mapping_size: AtomicU32,
    pool_flags: AtomicU64,
    reserved: [u8; 24],
    slots: [Slot; CABLE_COUNT],
}

#[repr(C, align(64))]
struct Slot {
    render_write_pos: Counter,
    render_read_pos: Counter,
    capture_write_pos: Counter,
    capture_read_pos: Counter,
    heartbeat: Counter,
    active_flags: Counter,
    xrun_count: Counter,
    command: Counter,
    render_ack: Counter,
    capture_ack: Counter,
    render_samples: Samples,
    capture_samples: Samples,
}

const _: () = {
    assert!(align_of::<Pool>() == 64 && size_of::<Pool>() == MAPPING_SIZE as usize);
    assert!(align_of::<Slot>() == 64 && size_of::<Slot>() == SLOT_STRIDE as usize);
    assert!(offset_of!(Pool, magic) == 0);
    assert!(offset_of!(Pool, abi_version) == 4);
    assert!(offset_of!(Pool, sample_rate) == 8);
    assert!(offset_of!(Pool, channels) == 12);
    assert!(offset_of!(Pool, frame_capacity) == 16);
    assert!(offset_of!(Pool, cable_count) == 20);
    assert!(offset_of!(Pool, slot_stride) == 24);
    assert!(offset_of!(Pool, mapping_size) == 28);
    assert!(offset_of!(Pool, pool_flags) == 32);
    assert!(offset_of!(Pool, reserved) == 40);
    assert!(offset_of!(Pool, slots) == 64);
    assert!(offset_of!(Slot, render_write_pos) == 0);
    assert!(offset_of!(Slot, render_read_pos) == 64);
    assert!(offset_of!(Slot, capture_write_pos) == 128);
    assert!(offset_of!(Slot, capture_read_pos) == 192);
    assert!(offset_of!(Slot, heartbeat) == 256);
    assert!(offset_of!(Slot, active_flags) == 320);
    assert!(offset_of!(Slot, xrun_count) == 384);
    assert!(offset_of!(Slot, command) == 448);
    assert!(offset_of!(Slot, render_ack) == 512);
    assert!(offset_of!(Slot, capture_ack) == 576);
    assert!(offset_of!(Slot, render_samples) == 640);
    assert!(offset_of!(Slot, capture_samples) == 33408);
};

#[cfg(windows)]
// SAFETY: only aligned atomic words and padding, all bit patterns valid.
unsafe impl mapping::Layout for Pool {
    #[cfg(not(test))]
    const NAME: windows_sys::core::PCWSTR = windows_sys::core::w!("Global\\AstralAudio_Shm_v2");
    #[cfg(test)]
    const NAME: windows_sys::core::PCWSTR =
        windows_sys::core::w!("Local\\AstralAudio_Shm_v2_unit_test");

    fn claim(&self) -> Result<(), ShmError> {
        // A process can exit at any instruction. Publish its PID and CLIENT
        // together so the driver's exit callback never sees a partial claim.
        let owner = (u64::from(std::process::id()) << 32) | u64::from(SERVER | CLIENT);
        self.pool_flags
            .compare_exchange(SERVER.into(), owner, AcqRel, Acquire)
            .map(|_| ())
            .map_err(|_| ShmError::Busy)
    }

    fn release(&self, role: u32) {
        // Release the PID only after the last disable has been published.
        let keep = if role == CLIENT {
            u64::from(SERVER)
        } else {
            !u64::from(SERVER)
        };
        self.pool_flags.fetch_and(keep, AcqRel);
    }

    fn initialize(&self) {
        self.abi_version.store(ABI_VERSION, Release);
        self.sample_rate.store(SAMPLE_RATE, Release);
        self.channels.store(CHANNELS as u32, Release);
        self.frame_capacity.store(CAPACITY as u32, Release);
        self.cable_count.store(CABLE_COUNT as u32, Release);
        self.slot_stride.store(SLOT_STRIDE, Release);
        self.mapping_size.store(MAPPING_SIZE, Release);
        self.pool_flags.store(SERVER.into(), Release);
        // Publish only after every immutable header field is ready.
        self.magic.store(MAGIC, Release);
    }

    fn validate(&self) -> Result<(), ShmError> {
        if self.magic.load(Acquire) != MAGIC
            || self.abi_version.load(Acquire) != ABI_VERSION
            || self.sample_rate.load(Acquire) != SAMPLE_RATE
            || self.channels.load(Acquire) != CHANNELS as u32
            || self.frame_capacity.load(Acquire) != CAPACITY as u32
            || self.cable_count.load(Acquire) != CABLE_COUNT as u32
            || self.slot_stride.load(Acquire) != SLOT_STRIDE
            || self.mapping_size.load(Acquire) != MAPPING_SIZE
        {
            return Err(ShmError::Incompatible);
        }
        Ok(())
    }
}

impl Slot {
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

    fn ready(&self, ack: &Counter) -> bool {
        let cmd = self.command.0.load(Acquire);
        cmd & ENABLED != 0 && ack.0.load(Acquire) == cmd
    }

    fn set_enabled(&self, enabled: bool) {
        let old = self.command.0.load(Acquire);
        if (old & ENABLED != 0) != enabled {
            let next = (old.wrapping_add(2) & !ENABLED) | u32::from(enabled);
            self.command.0.store(next, Release);
        }
    }

    // The client cannot move the peer cursor while awaiting this ack.
    // Publish the reset before permitting any new client transfer.
    fn acknowledge(cmd: u32, ack: &Counter, own: &AtomicU32, peer: &AtomicU32) {
        own.store(peer.load(Acquire), Release);
        ack.0.store(cmd, Release);
    }
}

/// Independently sampled counters, which may change between loads.
#[derive(Debug, PartialEq, Eq)]
pub struct SlotSnapshot {
    pub render_write_pos: u32,
    pub render_read_pos: u32,
    pub capture_write_pos: u32,
    pub capture_read_pos: u32,
    pub heartbeat: u32,
    pub active_flags: u32,
    pub xrun_count: u32,
    pub command: u32,
    pub render_ack: u32,
    pub capture_ack: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PoolSnapshot {
    pub pool_flags: u32,
    pub owner_pid: u32,
    pub slots: [SlotSnapshot; CABLE_COUNT],
}

/// Opens a read-only view, without participating in the handshake.
pub fn probe() -> Result<PoolSnapshot, ShmError> {
    let view = mapping::View::<Pool>::observe()?;
    let pool = view.shared();
    let claim = pool.pool_flags.load(Acquire);
    Ok(PoolSnapshot {
        pool_flags: claim as u32,
        owner_pid: (claim >> 32) as u32,
        slots: pool.slots.each_ref().map(|s| SlotSnapshot {
            render_write_pos: s.render_write_pos.0.load(Acquire),
            render_read_pos: s.render_read_pos.0.load(Acquire),
            capture_write_pos: s.capture_write_pos.0.load(Acquire),
            capture_read_pos: s.capture_read_pos.0.load(Acquire),
            heartbeat: s.heartbeat.0.load(Acquire),
            active_flags: s.active_flags.0.load(Acquire),
            xrun_count: s.xrun_count.0.load(Acquire),
            command: s.command.0.load(Acquire),
            render_ack: s.render_ack.0.load(Acquire),
            capture_ack: s.capture_ack.0.load(Acquire),
        }),
    })
}

pub struct Client(mapping::View<Pool>);

impl Client {
    pub fn open() -> Result<Self, ShmError> {
        let client = Self(mapping::View::open()?);
        client.disable_all();
        Ok(client)
    }

    fn disable_all(&self) {
        for slot in &self.0.shared().slots {
            slot.set_enabled(false);
        }
    }

    pub fn set_enabled(&mut self, id: CableId, enabled: bool) {
        self.0.shared().slots[id.index()].set_enabled(enabled);
    }

    pub fn read_render_frames(&mut self, id: CableId, output: &mut [f32]) -> usize {
        let s = &self.0.shared().slots[id.index()];
        if !s.ready(&s.render_ack) {
            output.fill(0.0);
            return 0;
        }
        s.render().pop(output)
    }

    pub fn capture_free_frames(&self, id: CableId) -> usize {
        let s = &self.0.shared().slots[id.index()];
        if !s.ready(&s.capture_ack) {
            return 0;
        }
        let ring = s.capture();
        let used = ring
            .write
            .load(Acquire)
            .wrapping_sub(ring.read.load(Acquire));
        CAPACITY.saturating_sub(used as usize)
    }

    pub fn write_capture_frames(&mut self, id: CableId, input: &[f32]) -> usize {
        let s = &self.0.shared().slots[id.index()];
        if !s.ready(&s.capture_ack) {
            return 0;
        }
        s.capture().push(input)
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // Publish disables before View releases ownership to a successor.
        self.disable_all();
    }
}

/// User-mode stand-in for the driver. Each call services one direction.
pub struct MockServer(mapping::View<Pool>);

impl MockServer {
    pub fn create() -> Result<Self, ShmError> {
        mapping::View::create().map(Self)
    }

    pub fn write_render_frames(&mut self, id: CableId, input: &[f32]) -> usize {
        let s = &self.0.shared().slots[id.index()];
        let ring = s.render();
        s.active_flags.0.fetch_or(RENDER_ACTIVE, AcqRel);
        let cmd = s.command.0.load(Acquire);
        if s.render_ack.0.load(Acquire) != cmd {
            Slot::acknowledge(cmd, &s.render_ack, ring.write, ring.read);
        }
        let count = if cmd & ENABLED != 0 {
            ring.push(input)
        } else {
            0
        };
        s.heartbeat.0.fetch_add(1, AcqRel);
        count
    }

    pub fn read_capture_frames(&mut self, id: CableId, output: &mut [f32]) -> usize {
        let s = &self.0.shared().slots[id.index()];
        let ring = s.capture();
        s.active_flags.0.fetch_or(CAPTURE_ACTIVE, AcqRel);
        let cmd = s.command.0.load(Acquire);
        let changed = s.capture_ack.0.load(Acquire) != cmd;
        if changed {
            Slot::acknowledge(cmd, &s.capture_ack, ring.read, ring.write);
        }
        // The client couldn't supply this first period before the ack.
        if changed || cmd & ENABLED == 0 {
            output.fill(0.0);
            return 0;
        }
        let count = ring.pop(output);
        if count < output.len() / CHANNELS {
            ring.xruns.fetch_add(1, AcqRel);
        }
        count
    }
}

#[cfg(all(test, windows))]
pub(crate) static SECTION: std::sync::Mutex<()> = std::sync::Mutex::new(());
#[cfg(test)]
mod tests;
