//! Clean-room Steinberg ASIO v2.3 binary ABI definitions (no SDK headers bundled).

use std::ffi::{c_char, c_void};

/// Unique CLSID / IID for AstralAudio Virtual ASIO: `{B7A4E921-5C3D-4F18-9E2A-61D4B8F02C37}`.
pub const CLSID_STR: &str = "{B7A4E921-5C3D-4F18-9E2A-61D4B8F02C37}";
pub const DRIVER_NAME: &str = "AstralAudio Virtual ASIO";
pub const DRIVER_VERSION: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

pub const CLSID_ASTRAL_VIRTUAL_ASIO: Guid = Guid {
    data1: 0xB7A4_E921,
    data2: 0x5C3D,
    data3: 0x4F18,
    data4: [0x9E, 0x2A, 0x61, 0xD4, 0xB8, 0xF0, 0x2C, 0x37],
};
pub const IID_IUNKNOWN: Guid = Guid {
    data1: 0x0000_0000,
    data2: 0x0000,
    data3: 0x0000,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};
pub const IID_ICLASS_FACTORY: Guid = Guid {
    data1: 0x0000_0001,
    data2: 0x0000,
    data3: 0x0000,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

pub type AsioBool = i32;
pub type AsioError = i32;
pub type AsioSampleType = i32;

pub const ASIO_FALSE: AsioBool = 0;
pub const ASIO_TRUE: AsioBool = 1;

pub const ASE_OK: AsioError = 0;
pub const ASE_SUCCESS: AsioError = 0x3f48_47a0;
pub const ASE_NOT_PRESENT: AsioError = -1000;
pub const ASE_INVALID_PARAMETER: AsioError = -998;
pub const ASE_INVALID_MODE: AsioError = -997;
pub const ASE_SP_NOT_ADVANCING: AsioError = -996;
pub const ASE_NO_CLOCK: AsioError = -995;
pub const ASE_NO_MEMORY: AsioError = -994;

pub const ASIOST_FLOAT32_LSB: AsioSampleType = 19;

pub const K_ASIO_SELECTOR_SUPPORTED: i32 = 1;
pub const K_ASIO_ENGINE_VERSION: i32 = 2;
pub const K_ASIO_SUPPORTS_TIME_INFO: i32 = 7;

pub const K_ASIO_CAN_TIME_INFO: i32 = 10;

pub const K_SYSTEM_TIME_VALID: u32 = 1;
pub const K_SAMPLE_POSITION_VALID: u32 = 1 << 1;
pub const K_SAMPLE_RATE_VALID: u32 = 1 << 2;
pub const K_SPEED_VALID: u32 = 1 << 3;

pub const K_ASIO_DRIVER_NAME_LEN: usize = 32;
pub const K_ASIO_ERROR_MSG_LEN: usize = 124;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct AsioSamples {
    pub hi: u32,
    pub lo: u32,
}

impl AsioSamples {
    pub fn from_u64(v: u64) -> Self {
        Self {
            hi: (v >> 32) as u32,
            lo: v as u32,
        }
    }
}

pub type AsioTimeStamp = AsioSamples;

#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct AsioTimeInfo {
    pub speed: f64,
    pub system_time: AsioTimeStamp,
    pub sample_position: AsioSamples,
    pub sample_rate: f64,
    pub flags: u32,
    pub reserved: [u8; 12],
}

#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct AsioTimeCode {
    pub speed: f64,
    pub time_code_samples: AsioSamples,
    pub flags: u32,
    pub future: [u8; 64],
}

#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct AsioTime {
    pub reserved: [i32; 4],
    pub time_info: AsioTimeInfo,
    pub time_code: AsioTimeCode,
}

