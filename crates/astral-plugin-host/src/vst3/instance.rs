use super::{Result, Vst3Error, check, module::Module};
use crate::{Parameter, PluginInfo};
use ::vst3::{
    Class, ComPtr, ComWrapper,
    Steinberg::{Vst::*, *},
};
use std::{ffi::c_void, ptr, rc::Rc};

// SDK enums are unsigned on Unix and signed on Windows. VST method arguments are signed.
type EnumValue = MediaTypes;
pub(super) const fn signed(value: EnumValue) -> i32 {
    i32::from_ne_bytes(value.to_ne_bytes())
}

use super::edits::Edits;
use std::sync::{Arc, OnceLock};
#[derive(Default)]
struct Host {
    edits: Arc<OnceLock<Edits>>,
    editor_messages: bool,
}
impl Class for Host {
    type Interfaces = (IHostApplication, IComponentHandler);
}
impl IHostApplicationTrait for Host {
    unsafe fn getName(&self, name: *mut String128) -> tresult {
        if name.is_null() {
            return kInvalidArgument;
        }
        let mut text = [0; 128];
        for (to, ch) in text.iter_mut().zip("AstralAudio".encode_utf16()) {
            *to = ch;
        }
        unsafe { name.write(text) };
        kResultOk
    }
    unsafe fn createInstance(
        &self,
        cid: *mut TUID,
        iid: *mut TUID,
        obj: *mut *mut c_void,
    ) -> tresult {
        use super::message::{Attributes, Message};
        if obj.is_null() {
            return kInvalidArgument;
        }
        unsafe { obj.write(ptr::null_mut()) }
        if cid.is_null() || iid.is_null() {
            return kInvalidArgument;
        }
        // Message construction allocates. Only the dedicated editor owns
        // a control-thread message loop, never the playback processor.
        if !self.editor_messages {
            return kNoInterface;
        }
        let (class, interface) = unsafe { (*cid, *iid) };
        let result = if class == IMessage_iid && interface == IMessage_iid {
            ComWrapper::new(Message::default())
                .to_com_ptr::<IMessage>()
                .map(|p| p.into_raw().cast())
        } else if class == IAttributeList_iid && interface == IAttributeList_iid {
            ComWrapper::new(Attributes::default())
                .to_com_ptr::<IAttributeList>()
                .map(|p| p.into_raw().cast())
        } else {
            None
        };
        let Some(p) = result else { return kNoInterface };
        unsafe { obj.write(p) }
        kResultOk
    }
}
impl IComponentHandlerTrait for Host {
    unsafe fn beginEdit(&self, _: u32) -> tresult {
        kResultOk
    }
    unsafe fn performEdit(&self, id: u32, value: f64) -> tresult {
        self.edits
            .get()
            .map_or(kNotImplemented, |edits| edits.record(id, value))
    }
    unsafe fn endEdit(&self, _: u32) -> tresult {
        kResultOk
    }
    unsafe fn restartComponent(&self, flags: i32) -> tresult {
        self.edits
            .get()
            .map_or(kNotImplemented, |edits| edits.restart(flags))
    }
}

const AUDIO: i32 = signed(MediaTypes_::kAudio);
const INPUT: i32 = signed(BusDirections_::kInput);
const OUTPUT: i32 = signed(BusDirections_::kOutput);
pub(super) const MODE: i32 = signed(ProcessModes_::kRealtime);
pub(super) const SAMPLE: i32 = signed(SymbolicSampleSizes_::kSample32);

struct Controller {
    edit: ComPtr<IEditController>,
    separate: bool,
    connections: Option<(ComPtr<IConnectionPoint>, ComPtr<IConnectionPoint>)>,
}
impl Drop for Controller {
    fn drop(&mut self) {
        unsafe {
            if let Some((a, b)) = self.connections.take() {
                a.disconnect(b.as_ptr());
                b.disconnect(a.as_ptr());
            }
            self.edit.setComponentHandler(ptr::null_mut());
            if self.separate {
                self.edit.terminate();
            }
        }
    }
}

