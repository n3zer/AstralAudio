//! `IASIO` driver implementation backed by `shm::DawEndpoint`.

use crate::{
    abi::*,
    shm::{
        CHANNELS, DEFAULT_SAMPLE_RATE, DawEndpoint, MAX_BUFFER_SIZE, MIN_BUFFER_SIZE,
        PREFERRED_BUFFER_SIZE, is_supported_buffer_size,
    },
};
use std::{
    ffi::{c_char, c_void},
    ptr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering, fence},
    },
    thread::{self, JoinHandle},
};

struct ActiveBuffer {
    is_input: bool,
    channel: usize,
    halves: [Box<[f32]>; 2],
}

impl ActiveBuffer {
    fn new(is_input: bool, channel: usize, frames: usize) -> Self {
        Self {
            is_input,
            channel,
            halves: [
                vec![0.0_f32; frames].into_boxed_slice(),
                vec![0.0_f32; frames].into_boxed_slice(),
            ],
        }
    }
}

struct WorkerState {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

struct DriverState {
    error_message: String,
    sample_rate: f64,
    buffer_size: usize,
    buffers: Vec<ActiveBuffer>,
    callbacks: Option<AsioCallbacks>,
    time_info_mode: bool,
    sample_pos: Arc<AtomicU64>,
    timestamp_ns: Arc<AtomicU64>,
    daw: Option<Arc<DawEndpoint>>,
    worker: Option<WorkerState>,
}

impl Default for DriverState {
    fn default() -> Self {
        Self {
            error_message: String::new(),
            sample_rate: f64::from(DEFAULT_SAMPLE_RATE),
            buffer_size: PREFERRED_BUFFER_SIZE as usize,
            buffers: Vec::new(),
            callbacks: None,
            time_info_mode: false,
            sample_pos: Arc::new(AtomicU64::new(0)),
            timestamp_ns: Arc::new(AtomicU64::new(0)),
            daw: None,
            worker: None,
        }
    }
}

impl DriverState {
    fn host_rate(&self) -> f64 {
        #[cfg(windows)]
        if let Some(ref daw) = self.daw {
            let r = daw.view().header().sample_rate.load(Ordering::Acquire);
            if r > 0 {
                return f64::from(r);
            }
        }
        self.sample_rate
    }

    fn host_block(&self) -> i32 {
        #[cfg(windows)]
        if let Some(ref daw) = self.daw {
            let b = daw.view().header().buffer_size.load(Ordering::Acquire);
            if b > 0 {
                return b as i32;
            }
        }
        PREFERRED_BUFFER_SIZE as i32
    }

    fn stop_worker(&mut self) {
        if let Some(mut worker) = self.worker.take() {
            worker.stop.store(true, Ordering::Release);
            if let Some(handle) = worker.handle.take() {
                let _ = handle.join();
            }
        }
        #[cfg(windows)]
        if let Some(ref daw) = self.daw {
            daw.set_daw_active(false, self.buffer_size as u32);
        }
    }