impl Default for AsioTime {
    fn default() -> Self {
        Self {
            reserved: [0; 4],
            time_info: AsioTimeInfo {
                speed: 1.0,
                system_time: AsioSamples::default(),
                sample_position: AsioSamples::default(),
                sample_rate: 48_000.0,
                flags: 0,
                reserved: [0; 12],
            },
            time_code: AsioTimeCode {
                speed: 1.0,
                time_code_samples: AsioSamples::default(),
                flags: 0,
                future: [0; 64],
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsioCallbacks {
    pub buffer_switch: Option<unsafe extern "system" fn(i32, AsioBool)>,
    pub sample_rate_did_change: Option<unsafe extern "system" fn(f64)>,
    pub asio_message: Option<unsafe extern "system" fn(i32, i32, *mut c_void, *mut f64) -> i32>,
    pub buffer_switch_time_info:
        Option<unsafe extern "system" fn(*mut AsioTime, i32, AsioBool) -> *mut AsioTime>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsioClockSource {
    pub index: i32,
    pub associated_channel: i32,
    pub associated_group: i32,
    pub is_current_source: AsioBool,
    pub name: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsioChannelInfo {
    pub channel: i32,
    pub is_input: AsioBool,
    pub is_active: AsioBool,
    pub channel_group: i32,
    pub sample_type: AsioSampleType,
    pub name: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsioBufferInfo {
    pub is_input: AsioBool,
    pub channel_num: i32,
    pub buffers: [*mut c_void; 2],
}

/// Exact `IASIO` vtable matching Steinberg `common/iasiodrv.h`.
#[repr(C)]
pub struct IAsioVtbl {
    pub query_interface:
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32,
    pub add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    pub release: unsafe extern "system" fn(*mut c_void) -> u32,
    pub init: unsafe extern "system" fn(*mut c_void, *mut c_void) -> AsioBool,
    pub get_driver_name: unsafe extern "system" fn(*mut c_void, *mut c_char),
    pub get_driver_version: unsafe extern "system" fn(*mut c_void) -> i32,
    pub get_error_message: unsafe extern "system" fn(*mut c_void, *mut c_char),
    pub start: unsafe extern "system" fn(*mut c_void) -> AsioError,
    pub stop: unsafe extern "system" fn(*mut c_void) -> AsioError,
    pub get_channels: unsafe extern "system" fn(*mut c_void, *mut i32, *mut i32) -> AsioError,
    pub get_latencies: unsafe extern "system" fn(*mut c_void, *mut i32, *mut i32) -> AsioError,
    pub get_buffer_size:
        unsafe extern "system" fn(*mut c_void, *mut i32, *mut i32, *mut i32, *mut i32) -> AsioError,
    pub can_sample_rate: unsafe extern "system" fn(*mut c_void, f64) -> AsioError,
    pub get_sample_rate: unsafe extern "system" fn(*mut c_void, *mut f64) -> AsioError,
    pub set_sample_rate: unsafe extern "system" fn(*mut c_void, f64) -> AsioError,
    pub get_clock_sources:
        unsafe extern "system" fn(*mut c_void, *mut AsioClockSource, *mut i32) -> AsioError,
    pub set_clock_source: unsafe extern "system" fn(*mut c_void, i32) -> AsioError,
    pub get_sample_position:
        unsafe extern "system" fn(*mut c_void, *mut AsioSamples, *mut AsioTimeStamp) -> AsioError,
    pub get_channel_info: unsafe extern "system" fn(*mut c_void, *mut AsioChannelInfo) -> AsioError,
    pub create_buffers: unsafe extern "system" fn(
        *mut c_void,
        *mut AsioBufferInfo,
        i32,
        i32,
        *mut AsioCallbacks,
    ) -> AsioError,
    pub dispose_buffers: unsafe extern "system" fn(*mut c_void) -> AsioError,
    pub control_panel: unsafe extern "system" fn(*mut c_void) -> AsioError,
    pub future: unsafe extern "system" fn(*mut c_void, i32, *mut c_void) -> AsioError,
    pub output_ready: unsafe extern "system" fn(*mut c_void) -> AsioError,
}

pub fn write_c_buf(dst: &mut [u8], text: &str) {
    dst.fill(0);
    let max = dst.len().saturating_sub(1);
    let bytes = text.as_bytes();
    let n = bytes.len().min(max);
    dst[..n].copy_from_slice(&bytes[..n]);
}

const _: () = {
    assert!(std::mem::size_of::<AsioSamples>() == 8);
    assert!(std::mem::size_of::<AsioTimeInfo>() == 48);
    assert!(std::mem::size_of::<AsioTimeCode>() == 84);
    assert!(std::mem::size_of::<AsioTime>() == 148);
    assert!(std::mem::size_of::<AsioChannelInfo>() == 52);
    assert!(std::mem::size_of::<AsioClockSource>() == 48);
    assert!(std::mem::size_of::<AsioBufferInfo>() == 24);
};
