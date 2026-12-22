//! User-space `AstralAudio Virtual ASIO` COM DLL and shared-memory transport ABI v1.

pub mod abi;
pub mod driver;
pub mod shm;

#[cfg(all(windows, feature = "dll"))]
mod com;