pub(super) struct Instance {
    controller: Option<Controller>,
    pub processor: ComPtr<IAudioProcessor>,
    component: ComPtr<IComponent>,
    host: ComPtr<IHostApplication>,
    edits: Arc<OnceLock<Edits>>,
    active: bool,
    // Fields drop in declaration order. The library must outlive every interface.
    pub module: Rc<Module>,
}

#[cfg(windows)]
#[derive(Default)]
pub(super) struct EditorOptions<'a> {
    pub owner: Option<isize>,
    pub window: Option<&'a crate::window::WindowSlot>,
    pub close: Option<&'a std::sync::atomic::AtomicBool>,
}

impl Instance {
    pub fn new(module: Rc<Module>, id: Option<&str>) -> Result<(Self, PluginInfo)> {
        Self::with_host(module, id, Host::default())
    }
    #[cfg(windows)]
    pub fn editor_copy(&self, id: &str, state: super::Vst3State) -> Result<Self> {
        let mut editor = Self::for_editor(Rc::clone(&self.module), Some(id))?;
        editor.set_state(state)?;
        Ok(editor)
    }
    pub fn for_editor(module: Rc<Module>, id: Option<&str>) -> Result<Self> {
        let (editor, _) = Self::with_host(
            module,
            id,
            Host {
                editor_messages: true,
                ..Host::default()
            },
        )?;
        editor.init_edits(&editor.parameters());
        Ok(editor)
    }
    fn with_host(module: Rc<Module>, id: Option<&str>, host: Host) -> Result<(Self, PluginInfo)> {
        let (cid, info) = module
            .classes()
            .into_iter()
            .find(|(_, p)| id.is_none_or(|s| s.eq_ignore_ascii_case(&p.id)))
            .ok_or(Vst3Error::Missing)?;
        let component = module.create::<IComponent>(&cid)?;
        let edits = Arc::clone(&host.edits);
        let host = ComWrapper::new(host)
            .to_com_ptr::<IHostApplication>()
            .ok_or(Vst3Error::Missing)?;
        let processor = component
            .cast::<IAudioProcessor>()
            .ok_or(Vst3Error::Missing)?;
        unsafe {
            check(
                component.initialize(host.as_ptr().cast()),
                "component initialize",
            )?;
        }
        let mut instance = Self {
            controller: None,
            component,
            processor,
            host,
            edits,
            active: false,
            module,
        };
        instance.controller = instance.controller()?;
        Ok((instance, info))
    }

