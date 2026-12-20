use super::{Result, Vst3Error, check, module::Module};
use crate::{Parameter, PluginInfo};
use ::vst3::{
    Class, ComPtr, ComWrapper,
    Steinberg::{Vst::*, *},
};
use std::{ffi::c_void, ptr, rc::Rc};

// SDK enums are unsigned on Unix and signed on Windows. VST method arguments are signed.
type EnumValue = MediaTypes;
const fn signed(value: EnumValue) -> i32 {
    i32::from_ne_bytes(value.to_ne_bytes())
}

use super::edits::Edits;
use std::sync::{Arc, OnceLock};
#[derive(Default)]
struct Host(Arc<OnceLock<Edits>>);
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
    unsafe fn createInstance(&self, _: *mut TUID, _: *mut TUID, obj: *mut *mut c_void) -> tresult {
        if !obj.is_null() {
            unsafe { obj.write(ptr::null_mut()) }
        }
        kNoInterface
    }
}
impl IComponentHandlerTrait for Host {
    unsafe fn beginEdit(&self, _: u32) -> tresult {
        kResultOk
    }
    unsafe fn performEdit(&self, id: u32, value: f64) -> tresult {
        self.0
            .get()
            .map_or(kNotImplemented, |edits| edits.record(id, value))
    }
    unsafe fn endEdit(&self, _: u32) -> tresult {
        kResultOk
    }
    unsafe fn restartComponent(&self, _: i32) -> tresult {
        kNotImplemented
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

impl Instance {
    pub fn new(module: Rc<Module>, id: Option<&str>) -> Result<(Self, PluginInfo)> {
        let (cid, info) = module
            .classes()
            .into_iter()
            .find(|(_, p)| id.is_none_or(|s| s.eq_ignore_ascii_case(&p.id)))
            .ok_or(Vst3Error::Missing)?;
        let component = module.create::<IComponent>(&cid)?;
        let host = Host::default();
        let edits = Arc::clone(&host.0);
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
            ctrl.edit.setComponentHandler(handler.as_ptr());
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
    pub fn init_edits(&self, params: &[Parameter]) {
        let _ = self.edits.set(Edits::new(params));
    }
    #[cfg(windows)]
    pub fn open_editor(&mut self) -> Result<()> {
        let edits = self.edits.get().ok_or(Vst3Error::Missing)?;
        let queues = edits.queues();
        super::editor::run(
            &self.controller.as_ref().ok_or(Vst3Error::Missing)?.edit,
            || edits.flush(&self.processor, &queues),
        )
    }
    pub fn get_state(&mut self) -> Result<super::Vst3State> {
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
        use super::stream::restore;
        unsafe {
            restore(&data.component_state, |s| self.component.setState(s))?;
            if let Some(c) = self.controller.as_ref().filter(|c| c.separate) {
                restore(&data.component_state, |s| c.edit.setComponentState(s))?;
            }
            if let Some(bytes) = data.controller_state {
                let c = self.controller.as_ref().ok_or(Vst3Error::Missing)?;
                restore(&bytes, |s| c.edit.setState(s))?;
            }
            Ok(())
        }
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
            for (dir, count) in [(INPUT, ins.len()), (OUTPUT, outs.len())] {
                let mut layout = 0;
                if self.component.getBusCount(AUDIO, dir) != count as i32
                    || self.processor.getBusArrangement(dir, 0, &mut layout) != kResultOk
                    || layout != SpeakerArr::kStereo
                {
                    return Err(Vst3Error::Layout);
                }
                for i in 0..count {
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
                ins.len(),
                outs.len(),
                self.processor.getLatencySamples() as usize,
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