    fn dispose_buffers(&mut self) {
        self.stop_worker();
        self.buffers.clear();
        self.callbacks = None;
        self.time_info_mode = false;
    }
}

#[cfg(windows)]
fn monotonic_ns() -> u64 {
    use windows_sys::Win32::System::Performance::{
        QueryPerformanceCounter, QueryPerformanceFrequency,
    };
    let mut freq = 0i64;
    let mut count = 0i64;
    unsafe {
        if QueryPerformanceFrequency(&mut freq) == 0 || freq <= 0 {
            return 0;
        }
        QueryPerformanceCounter(&mut count);
    }
    ((count as i128 * 1_000_000_000) / freq as i128).max(0) as u64
}

#[cfg(not(windows))]
fn monotonic_ns() -> u64 {
    0
}

struct SendBufferPtr(*mut f32);
unsafe impl Send for SendBufferPtr {}

struct SendHalfPair {
    is_input: bool,
    channel: usize,
    halves: [SendBufferPtr; 2],
}

#[repr(C)]
pub struct VirtualAsioDriver {
    vtbl: *const IAsioVtbl,
    refs: AtomicU32,
    state: Mutex<DriverState>,
}

static IASIO_VTBL: IAsioVtbl = IAsioVtbl {
    query_interface,
    add_ref,
    release,
    init,
    get_driver_name,
    get_driver_version,
    get_error_message,
    start,
    stop,
    get_channels,
    get_latencies,
    get_buffer_size,
    can_sample_rate,
    get_sample_rate,
    set_sample_rate,
    get_clock_sources,
    set_clock_source,
    get_sample_position,
    get_channel_info,
    create_buffers,
    dispose_buffers,
    control_panel,
    future,
    output_ready,
};

#[cfg(feature = "dll")]
fn bump_objects(delta: isize) {
    if delta > 0 {
        crate::com::ACTIVE_OBJECTS.fetch_add(delta as usize, Ordering::Relaxed);
    } else {
        crate::com::ACTIVE_OBJECTS.fetch_sub((-delta) as usize, Ordering::Relaxed);
    }
}

#[cfg(not(feature = "dll"))]
fn bump_objects(_delta: isize) {}

impl VirtualAsioDriver {
    pub fn new_raw() -> *mut Self {
        bump_objects(1);
        Box::into_raw(Box::new(Self {
            vtbl: &IASIO_VTBL,
            refs: AtomicU32::new(1),
            state: Mutex::new(DriverState::default()),
        }))
    }
}

impl Drop for VirtualAsioDriver {
    fn drop(&mut self) {
        if let Ok(mut st) = self.state.lock() {
            st.dispose_buffers();
        }
        bump_objects(-1);
    }
}

unsafe fn driver<'a>(this: *mut c_void) -> &'a VirtualAsioDriver {
    unsafe { &*this.cast::<VirtualAsioDriver>() }
}

unsafe extern "system" fn query_interface(
    this: *mut c_void,
    riid: *const Guid,
    out: *mut *mut c_void,
) -> i32 {
    if out.is_null() {
        return -2147467261; // E_POINTER
    }
    unsafe { *out = ptr::null_mut() };
    if riid.is_null() {
        return -2147467262; // E_NOINTERFACE
    }
    let iid = unsafe { *riid };
    if iid == IID_IUNKNOWN || iid == CLSID_ASTRAL_VIRTUAL_ASIO {
        unsafe {
            add_ref(this);
            *out = this;
        }
        return 0; // S_OK
    }
    -2147467262 // E_NOINTERFACE
}

unsafe extern "system" fn add_ref(this: *mut c_void) -> u32 {
    let drv = unsafe { driver(this) };
    drv.refs.fetch_add(1, Ordering::Relaxed) + 1
}

unsafe extern "system" fn release(this: *mut c_void) -> u32 {
    let drv = unsafe { driver(this) };
    let prev = drv.refs.fetch_sub(1, Ordering::Release);
    if prev == 1 {
        fence(Ordering::Acquire);
        unsafe { drop(Box::from_raw(this.cast::<VirtualAsioDriver>())) };
    }
    prev - 1
}

unsafe extern "system" fn init(this: *mut c_void, _sys_handle: *mut c_void) -> AsioBool {
    let drv = unsafe { driver(this) };
    let Ok(mut st) = drv.state.lock() else {
        return ASIO_FALSE;
    };
    match DawEndpoint::open() {
        Ok(daw) => {
            #[cfg(windows)]
            {
                let rate = daw.view().header().sample_rate.load(Ordering::Acquire);
                if rate > 0 {
                    st.sample_rate = f64::from(rate);
                }
            }
            st.daw = Some(Arc::new(daw));
            st.error_message.clear();
        }
        Err(_) => {
            // Keep driver initializable so DAWs show a clear status message instead of failing hard.
            st.daw = None;
            st.error_message =
                "AstralAudio host is not running; start AstralAudio for live audio".into();
        }
    }
    ASIO_TRUE
}

unsafe extern "system" fn get_driver_name(_this: *mut c_void, name: *mut c_char) {
    if name.is_null() {
        return;
    }
    let slice =
        unsafe { std::slice::from_raw_parts_mut(name.cast::<u8>(), K_ASIO_DRIVER_NAME_LEN) };
    write_c_buf(slice, DRIVER_NAME);
}

unsafe extern "system" fn get_driver_version(_this: *mut c_void) -> i32 {
    DRIVER_VERSION
}

unsafe extern "system" fn get_error_message(this: *mut c_void, string: *mut c_char) {
    if string.is_null() {
        return;
    }
    let drv = unsafe { driver(this) };
    let msg = drv
        .state
        .lock()
        .map(|s| s.error_message.clone())
        .unwrap_or_default();
    let slice =
        unsafe { std::slice::from_raw_parts_mut(string.cast::<u8>(), K_ASIO_ERROR_MSG_LEN) };
    write_c_buf(slice, &msg);
}

unsafe extern "system" fn start(this: *mut c_void) -> AsioError {
    let drv = unsafe { driver(this) };
    let Ok(mut st) = drv.state.lock() else {
        return ASE_INVALID_MODE;
    };
    if st.worker.is_some() {
        return ASE_OK;
    }
    let Some(callbacks) = st.callbacks else {
        st.error_message = "createBuffers must be called before start".into();
        return ASE_INVALID_MODE;
    };
    if st.daw.is_none()
        && let Ok(daw) = DawEndpoint::open()
    {
        st.daw = Some(Arc::new(daw));
        st.error_message.clear();
    }
    let buf_size = st.buffer_size;
    let time_info_mode = st.time_info_mode;
    let rate = st.host_rate();
    st.sample_rate = rate;
    st.sample_pos.store(0, Ordering::Release);
    st.timestamp_ns.store(monotonic_ns(), Ordering::Release);

    let pairs: Vec<SendHalfPair> = st
        .buffers
        .iter_mut()
        .map(|b| SendHalfPair {
            is_input: b.is_input,
            channel: b.channel,
            halves: [
                SendBufferPtr(b.halves[0].as_mut_ptr()),
                SendBufferPtr(b.halves[1].as_mut_ptr()),
            ],
        })
        .collect();
    let daw = st.daw.as_ref().map(Arc::clone);
    #[cfg(windows)]
    if let Some(ref endpoint) = daw {
        endpoint.set_daw_active(true, buf_size as u32);
    }

    let stop = Arc::new(AtomicBool::new(false));
    let stop_flag = Arc::clone(&stop);
    let sample_pos = Arc::clone(&st.sample_pos);
    let timestamp_ns = Arc::clone(&st.timestamp_ns);
    let handle = thread::Builder::new()
        .name("virtual-asio-worker".into())
        .spawn(move || {
            let mut toggle = 0usize;
            let mut time = AsioTime::default();
            // Preallocate pointer vectors once before entering the callback loop.
            let mut in_ptrs: Vec<*mut f32> = vec![ptr::null_mut(); CHANNELS];
            let mut out_ptrs: Vec<*const f32> = vec![ptr::null(); CHANNELS];
            let zero_in = vec![0.0_f32; buf_size];
            while !stop_flag.load(Ordering::Acquire) {
                #[cfg(windows)]
                let ready = if let Some(ref endpoint) = daw {
                    let signaled = endpoint.wait_block(100);
                    if stop_flag.load(Ordering::Acquire) {
                        break;
                    }
                    let view = endpoint.view();
                    let alive = view.header().host_alive.load(Ordering::Acquire) != 0;
                    alive && (signaled || view.from_host_available() >= buf_size)
                } else {
                    thread::sleep(std::time::Duration::from_millis(50));
                    false
                };
                #[cfg(not(windows))]
                let ready = {
                    thread::sleep(std::time::Duration::from_millis(50));
                    false
                };

                if !ready {
                    // When host is stopped/offline, silence input halves without spinning or crashing.
                    for p in &pairs {
                        if p.is_input {
                            unsafe {
                                ptr::write_bytes(p.halves[toggle & 1].0, 0, buf_size);
                            }
                        }
                    }
                    continue;
                }

                #[cfg(windows)]
                if let Some(ref endpoint) = daw {
                    let view = endpoint.view();
                    while !stop_flag.load(Ordering::Acquire)
                        && view.from_host_available() >= buf_size
                    {
                        let idx = (toggle & 1) as i32;
                        in_ptrs.fill(ptr::null_mut());
                        out_ptrs.fill(ptr::null());
                        for p in &pairs {
                            if p.channel < CHANNELS {
                                if p.is_input {
                                    in_ptrs[p.channel] = p.halves[idx as usize].0;
                                } else {
                                    out_ptrs[p.channel] = p.halves[idx as usize].0;
                                }
                            }
                        }
                        let mut in_slices: [&mut [f32]; CHANNELS] = std::array::from_fn(|ch| {
                            if in_ptrs[ch].is_null() {
                                &mut []
                            } else {
                                unsafe { std::slice::from_raw_parts_mut(in_ptrs[ch], buf_size) }
                            }
                        });
                        view.read_from_host(&mut in_slices, buf_size);

                        let pos = sample_pos.load(Ordering::Relaxed);
                        let now_ns = monotonic_ns();
                        timestamp_ns.store(now_ns, Ordering::Release);
                        if time_info_mode && let Some(cb) = callbacks.buffer_switch_time_info {
                            time.time_info.sample_position = AsioSamples::from_u64(pos);
                            time.time_info.system_time = AsioSamples::from_u64(now_ns);
                            time.time_info.sample_rate = rate;
                            time.time_info.flags = K_SYSTEM_TIME_VALID
                                | K_SAMPLE_POSITION_VALID
                                | K_SAMPLE_RATE_VALID
                                | K_SPEED_VALID;
                            unsafe { cb(&mut time, idx, ASIO_FALSE) };
                        } else if let Some(cb) = callbacks.buffer_switch {
                            unsafe { cb(idx, ASIO_FALSE) };
                        }

                        let out_slices: [&[f32]; CHANNELS] = std::array::from_fn(|ch| {
                            if out_ptrs[ch].is_null() {
                                &zero_in[..buf_size]
                            } else {
                                unsafe { std::slice::from_raw_parts(out_ptrs[ch], buf_size) }
                            }
                        });
                        view.write_to_host(&out_slices, buf_size);
                        sample_pos.store(pos + buf_size as u64, Ordering::Release);
                        toggle = toggle.wrapping_add(1);
                    }
                }
            }
        });
    match handle {
        Ok(h) => {
            st.worker = Some(WorkerState {
                stop,
                handle: Some(h),
            });
            ASE_OK
        }
        Err(_) => {
            st.error_message = "Failed to spawn virtual ASIO worker thread".into();
            ASE_NO_MEMORY
        }
    }
}

unsafe extern "system" fn stop(this: *mut c_void) -> AsioError {
    let drv = unsafe { driver(this) };
    if let Ok(mut st) = drv.state.lock() {
        st.stop_worker();
    }
    ASE_OK
}

unsafe extern "system" fn get_channels(
    _this: *mut c_void,
    num_in: *mut i32,
    num_out: *mut i32,
) -> AsioError {
    if num_in.is_null() || num_out.is_null() {
        return ASE_INVALID_PARAMETER;
    }
    unsafe {
        *num_in = CHANNELS as i32;
        *num_out = CHANNELS as i32;
    }
    ASE_OK
}

unsafe extern "system" fn get_latencies(
    this: *mut c_void,
    in_lat: *mut i32,
    out_lat: *mut i32,
) -> AsioError {
    if in_lat.is_null() || out_lat.is_null() {
        return ASE_INVALID_PARAMETER;
    }
    let drv = unsafe { driver(this) };
    let (buf, host) = drv
        .state
        .lock()
        .map(|s| (s.buffer_size as i32, s.host_block()))
        .unwrap_or((PREFERRED_BUFFER_SIZE as i32, PREFERRED_BUFFER_SIZE as i32));
    unsafe {
        *in_lat = buf + host;
        *out_lat = buf + host;
    }
    ASE_OK
}

unsafe extern "system" fn get_buffer_size(
    _this: *mut c_void,
    min: *mut i32,
    max: *mut i32,
    preferred: *mut i32,
    granularity: *mut i32,
) -> AsioError {
    if min.is_null() || max.is_null() || preferred.is_null() || granularity.is_null() {
        return ASE_INVALID_PARAMETER;
    }
    unsafe {
        *min = MIN_BUFFER_SIZE as i32;
        *max = MAX_BUFFER_SIZE as i32;
        *preferred = PREFERRED_BUFFER_SIZE as i32;
        *granularity = -1; // powers of two
    }
    ASE_OK
}

unsafe extern "system" fn can_sample_rate(this: *mut c_void, sample_rate: f64) -> AsioError {
    let drv = unsafe { driver(this) };
    let expected = drv
        .state
        .lock()
        .map(|s| s.host_rate())
        .unwrap_or(f64::from(DEFAULT_SAMPLE_RATE));
    if (sample_rate - expected).abs() < 1.0 {
        ASE_OK
    } else {
        ASE_NO_CLOCK
    }
}

unsafe extern "system" fn get_sample_rate(this: *mut c_void, sample_rate: *mut f64) -> AsioError {
    if sample_rate.is_null() {
        return ASE_INVALID_PARAMETER;
    }
    let drv = unsafe { driver(this) };
    let rate = drv
        .state
        .lock()
        .map(|s| s.host_rate())
        .unwrap_or(f64::from(DEFAULT_SAMPLE_RATE));
    unsafe { *sample_rate = rate };
    ASE_OK
}

unsafe extern "system" fn set_sample_rate(this: *mut c_void, sample_rate: f64) -> AsioError {
    let drv = unsafe { driver(this) };
    let Ok(mut st) = drv.state.lock() else {
        return ASE_INVALID_MODE;
    };
    if (sample_rate - st.host_rate()).abs() < 1.0 {
        st.sample_rate = st.host_rate();
        ASE_OK
    } else {
        ASE_NO_CLOCK
    }
}

unsafe extern "system" fn get_clock_sources(
    _this: *mut c_void,
    clocks: *mut AsioClockSource,
    num_sources: *mut i32,
) -> AsioError {
    if num_sources.is_null() {
        return ASE_INVALID_PARAMETER;
    }
    let cap = unsafe { *num_sources };
    unsafe { *num_sources = 1 };
    if !clocks.is_null() && cap >= 1 {
        let slot = unsafe { &mut *clocks };
        slot.index = 0;
        slot.associated_channel = -1;
        slot.associated_group = -1;
        slot.is_current_source = ASIO_TRUE;
        write_c_buf(&mut slot.name, "AstralAudio Host Clock");
    }
    ASE_OK
}

unsafe extern "system" fn set_clock_source(_this: *mut c_void, reference: i32) -> AsioError {
    if reference == 0 {
        ASE_OK
    } else {
        ASE_INVALID_PARAMETER
    }
}

unsafe extern "system" fn get_sample_position(
    this: *mut c_void,
    s_pos: *mut AsioSamples,
    t_stamp: *mut AsioTimeStamp,
) -> AsioError {
    if s_pos.is_null() || t_stamp.is_null() {
        return ASE_INVALID_PARAMETER;
    }
    let drv = unsafe { driver(this) };
    let Ok(st) = drv.state.lock() else {
        return ASE_SP_NOT_ADVANCING;
    };
    unsafe {
        *s_pos = AsioSamples::from_u64(st.sample_pos.load(Ordering::Acquire));
        *t_stamp = AsioSamples::from_u64(st.timestamp_ns.load(Ordering::Acquire));
    }
    if st.worker.is_some() {
        ASE_OK
    } else {
        ASE_SP_NOT_ADVANCING
    }
}

unsafe extern "system" fn get_channel_info(
    this: *mut c_void,
    info: *mut AsioChannelInfo,
) -> AsioError {
    if info.is_null() {
        return ASE_INVALID_PARAMETER;
    }
    let slot = unsafe { &mut *info };
    if slot.channel < 0 || slot.channel as usize >= CHANNELS {
        return ASE_INVALID_PARAMETER;
    }
    let drv = unsafe { driver(this) };
    let active = drv
        .state
        .lock()
        .map(|s| {
            s.buffers
                .iter()
                .any(|b| b.is_input == (slot.is_input != 0) && b.channel == slot.channel as usize)
        })
        .unwrap_or(false);
    slot.is_active = if active { ASIO_TRUE } else { ASIO_FALSE };
    slot.channel_group = 0;
    slot.sample_type = ASIOST_FLOAT32_LSB;
    let label = if slot.is_input != 0 {
        format!("Astral In {}", slot.channel + 1)
    } else {
        format!("Astral Out {}", slot.channel + 1)
    };
    write_c_buf(&mut slot.name, &label);
    ASE_OK
}

unsafe extern "system" fn create_buffers(
    this: *mut c_void,
    buffer_infos: *mut AsioBufferInfo,
    num_channels: i32,
    buffer_size: i32,
    callbacks: *mut AsioCallbacks,
) -> AsioError {
    if buffer_infos.is_null() || callbacks.is_null() || num_channels < 0 || buffer_size <= 0 {
        return ASE_INVALID_PARAMETER;
    }
    if !is_supported_buffer_size(buffer_size as u32) {
        return ASE_INVALID_MODE;
    }
    let drv = unsafe { driver(this) };
    let Ok(mut st) = drv.state.lock() else {
        return ASE_INVALID_MODE;
    };
    st.dispose_buffers();
    let infos = unsafe { std::slice::from_raw_parts_mut(buffer_infos, num_channels as usize) };
    let mut buffers = Vec::with_capacity(infos.len());
    for info in infos.iter_mut() {
        if info.channel_num < 0 || info.channel_num as usize >= CHANNELS {
            return ASE_INVALID_MODE;
        }
        let mut buf = ActiveBuffer::new(
            info.is_input != 0,
            info.channel_num as usize,
            buffer_size as usize,
        );
        info.buffers[0] = buf.halves[0].as_mut_ptr().cast();
        info.buffers[1] = buf.halves[1].as_mut_ptr().cast();
        buffers.push(buf);
    }
    let cb = unsafe { *callbacks };
    let mut time_info_mode = false;
    if let Some(msg) = cb.asio_message {
        let supported = unsafe {
            msg(
                K_ASIO_SELECTOR_SUPPORTED,
                K_ASIO_ENGINE_VERSION,
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        let _ = supported;
        time_info_mode = unsafe {
            msg(
                K_ASIO_SUPPORTS_TIME_INFO,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
            )
        } == 1;
    }
    st.buffer_size = buffer_size as usize;
    st.buffers = buffers;
    st.callbacks = Some(cb);
    st.time_info_mode = time_info_mode;
    ASE_OK
}

unsafe extern "system" fn dispose_buffers(this: *mut c_void) -> AsioError {
    let drv = unsafe { driver(this) };
    if let Ok(mut st) = drv.state.lock() {
        st.dispose_buffers();
    }
    ASE_OK
}

unsafe extern "system" fn control_panel(_this: *mut c_void) -> AsioError {
    ASE_NOT_PRESENT
}

unsafe extern "system" fn future(
    _this: *mut c_void,
    selector: i32,
    _opt: *mut c_void,
) -> AsioError {
    if selector == K_ASIO_CAN_TIME_INFO {
        ASE_SUCCESS
    } else {
        ASE_INVALID_PARAMETER
    }
}

unsafe extern "system" fn output_ready(_this: *mut c_void) -> AsioError {
    ASE_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn driver_handles_offline_host_gracefully() {
        let raw = VirtualAsioDriver::new_raw().cast::<c_void>();
        unsafe {
            assert_eq!(init(raw, ptr::null_mut()), ASIO_TRUE);
            let mut ins = 0;
            let mut outs = 0;
            assert_eq!(get_channels(raw, &mut ins, &mut outs), ASE_OK);
            assert_eq!((ins, outs), (CHANNELS as i32, CHANNELS as i32));

            let (mut min, mut max, mut pref, mut gran) = (0, 0, 0, 0);
            assert_eq!(
                get_buffer_size(raw, &mut min, &mut max, &mut pref, &mut gran),
                ASE_OK
            );
            assert_eq!((min, max, pref, gran), (64, 1024, 256, -1));
            assert_eq!(can_sample_rate(raw, 48_000.0), ASE_OK);
            assert_eq!(can_sample_rate(raw, 96_000.0), ASE_NO_CLOCK);
            assert_eq!(
                future(raw, K_ASIO_CAN_TIME_INFO, ptr::null_mut()),
                ASE_SUCCESS
            );
            assert_eq!(future(raw, 999, ptr::null_mut()), ASE_INVALID_PARAMETER);
            assert_eq!(output_ready(raw), ASE_OK);

            let mut msg = [0 as c_char; K_ASIO_ERROR_MSG_LEN];
            get_error_message(raw, msg.as_mut_ptr());
            let text = std::ffi::CStr::from_ptr(msg.as_ptr()).to_string_lossy();
            assert!(text.contains("not running") || text.is_empty());

            let mut name = [0 as c_char; K_ASIO_DRIVER_NAME_LEN];
            get_driver_name(raw, name.as_mut_ptr());
            assert_eq!(
                std::ffi::CStr::from_ptr(name.as_ptr()).to_string_lossy(),
                DRIVER_NAME
            );
            assert_eq!(release(raw), 0);
        }
    }
}