    fn controller(&self) -> Result<Option<Controller>> {
        // A combined controller shares the component's initialize/terminate pair.
        unsafe {
            let mut cid = [0; 16];
            let (edit, separate) = if let Some(edit) = self.component.cast::<IEditController>() {
                (edit, false)
            } else if self.component.getControllerClassId(&mut cid) == kResultOk && cid != [0; 16] {
                let edit = self.module.create::<IEditController>(&cid)?;
                check(
                    edit.initialize(self.host.as_ptr().cast()),
                    "controller initialize",
                )?;
                (edit, true)
            } else {
                return Ok(None);
            };
            let mut ctrl = Controller {
                edit,
                separate,
                connections: None,
            };
            let handler = self
                .host
                .cast::<IComponentHandler>()
                .ok_or(Vst3Error::Missing)?;
            check(
                ctrl.edit.setComponentHandler(handler.as_ptr()),
                "setComponentHandler",
            )?;
            if separate
                && let (Some(a), Some(b)) = (
                    self.component.cast::<IConnectionPoint>(),
                    ctrl.edit.cast::<IConnectionPoint>(),
                )
            {
                check(a.connect(b.as_ptr()), "component connect")?;
                if let Err(e) = check(b.connect(a.as_ptr()), "controller connect") {
                    a.disconnect(b.as_ptr());
                    return Err(e);
                }
                ctrl.connections = Some((a, b));
            }
            Ok(Some(ctrl))
        }
    }
    #[cfg(windows)]
    pub fn component_is_separate(&self) -> bool {
        self.controller.as_ref().is_some_and(|ctrl| ctrl.separate)
    }
    pub fn connect(&self, playback: Arc<Edits>) -> Result<()> {
        self.edits
            .get()
            .ok_or(Vst3Error::Missing)?
            .connect(playback)
    }
    pub fn init_edits(&self, params: &[Parameter]) {
        let _ = self.edits.set(Edits::new(params));
    }
    #[cfg(windows)]
    pub fn open_editor(
        &mut self,
        buses: (usize, usize),
        mut rate: u32,
        max: usize,
        mut session: Option<super::mirror::Session<'_>>,
        options: EditorOptions<'_>,
        mut service: impl FnMut(),
    ) -> Result<()> {
        let shared = Arc::clone(&self.edits);
        let edits = shared.get().ok_or(Vst3Error::Missing)?;
        let queues = edits.queues();
        let controller = self
            .controller
            .as_ref()
            .ok_or(Vst3Error::Missing)?
            .edit
            .clone();
        let mut buffers = super::Buffers::new(buses.0, buses.1);
        let mut left = vec![0.; max];
        let mut right = vec![0.; max];
        super::editor::run(
            &controller,
            options.owner,
            options.window,
            options.close,
            || {
                service();
                edits.refresh(&controller);
                let frames = max.min((rate / 100).max(1) as usize);
                super::mirror::pump(
                    session.as_mut(),
                    rate,
                    &mut left[..frames],
                    &mut right[..frames],
                    |source_rate, l, r| {
                        // Monitor can start after the view opened, possibly on another device.
                        if source_rate != rate {
                            let (ins, outs, _) = self.prepare(source_rate, max)?;
                            buffers = super::Buffers::new(ins, outs);
                            rate = source_rate;
                        }
                        edits.render(&queues, &mut buffers, l, r, |data| unsafe {
                            self.processor.process(data) == kResultOk
                        })
                    },
                )?;
                Ok(std::time::Duration::from_secs_f64(
                    frames as f64 / f64::from(rate),
                ))
            },
        )
    }
    pub fn get_state(&self) -> Result<super::Vst3State> {
        use super::stream::capture;
        unsafe {
            let component_state = capture(|s| self.component.getState(s))?
                .ok_or(Vst3Error::Call("component getState"))?;
            let controller_state = self
                .controller
                .as_ref()
                .filter(|c| c.separate)
                .map(|c| capture(|s| c.edit.getState(s)))
                .transpose()?
                .flatten();
            Ok(super::Vst3State {
                component_state,
                controller_state,
            })
        }
    }
    pub fn set_state(&mut self, data: super::Vst3State) -> Result<()> {
        use super::stream::{restore, restore_optional};
        unsafe {
            restore(&data.component_state, "component setState", |s| {
                self.component.setState(s)
            })?;
            if let Some(c) = self.controller.as_ref().filter(|c| c.separate) {
                // Separate controllers may return kNotImplemented when state is synced elsewhere.
                restore_optional(&data.component_state, "setComponentState", |s| {
                    c.edit.setComponentState(s)
                })?;
            }
            if let Some(bytes) = data.controller_state {
                let c = self.controller.as_ref().ok_or(Vst3Error::Missing)?;
                restore(&bytes, "controller setState", |s| c.edit.setState(s))?;
            }
            Ok(())
        }
    }
    pub(super) fn edit_controller(&self) -> Result<&ComPtr<IEditController>> {
        self.controller
            .as_ref()
            .map(|c| &c.edit)
            .ok_or(Vst3Error::Missing)
    }

    pub fn parameters(&self) -> Vec<Parameter> {
        let Some(ctrl) = &self.controller else {
            return vec![];
        };
        unsafe {
            (0..ctrl.edit.getParameterCount())
                .filter_map(|i| {
                    let mut p: ParameterInfo = std::mem::zeroed();
                    if ctrl.edit.getParameterInfo(i, &mut p) != kResultOk {
                        return None;
                    }
                    let end = p
                        .title
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(p.title.len());
                    Some(Parameter {
                        id: p.id,
                        name: String::from_utf16_lossy(&p.title[..end]),
                        min: 0.,
                        max: 1.,
                        default: p.defaultNormalizedValue,
                    })
                })
                .collect()
        }
    }

    pub fn stop(&mut self) {
        if self.active {
            unsafe {
                self.processor.setProcessing(0);
                self.component.setActive(0);
            }
            self.active = false;
        }
    }

