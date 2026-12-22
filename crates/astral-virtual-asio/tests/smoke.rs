//! End-to-end smoke tests for the registered `AstralAudio Virtual ASIO` COM DLL.
//!
//! Run explicitly (with `astral-app` closed so the SHM mapping is free):
//! `cargo test -p astral-virtual-asio --test smoke -- --ignored --test-threads=1 --nocapture`

#![cfg(windows)]

use astral_virtual_asio::{
    abi::*,
    shm::{CHANNELS, HostEndpoint},
};
use std::{
    ffi::{CStr, c_char, c_void},
    path::Path,
    ptr,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
use windows_sys::{
    Win32::{
        Foundation::{E_NOINTERFACE, S_OK},
        System::{
            Com::{
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
                CoUninitialize,
            },
            Registry::{
                HKEY, HKEY_CLASSES_ROOT, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ, RegCloseKey,
                RegOpenKeyExW, RegQueryValueExW,
            },
        },
    },
    core::GUID,
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn read_reg_sz(root: HKEY, subkey: &str, value_name: Option<&str>) -> Option<String> {
    let w_sub = wide(subkey);
    let mut key: HKEY = ptr::null_mut();
    if unsafe { RegOpenKeyExW(root, w_sub.as_ptr(), 0, KEY_READ, &mut key) } != 0 || key.is_null() {
        return None;
    }
    let w_name = value_name.map(wide);
    let mut ty = 0u32;
    let mut bytes = 0u32;
    let rc = unsafe {
        RegQueryValueExW(
            key,
            w_name.as_ref().map_or(ptr::null(), |v| v.as_ptr()),
            ptr::null(),
            &mut ty,
            ptr::null_mut(),
            &mut bytes,
        )
    };
    if rc != 0 || ty != REG_SZ || bytes < 2 {
        unsafe { RegCloseKey(key) };
        return None;
    }
    let mut buf = vec![0u16; (bytes as usize).div_ceil(2)];
    let rc = unsafe {
        RegQueryValueExW(
            key,
            w_name.as_ref().map_or(ptr::null(), |v| v.as_ptr()),
            ptr::null(),
            &mut ty,
            buf.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    unsafe { RegCloseKey(key) };
    if rc != 0 {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end]))
}

struct ComGuard;
impl ComGuard {
    fn init_sta() -> Self {
        let hr = unsafe { CoInitializeEx(ptr::null(), COINIT_APARTMENTTHREADED as u32) };
        assert!(hr >= 0, "CoInitializeEx(STA) failed: 0x{hr:08X}");
        Self
    }
}
impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

struct ComDriver {
    raw: *mut c_void,
    _com: ComGuard,
}

impl ComDriver {
    fn create() -> Self {
        let com = ComGuard::init_sta();
        let clsid: *const GUID = (&CLSID_ASTRAL_VIRTUAL_ASIO as *const Guid).cast();
        let mut raw = ptr::null_mut();
        let hr = unsafe {
            CoCreateInstance(
                clsid,
                ptr::null_mut(),
                CLSCTX_INPROC_SERVER,
                clsid,
                &mut raw,
            )
        };
        assert_eq!(hr, S_OK, "CoCreateInstance failed: 0x{hr:08X}");
        assert!(!raw.is_null());
        Self { raw, _com: com }
    }

    fn vtbl(&self) -> &IAsioVtbl {
        unsafe { &**self.raw.cast::<*const IAsioVtbl>() }
    }
}

impl Drop for ComDriver {
    fn drop(&mut self) {
        let refs = unsafe { (self.vtbl().release)(self.raw) };
        assert_eq!(refs, 0, "expected final COM refcount 0, got {refs}");
    }
}

#[test]
#[ignore = "requires registered astral_virtual_asio.dll via regsvr32"]
fn registered_com_activation_and_contract() {
    let asio_key = format!(r"SOFTWARE\ASIO\{DRIVER_NAME}");
    let clsid_str =
        read_reg_sz(HKEY_LOCAL_MACHINE, &asio_key, Some("CLSID")).expect("ASIO CLSID missing");
    assert_eq!(clsid_str, CLSID_STR);

    let inproc_key = format!(r"CLSID\{CLSID_STR}\InprocServer32");
    let dll_path =
        read_reg_sz(HKEY_CLASSES_ROOT, &inproc_key, None).expect("InprocServer32 path missing");
    assert!(
        Path::new(&dll_path).exists(),
        "registered DLL does not exist: {dll_path}"
    );
    let model = read_reg_sz(HKEY_CLASSES_ROOT, &inproc_key, Some("ThreadingModel"))
        .expect("ThreadingModel missing");
    assert_eq!(model, "Apartment");
    println!("Registry OK: {dll_path} (ThreadingModel={model})");

    let drv = ComDriver::create();
    let v = drv.vtbl();
    unsafe {
        // QueryInterface / AddRef / Release lifecycle.
        let mut qi_out = ptr::null_mut();
        assert_eq!(
            (v.query_interface)(drv.raw, &IID_IUNKNOWN, &mut qi_out),
            S_OK
        );
        assert_eq!(qi_out, drv.raw);
        assert_eq!((v.release)(qi_out), 1);

        let mut qi_clsid = ptr::null_mut();
        assert_eq!(
            (v.query_interface)(drv.raw, &CLSID_ASTRAL_VIRTUAL_ASIO, &mut qi_clsid),
            S_OK
        );
        assert_eq!(qi_clsid, drv.raw);
        assert_eq!((v.release)(qi_clsid), 1);

        let bogus = Guid {
            data1: 0xDEAD_BEEF,
            data2: 0,
            data3: 0,
            data4: [0; 8],
        };
        let mut qi_bad = ptr::null_mut();
        assert_eq!(
            (v.query_interface)(drv.raw, &bogus, &mut qi_bad),
            E_NOINTERFACE
        );
        assert!(qi_bad.is_null());
        assert_eq!((v.add_ref)(drv.raw), 2);
        assert_eq!((v.release)(drv.raw), 1);

        // IASIO contract methods.
        assert_eq!((v.init)(drv.raw, ptr::null_mut()), ASIO_TRUE);
        let mut name = [0 as c_char; K_ASIO_DRIVER_NAME_LEN];
        (v.get_driver_name)(drv.raw, name.as_mut_ptr());
        assert_eq!(CStr::from_ptr(name.as_ptr()).to_string_lossy(), DRIVER_NAME);
        assert_eq!((v.get_driver_version)(drv.raw), DRIVER_VERSION);

        let (mut ins, mut outs) = (0, 0);
        assert_eq!((v.get_channels)(drv.raw, &mut ins, &mut outs), ASE_OK);
        assert_eq!((ins, outs), (CHANNELS as i32, CHANNELS as i32));

        let (mut in_lat, mut out_lat) = (0, 0);
        assert_eq!(
            (v.get_latencies)(drv.raw, &mut in_lat, &mut out_lat),
            ASE_OK
        );
        assert!(in_lat > 0 && out_lat > 0);
        println!("Latencies: in={in_lat}, out={out_lat} frames");

        let (mut min, mut max, mut pref, mut gran) = (0, 0, 0, 0);
        assert_eq!(
            (v.get_buffer_size)(drv.raw, &mut min, &mut max, &mut pref, &mut gran),
            ASE_OK
        );
        assert_eq!((min, max, pref, gran), (64, 1024, 256, -1));

        assert_eq!((v.can_sample_rate)(drv.raw, 48_000.0), ASE_OK);
        assert_eq!((v.can_sample_rate)(drv.raw, 44_100.0), ASE_NO_CLOCK);
        let mut rate = 0.0;
        assert_eq!((v.get_sample_rate)(drv.raw, &mut rate), ASE_OK);
        assert_eq!(rate, 48_000.0);
        assert_eq!((v.set_sample_rate)(drv.raw, 48_000.0), ASE_OK);

        let mut clock = AsioClockSource {
            index: -1,
            associated_channel: 0,
            associated_group: 0,
            is_current_source: 0,
            name: [0; 32],
        };
        let mut num_clocks = 1;
        assert_eq!(
            (v.get_clock_sources)(drv.raw, &mut clock, &mut num_clocks),
            ASE_OK
        );
        assert_eq!(num_clocks, 1);
        assert_eq!(clock.is_current_source, ASIO_TRUE);
        assert_eq!((v.set_clock_source)(drv.raw, 0), ASE_OK);

        for is_input in [ASIO_TRUE, ASIO_FALSE] {
            for ch in 0..CHANNELS as i32 {
                let mut info = AsioChannelInfo {
                    channel: ch,
                    is_input,
                    is_active: -1,
                    channel_group: -1,
                    sample_type: -1,
                    name: [0; 32],
                };
                assert_eq!((v.get_channel_info)(drv.raw, &mut info), ASE_OK);
                assert_eq!(info.sample_type, ASIOST_FLOAT32_LSB);
                let label = CStr::from_ptr(info.name.as_ptr().cast::<c_char>()).to_string_lossy();
                let expected = if is_input == ASIO_TRUE {
                    format!("Astral In {}", ch + 1)
                } else {
                    format!("Astral Out {}", ch + 1)
                };
                assert_eq!(label, expected);
            }
        }
        assert_eq!(
            (v.future)(drv.raw, K_ASIO_CAN_TIME_INFO, ptr::null_mut()),
            ASE_SUCCESS
        );
        assert_eq!((v.output_ready)(drv.raw), ASE_OK);
    }
    println!("Contract OK");
}

struct SendPtr(*mut f32);
unsafe impl Send for SendPtr {}

static CB_COUNT: AtomicUsize = AtomicUsize::new(0);

fn daw_out_value(ch: usize) -> f32 {
    -((ch + 1) as f32) * 0.125
}

fn host_in_value(ch: usize, frame: usize) -> f32 {
    ((ch + 1) as f32) * 0.1 + 0.05 * ((frame as f32 * 0.1).sin())
}

unsafe extern "system" fn cb_sample_rate_changed(_rate: f64) {}

fn build_buffer_infos() -> Vec<AsioBufferInfo> {
    let mut infos = Vec::with_capacity(CHANNELS * 2);
    for is_input in [ASIO_TRUE, ASIO_FALSE] {
        for ch in 0..CHANNELS as i32 {
            infos.push(AsioBufferInfo {
                is_input,
                channel_num: ch,
                buffers: [ptr::null_mut(); 2],
            });
        }
    }
    infos
}

/// Separate wrapper storing both half pointers per channel so `bufferSwitch(0|1)` never assumes contiguous halves.
struct DualHalfState {
    frames: usize,
    use_time_info: bool,
    in_halves: [[SendPtr; 2]; CHANNELS],
    out_halves: [[SendPtr; 2]; CHANNELS],
    callbacks: usize,
    nonzero_in: [bool; CHANNELS],
    in_value_seen: [bool; CHANNELS],
    timestamps: Vec<Instant>,
    last_sample_pos: u64,
    time_info_seen: bool,
}

static DUAL_STATE: OnceLock<Mutex<DualHalfState>> = OnceLock::new();

fn dual_state() -> &'static Mutex<DualHalfState> {
    DUAL_STATE.get_or_init(|| {
        Mutex::new(DualHalfState {
            frames: 0,
            use_time_info: false,
            in_halves: std::array::from_fn(|_| {
                [SendPtr(ptr::null_mut()), SendPtr(ptr::null_mut())]
            }),
            out_halves: std::array::from_fn(|_| {
                [SendPtr(ptr::null_mut()), SendPtr(ptr::null_mut())]
            }),
            callbacks: 0,
            nonzero_in: [false; CHANNELS],
            in_value_seen: [false; CHANNELS],
            timestamps: Vec::new(),
            last_sample_pos: 0,
            time_info_seen: false,
        })
    })
}

fn handle_dual_switch(idx: i32, sample_pos: Option<u64>) {
    let Ok(mut st) = dual_state().lock() else {
        return;
    };
    let frames = st.frames;
    let half = (idx & 1) as usize;
    for ch in 0..CHANNELS {
        let p = st.in_halves[ch][half].0;
        if !p.is_null() {
            let slice = unsafe { std::slice::from_raw_parts(p, frames) };
            if slice.iter().any(|&s| s.abs() > 1e-4) {
                st.nonzero_in[ch] = true;
                let expected = (ch + 1) as f32 * 0.1;
                if slice.iter().any(|&s| (s - expected).abs() < 0.06) {
                    st.in_value_seen[ch] = true;
                }
            }
        }
        let op = st.out_halves[ch][half].0;
        if !op.is_null() {
            let slice = unsafe { std::slice::from_raw_parts_mut(op, frames) };
            slice.fill(daw_out_value(ch));
        }
    }
    if let Some(pos) = sample_pos {
        st.time_info_seen = true;
        st.last_sample_pos = pos;
    }
    st.callbacks += 1;
    st.timestamps.push(Instant::now());
    CB_COUNT.fetch_add(1, Ordering::Release);
}

unsafe extern "system" fn dual_buffer_switch(idx: i32, _direct: AsioBool) {
    handle_dual_switch(idx, None);
}

unsafe extern "system" fn dual_buffer_switch_time_info(
    params: *mut AsioTime,
    idx: i32,
    _direct: AsioBool,
) -> *mut AsioTime {
    let pos = if params.is_null() {
        None
    } else {
        unsafe {
            let sp = (*params).time_info.sample_position;
            Some((u64::from(sp.hi) << 32) | u64::from(sp.lo))
        }
    };
    handle_dual_switch(idx, pos);
    params
}

unsafe extern "system" fn dual_asio_message(
    selector: i32,
    _value: i32,
    _msg: *mut c_void,
    _opt: *mut f64,
) -> i32 {
    if selector == K_ASIO_SUPPORTS_TIME_INFO {
        return i32::from(
            dual_state()
                .lock()
                .map(|s| s.use_time_info)
                .unwrap_or(false),
        );
    }
    if selector == K_ASIO_ENGINE_VERSION {
        return 2;
    }
    0
}

fn setup_dual_state(infos: &[AsioBufferInfo], frames: usize, use_time_info: bool) {
    let mut st = dual_state().lock().expect("dual_state lock");
    st.frames = frames;
    st.use_time_info = use_time_info;
    st.callbacks = 0;
    st.nonzero_in = [false; CHANNELS];
    st.in_value_seen = [false; CHANNELS];
    st.timestamps.clear();
    st.last_sample_pos = 0;
    st.time_info_seen = false;
    CB_COUNT.store(0, Ordering::Release);
    for info in infos {
        let ch = info.channel_num as usize;
        if info.is_input == ASIO_TRUE {
            st.in_halves[ch] = [
                SendPtr(info.buffers[0].cast()),
                SendPtr(info.buffers[1].cast()),
            ];
        } else {
            st.out_halves[ch] = [
                SendPtr(info.buffers[0].cast()),
                SendPtr(info.buffers[1].cast()),
            ];
        }
    }
}

#[test]
#[ignore = "requires registered astral_virtual_asio.dll via regsvr32"]
fn registered_com_offline_host_safety() {
    let drv = ComDriver::create();
    let v = drv.vtbl();
    unsafe {
        assert_eq!((v.init)(drv.raw, ptr::null_mut()), ASIO_TRUE);
        let mut msg = [0 as c_char; K_ASIO_ERROR_MSG_LEN];
        (v.get_error_message)(drv.raw, msg.as_mut_ptr());
        let text = CStr::from_ptr(msg.as_ptr()).to_string_lossy().into_owned();
        println!("Offline getErrorMessage: {text:?}");
        assert!(
            text.contains("not running"),
            "unexpected offline msg: {text}"
        );

        let mut infos = build_buffer_infos();
        dual_state().lock().expect("lock").use_time_info = false;
        let mut cbs = AsioCallbacks {
            buffer_switch: Some(dual_buffer_switch),
            sample_rate_did_change: Some(cb_sample_rate_changed),
            asio_message: Some(dual_asio_message),
            buffer_switch_time_info: Some(dual_buffer_switch_time_info),
        };
        assert_eq!(
            (v.create_buffers)(
                drv.raw,
                infos.as_mut_ptr(),
                infos.len() as i32,
                256,
                &mut cbs
            ),
            ASE_OK
        );
        setup_dual_state(&infos, 256, false);
        assert_eq!((v.start)(drv.raw), ASE_OK);
        std::thread::sleep(Duration::from_millis(150));
        assert_eq!(CB_COUNT.load(Ordering::Acquire), 0);

        // All input halves must remain pure silence.
        for info in infos.iter().filter(|i| i.is_input == ASIO_TRUE) {
            for &ptr in &info.buffers {
                let s = std::slice::from_raw_parts(ptr.cast::<f32>(), 256);
                assert!(s.iter().all(|&x| x == 0.0));
            }
        }
        let t0 = Instant::now();
        assert_eq!((v.stop)(drv.raw), ASE_OK);
        assert_eq!((v.dispose_buffers)(drv.raw), ASE_OK);
        println!("Offline stop+dispose took {:?}", t0.elapsed());
    }
}

#[test]
#[ignore = "requires registered astral_virtual_asio.dll via regsvr32"]
fn registered_com_live_shm_round_trip_and_host_drop() {
    for (buffer_size, use_time_info) in [(128usize, false), (256usize, true), (512usize, true)] {
        let host_block = 256usize;
        let endpoint =
            HostEndpoint::create(48_000, host_block as u32).expect("create simulated HostEndpoint");
        let shared_host = Arc::new(Mutex::new(Some(endpoint)));

        let drv = ComDriver::create();
        let v = drv.vtbl();
        unsafe {
            assert_eq!((v.init)(drv.raw, ptr::null_mut()), ASIO_TRUE);
            let mut infos = build_buffer_infos();
            dual_state().lock().expect("lock").use_time_info = use_time_info;
            let mut cbs = AsioCallbacks {
                buffer_switch: Some(dual_buffer_switch),
                sample_rate_did_change: Some(cb_sample_rate_changed),
                asio_message: Some(dual_asio_message),
                buffer_switch_time_info: Some(dual_buffer_switch_time_info),
            };
            assert_eq!(
                (v.create_buffers)(
                    drv.raw,
                    infos.as_mut_ptr(),
                    infos.len() as i32,
                    buffer_size as i32,
                    &mut cbs
                ),
                ASE_OK
            );
            setup_dual_state(&infos, buffer_size, use_time_info);
            assert_eq!((v.start)(drv.raw), ASE_OK);
        }

        let stop_host = Arc::new(AtomicBool::new(false));
        let stop_flag = Arc::clone(&stop_host);
        let host_ref = Arc::clone(&shared_host);
        let daw_seen_by_host = Arc::new(Mutex::new([false; CHANNELS]));
        let daw_seen_flag = Arc::clone(&daw_seen_by_host);
        let host_thread = std::thread::spawn(move || {
            let period = Duration::from_secs_f64(host_block as f64 / 48_000.0);
            let mut next = Instant::now() + period;
            let mut frame_cursor = 0usize;
            let mut from_bufs: [Vec<f32>; CHANNELS] =
                std::array::from_fn(|_| vec![0.0_f32; host_block]);
            let mut to_bufs: [Vec<f32>; CHANNELS] =
                std::array::from_fn(|_| vec![0.0_f32; host_block]);
            while !stop_flag.load(Ordering::Acquire) {
                for (ch, buf) in from_bufs.iter_mut().enumerate() {
                    for (i, sample) in buf.iter_mut().enumerate() {
                        *sample = host_in_value(ch, frame_cursor + i);
                    }
                }
                let [f0, f1, f2, f3] = &from_bufs;
                let from_refs: [&[f32]; CHANNELS] = [f0, f1, f2, f3];
                let [t0, t1, t2, t3] = &mut to_bufs;
                let mut to_refs: [&mut [f32]; CHANNELS] = [t0, t1, t2, t3];
                let active = host_ref
                    .lock()
                    .expect("host lock")
                    .as_ref()
                    .is_some_and(|ep| ep.exchange(&from_refs, &mut to_refs, host_block));
                if active {
                    let mut seen = daw_seen_flag.lock().expect("seen lock");
                    for ch in 0..CHANNELS {
                        let expected = daw_out_value(ch);
                        if to_bufs[ch].iter().any(|&s| (s - expected).abs() < 1e-5) {
                            seen[ch] = true;
                        }
                    }
                }
                frame_cursor += host_block;
                let now = Instant::now();
                if next > now {
                    std::thread::sleep(next - now);
                }
                next += period;
            }
        });

        let wait_start = Instant::now();
        while CB_COUNT.load(Ordering::Acquire) < 12 && wait_start.elapsed() < Duration::from_secs(3)
        {
            std::thread::sleep(Duration::from_millis(5));
        }

        // Simulate host going offline mid-stream before stopping the DAW.
        let before_drop = CB_COUNT.load(Ordering::Acquire);
        shared_host.lock().expect("drop host").take();
        std::thread::sleep(Duration::from_millis(80));
        let after_drop = CB_COUNT.load(Ordering::Acquire);
        stop_host.store(true, Ordering::Release);
        let _ = host_thread.join();

        let t_stop = Instant::now();
        unsafe {
            assert_eq!((v.stop)(drv.raw), ASE_OK);
            assert_eq!((v.dispose_buffers)(drv.raw), ASE_OK);
        }
        let stop_ms = t_stop.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(
            after_drop, before_drop,
            "callbacks continued after host went offline"
        );

        let st = dual_state().lock().expect("dual_state lock");
        let intervals_ms: Vec<f64> = st
            .timestamps
            .windows(2)
            .map(|w| (w[1] - w[0]).as_secs_f64() * 1000.0)
            .collect();
        let mut sorted = intervals_ms.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let med = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
        let min = sorted.first().copied().unwrap_or(0.0);
        let max = sorted.last().copied().unwrap_or(0.0);
        let seen = *daw_seen_by_host.lock().expect("seen lock");
        println!(
            "buf={buffer_size} time_info={use_time_info} cbs={before_drop} (total={}) med={med:.2}ms min={min:.2}ms max={max:.2}ms stop={stop_ms:.2}ms in_ok={:?} daw_out_ok={seen:?}",
            st.callbacks, st.in_value_seen
        );
        assert!(
            before_drop >= 6,
            "expected >= 6 callbacks for buf={buffer_size}, got {before_drop}"
        );
        assert!(
            st.nonzero_in.iter().all(|&x| x) && st.in_value_seen.iter().all(|&x| x),
            "DAW did not receive expected samples on all 4 inputs: nonzero={:?} match={:?}",
            st.nonzero_in,
            st.in_value_seen
        );
        assert!(
            seen.iter().all(|&x| x),
            "host did not receive DAW output on all 4 channels: {seen:?}"
        );
        if use_time_info {
            assert!(st.time_info_seen && st.last_sample_pos > 0);
        }
    }
}