    pub fn prepare(&mut self, rate: u32, max: usize) -> Result<(usize, usize, usize)> {
        self.prepare_buses(rate, max, false)
            .map(|(config, _)| config)
    }

    pub(super) fn aux_input(&self) -> Option<super::AuxInput> {
        // Bus info is owned by the inactive component on the control thread.
        unsafe {
            let count = self.component.getBusCount(AUDIO, INPUT).min(64);
            (1..count).find_map(|index| {
                let mut info: BusInfo = std::mem::zeroed();
                if self.component.getBusInfo(AUDIO, INPUT, index, &mut info) != kResultOk
                    || info.busType != signed(BusTypes_::kAux)
                    || !matches!(info.channelCount, 1 | 2)
                {
                    return None;
                }
                Some(super::AuxInput {
                    index: index as usize,
                    channels: info.channelCount,
                })
            })
        }
    }

    pub(super) fn prepare_buses(
        &mut self,
        rate: u32,
        max: usize,
        playback: bool,
    ) -> Result<((usize, usize, usize), Option<super::AuxInput>)> {
        self.stop();
        if rate == 0 || max == 0 || max > i32::MAX as usize {
            return Err(Vst3Error::Config);
        }
        // This worker is the sole owner of the inactive component. No DSP
        // calls can overlap bus negotiation or setup.
        unsafe {
            check(
                self.processor.canProcessSampleSize(SAMPLE),
                "32-bit samples",
            )?;
            let buses = |dir| {
                let count = self.component.getBusCount(AUDIO, dir);
                if !(1..=64).contains(&count) {
                    return Err(Vst3Error::Layout);
                }
                let mut layouts = vec![0; count as usize];
                layouts[0] = SpeakerArr::kStereo;
                for i in 1..count {
                    self.processor
                        .getBusArrangement(dir, i, &mut layouts[i as usize]);
                }
                Ok(layouts)
            };
            let mut ins = buses(INPUT)?;
            let mut outs = buses(OUTPUT)?;
            self.processor.setBusArrangements(
                ins.as_mut_ptr(),
                ins.len() as i32,
                outs.as_mut_ptr(),
                outs.len() as i32,
            );
            let mut aux = if playback { self.aux_input() } else { None };
            for (dir, count) in [(INPUT, ins.len()), (OUTPUT, outs.len())] {
                let mut layout = 0;
                if self.component.getBusCount(AUDIO, dir) != count as i32
                    || self.processor.getBusArrangement(dir, 0, &mut layout) != kResultOk
                    || layout != SpeakerArr::kStereo
                {
                    return Err(Vst3Error::Layout);
                }
                for i in 0..count {
                    if dir == INPUT && aux.is_some_and(|bus| bus.index == i) {
                        if self.component.activateBus(AUDIO, INPUT, i as i32, 1) != kResultOk {
                            self.component.activateBus(AUDIO, INPUT, i as i32, 0);
                            aux = None;
                        }
                        continue;
                    }
                    check(
                        self.component
                            .activateBus(AUDIO, dir, i as i32, u8::from(i == 0)),
                        "activateBus",
                    )?;
                }
            }
            let mut setup = ProcessSetup {
                processMode: MODE,
                symbolicSampleSize: SAMPLE,
                maxSamplesPerBlock: max as i32,
                sampleRate: rate.into(),
            };
            check(
                self.processor.setupProcessing(&mut setup),
                "setupProcessing",
            )?;
            check(self.component.setActive(1), "setActive")?;
            self.active = true;
            if let Err(e) = processing(&self.processor, 1) {
                self.stop();
                return Err(e);
            }
            Ok((
                (
                    ins.len(),
                    outs.len(),
                    self.processor.getLatencySamples() as usize,
                ),
                aux,
            ))
        }
    }
}
pub(super) fn processing(processor: &ComPtr<IAudioProcessor>, state: u8) -> Result<()> {
    let code = unsafe { processor.setProcessing(state) };
    if code == kNotImplemented {
        return Ok(());
    }
    check(code, "setProcessing")
}
impl Drop for Instance {
    fn drop(&mut self) {
        self.stop();
        self.controller.take();
        unsafe {
            self.component.terminate();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_messages_own_binary_payloads() -> Result<()> {
        let host = ComWrapper::new(Host {
            editor_messages: true,
            ..Host::default()
        });
        let app = host
            .as_com_ref::<IHostApplication>()
            .ok_or(Vst3Error::Missing)?;
        let mut obj = ptr::null_mut();
        let mut cid = IMessage_iid;
        let mut iid = cid;
        unsafe {
            assert_eq!(app.createInstance(&mut cid, &mut iid, &mut obj), kResultOk);
            let message = ComPtr::<IMessage>::from_raw(obj.cast()).ok_or(Vst3Error::Missing)?;
            message.setMessageID(c"SampleRate".as_ptr());
            assert_eq!(
                std::ffi::CStr::from_ptr(message.getMessageID()),
                c"SampleRate"
            );
            let attrs =
                ::vst3::ComRef::from_raw(message.getAttributes()).ok_or(Vst3Error::Missing)?;
            let key = c"Data".as_ptr();
            let mut payload = 48000_f64.to_ne_bytes();
            assert_eq!(attrs.setBinary(key, payload.as_ptr().cast(), 8), kResultOk);
            payload.fill(0);
            let mut data = ptr::null();
            let mut len = 0;
            assert_eq!(attrs.getBinary(key, &mut data, &mut len), kResultOk);
            assert_eq!(len, 8);
            assert_eq!(
                std::slice::from_raw_parts(data.cast::<u8>(), 8),
                48000_f64.to_ne_bytes()
            );
        }
        Ok(())
    }

    #[test]
    fn editor_processes_normalized_gestures_and_idle_blocks_without_monitor() -> Result<()> {
        let host = ComWrapper::new(Host::default());
        let edits = host.edits.get_or_init(|| {
            Edits::new(&[Parameter {
                id: 42,
                name: "Gain".into(),
                min: 0.,
                max: 1.,
                default: 0.5,
            }])
        });
        let host = host
            .as_com_ref::<IComponentHandler>()
            .ok_or(Vst3Error::Missing)?;
        let queues = edits.queues();
        let mut buffers = super::super::Buffers::new(1, 1);
        let mut left = [1.; 32];
        let mut right = [1.; 32];
        let mut gain = 0.5;
        for (gesture, expected) in [
            (None, 0.5),
            (Some(0.75), 0.75),
            (None, 0.75),
            (Some(0.5), 0.5),
            (None, 0.5),
            (Some(0.), 0.),
            (Some(1.), 1.),
            (Some(0.332), 0.332),
            (None, 0.332),
        ] {
            if let Some(value) = gesture {
                unsafe {
                    assert_eq!(host.beginEdit(42), kResultOk);
                    assert_eq!(host.performEdit(42, 0.75), kResultOk);
                    assert_eq!(host.performEdit(42, value), kResultOk);
                    assert_eq!(host.endEdit(42), kResultOk);
                }
            }
            left.fill(0.);
            right.fill(0.);
            edits.render(
                &queues,
                &mut buffers,
                &mut left,
                &mut right,
                |data| unsafe {
                    assert_eq!(
                        (data.numInputs, data.numOutputs, data.numSamples),
                        (1, 1, 32)
                    );
                    for channel in 0..2 {
                        let samples = *(*data.inputs).__field0.channelBuffers32.add(channel);
                        assert_eq!(std::slice::from_raw_parts(samples, 32), &[0.; 32]);
                        *samples = 1.;
                    }
                    let changes = ::vst3::ComRef::from_raw_unchecked(data.inputParameterChanges);
                    assert_eq!(changes.getParameterCount(), i32::from(gesture.is_some()));
                    assert!(
                        changes
                            .getParameterData(changes.getParameterCount())
                            .is_null()
                    );
                    if changes.getParameterCount() != 0 {
                        let point = ::vst3::ComRef::from_raw_unchecked(changes.getParameterData(0));
                        assert_eq!(point.getParameterId(), 42);
                        assert_eq!(point.getPointCount(), 1);
                        let mut offset = -1;
                        assert_eq!(point.getPoint(0, &mut offset, &mut gain), kResultOk);
                        assert_eq!(offset, 0);
                    }
                    true
                },
            )?;
            assert_eq!(gain, expected);
        }
        Ok(())
    }
}
#[cfg(all(windows, test))]
#[test]
#[ignore = "requires ASTRAL_PRO_Q4 pointing to a trusted Pro-Q 4 VST3"]
fn pro_q_editor_state_reaches_playback() -> Result<()> {
    let path = std::env::var_os("ASTRAL_PRO_Q4").ok_or(Vst3Error::Missing)?;
    let module = Rc::new(Module::open(path.into())?);
    let (mut playback, info) = Instance::new(module, None)?;
    let mut editor = playback.editor_copy(&info.id, playback.get_state()?)?;
    let (a, b, _) = editor.prepare(48000, 256)?;
    let edits = editor.edits.get().ok_or(Vst3Error::Missing)?;
    let queues = edits.queues();
    let host = editor
        .host
        .cast::<IComponentHandler>()
        .ok_or(Vst3Error::Missing)?;
    let mut buffers = super::Buffers::new(a, b);
    let mut l = [0.; 256];
    let mut r = l;
    for (value, db) in [(0.75, 15.), (0.5, 0.), (0.25, -15.)] {
        unsafe {
            for (id, x) in [(0, 1.), (3, value)] {
                assert_eq!(host.beginEdit(id), kResultOk);
                assert_eq!(host.performEdit(id, x), kResultOk);
                assert_eq!(host.endEdit(id), kResultOk);
            }
        }
        for _ in 0..4 {
            edits.refresh(&editor.controller.as_ref().ok_or(Vst3Error::Missing)?.edit);
            edits.render(&queues, &mut buffers, &mut l, &mut r, |d| unsafe {
                editor.processor.process(d) == kResultOk
            })?;
        }
        playback.stop();
        playback.set_state(editor.get_state()?)?;
        let ctrl = &playback.controller.as_ref().ok_or(Vst3Error::Missing)?.edit;
        assert_eq!(unsafe { ctrl.getParamNormalized(3) }, value);
        let (a, b, _) = playback.prepare(48000, 256)?;
        let mut audio = super::Buffers::new(a, b);
        for n in 0..100 {
            for (j, x) in l.iter_mut().enumerate() {
                *x = 0.01 * ((n * 256 + j) as f32 * std::f32::consts::TAU / 48.).sin();
            }
            r = l;
            assert!(audio.render(&mut l, &mut r, |d| unsafe {
                playback.processor.process(d) == kResultOk
            }));
        }
        let measured = 20. * (l.iter().copied().fold(0., f32::max) / 0.01).log10();
        assert!((measured - db).abs() < 0.1, "expected {db}, got {measured}");
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn open_editor_gain_reaches_next_block_and_survives_close() -> Result<()> {
    let params = [Parameter {
        id: 42,
        name: "Gain".into(),
        min: 0.,
        max: 1.,
        default: 1.,
    }];
    let target = Arc::new(Edits::new(&params));
    let queues = target.queues();
    let mut buffers = super::Buffers::new(1, 1);
    let mut gain = 1.;
    let mut block = |expected: f32| -> Result<()> {
        let mut l = [0.5; 32];
        let mut r = [-0.25; 32];
        target.render(&queues, &mut buffers, &mut l, &mut r, |data| unsafe {
            let changes = ::vst3::ComRef::from_raw_unchecked(data.inputParameterChanges);
            if changes.getParameterCount() != 0 {
                let point = ::vst3::ComRef::from_raw_unchecked(changes.getParameterData(0));
                assert_eq!(point.getParameterId(), 42);
                let mut offset = -1;
                assert_eq!(point.getPoint(0, &mut offset, &mut gain), kResultOk);
                assert_eq!(offset, 0);
            }
            for i in 0..2 {
                let samples = *(*data.outputs).__field0.channelBuffers32.add(i);
                for x in std::slice::from_raw_parts_mut(samples, 32) {
                    *x *= gain as f32;
                }
            }
            true
        })?;
        assert_eq!(l, [0.5 * expected; 32]);
        assert_eq!(r, [-0.25 * expected; 32]);
        Ok(())
    };
    block(1.)?;
    {
        let editor = ComWrapper::new(Host::default());
        editor
            .edits
            .get_or_init(|| Edits::new(&params))
            .connect(Arc::clone(&target))?;
        let handler = editor
            .as_com_ref::<IComponentHandler>()
            .ok_or(Vst3Error::Missing)?;
        unsafe {
            assert_eq!(handler.beginEdit(42), kResultOk);
            assert_eq!(handler.performEdit(42, 0.25), kResultOk);
            block(0.25)?;
            assert_eq!(handler.performEdit(42, 0.75), kResultOk);
            block(0.75)?;
            assert_eq!(handler.endEdit(42), kResultOk);
        }
    }
    block(0.75)
}

#[cfg(all(windows, test))]
#[test]
#[ignore = "requires ASTRAL_PRO_Q4 pointing to a trusted Pro-Q 4 VST3"]
fn pro_q_live_gain() -> Result<()> {
    use astral_engine::AudioPlugin;
    let path = std::env::var_os("ASTRAL_PRO_Q4").ok_or(Vst3Error::Missing)?;
    let mut playback = super::Vst3Plugin::load(std::path::Path::new(&path), None)?;
    playback.try_prepare(48000, 256)?;
    let handle = playback.editor();
    let mut session = Some(handle.feed.open()?);
    let (key, ins, outs) = super::control(move |state| {
        let mut editor = Instance::for_editor(state.module(handle.path)?, Some(&handle.id))?;
        let (ins, outs, _) = editor.prepare(48000, 256)?;
        editor.connect(handle.target)?;
        let key = state.next;
        state.next += 1;
        state.instances.insert(key, editor);
        Ok((key, ins, outs))
    })?;
    let mut prev = 0.;
    for n in 0..180 {
        let mut l = [0.; 256];
        for (j, x) in l.iter_mut().enumerate() {
            *x = 0.01 * ((n * 256 + j) as f32 * std::f32::consts::TAU / 48.).sin();
        }
        let mut r = l;
        if n == 40 {
            super::control(move |state| {
                let handler = state
                    .instances
                    .get(&key)
                    .ok_or(Vst3Error::Missing)?
                    .host
                    .cast::<IComponentHandler>()
                    .ok_or(Vst3Error::Missing)?;
                unsafe {
                    for (id, x) in [(0, 1.), (3, 0.75)] {
                        assert_eq!(handler.performEdit(id, x), kResultOk);
                    }
                }
                Ok(())
            })?;
        }
        if n == 150 {
            session = None;
            super::control(move |state| {
                state.instances.remove(&key);
                Ok(())
            })?;
        }
        let input = l;
        playback.process(&mut l, &mut r);
        if n < 150 {
            if n == 149 {
                playback.suspend();
            }
            let mut calls = 0;
            super::mirror::pump(
                session.as_mut(),
                48000,
                &mut [0.; 256],
                &mut [0.; 256],
                |rate, left, right| {
                    calls += 1;
                    assert_eq!(rate, 48000);
                    let expected = if n == 149 { [0.; 256] } else { input };
                    assert_eq!(left, expected);
                    assert_eq!(right, expected);
                    if n == 140 {
                        // Drive the native editor processor without creating a view.
                        let mut audio = left.to_vec();
                        let mut other = right.to_vec();
                        let peak = super::control(move |state| {
                            let editor = state.instances.get(&key).ok_or(Vst3Error::Missing)?;
                            let edits = editor.edits.get().ok_or(Vst3Error::Missing)?;
                            edits.render(
                                &edits.queues(),
                                &mut super::Buffers::new(ins, outs),
                                &mut audio,
                                &mut other,
                                |data| unsafe { editor.processor.process(data) == kResultOk },
                            )?;
                            Ok(audio.into_iter().fold(0., f32::max))
                        })?;
                        assert!(peak > 0.);
                    }
                    Ok(())
                },
            )?;
            assert_eq!(calls, 1);
        }
        let peak = l.iter().copied().fold(0., f32::max);
        if n == 40 {
            assert!(
                (peak - prev).abs() > 0.000001,
                "first block peak {peak}, previous {prev}"
            );
        }
        if n >= 140 {
            assert!(
                (20. * (peak / 0.01).log10() - 15.).abs() < 0.1,
                "peak {peak}"
            );
        }
        prev = peak;
    }
    Ok(())
}
