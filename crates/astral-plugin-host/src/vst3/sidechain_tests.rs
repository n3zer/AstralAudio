use super::*;
use ::vst3::{Class, ComWrapper, Steinberg::kResultFalse};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};

struct Counter;
#[global_allocator]
static ALLOCATOR: Counter = Counter;
thread_local! {
    static ALLOCS: Cell<Option<usize>> = const { Cell::new(None) };
}

// Count only the test thread. Other tests and the control worker run concurrently.
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.with(|n| n.set(n.get().map(|count| count + 1)));
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

struct Probe;
impl Class for Probe {
    type Interfaces = (IAudioProcessor,);
}
impl IAudioProcessorTrait for Probe {
    unsafe fn setBusArrangements(&self, _: *mut u64, _: i32, _: *mut u64, _: i32) -> i32 {
        kResultOk
    }
    unsafe fn getBusArrangement(&self, _: i32, _: i32, _: *mut u64) -> i32 {
        kResultFalse
    }
    unsafe fn canProcessSampleSize(&self, _: i32) -> i32 {
        kResultOk
    }
    unsafe fn getLatencySamples(&self) -> u32 {
        0
    }
    unsafe fn setupProcessing(&self, _: *mut ProcessSetup) -> i32 {
        kResultOk
    }
    unsafe fn setProcessing(&self, _: u8) -> i32 {
        kResultOk
    }
    unsafe fn getTailSamples(&self) -> u32 {
        0
    }
    unsafe fn process(&self, data: *mut ProcessData) -> i32 {
        // Read even silent samples so flags alone cannot hide stale audio.
        unsafe {
            let d = &*data;
            let aux = &*d.inputs.add(d.numInputs as usize - 1);
            for ch in 0..2 {
                let main = *(*d.inputs).__field0.channelBuffers32.add(ch);
                let out = *(*d.outputs).__field0.channelBuffers32.add(ch);
                for i in 0..d.numSamples as usize {
                    let key = if d.numInputs == 1 {
                        0.
                    } else {
                        if !matches!(aux.numChannels, 1 | 2) {
                            return kResultFalse;
                        }
                        let index = ch % aux.numChannels as usize;
                        let value = *(*aux.__field0.channelBuffers32.add(index)).add(i);
                        if (value == 0.) != (aux.silenceFlags & (1 << index) != 0) {
                            return kResultFalse;
                        }
                        value
                    };
                    *out.add(i) = *main.add(i) * 2. + key;
                }
            }
        }
        kResultOk
    }
}

fn probe() -> Vst3Plugin {
    let target = Arc::new(edits::Edits::new(&[]));
    Vst3Plugin {
        tap: mirror::Tap::new(),
        queues: target.queues(),
        target,
        key: usize::MAX,
        info: PluginInfo {
            format: crate::PluginFormat::Vst3,
            path: PathBuf::new(),
            id: String::new(),
            name: String::new(),
            vendor: String::new(),
        },
        parameters: vec![],
        processor: ComWrapper::new(Probe).to_com_ptr::<IAudioProcessor>(),
        buffers: None,
        has_sidechain: false,
        config: (0, 0),
        latency: 0,
        failed: Arc::default(),
    }
}

#[test]
fn stereo_and_aux_blocks_do_not_allocate() {
    let mut plugin = probe();
    for (count, channels, expected) in [(1, 0, (2., -2.)), (2, 2, (3., 1.)), (3, 1, (4., 0.))] {
        let aux = (channels != 0).then_some(AuxInput {
            index: count - 1,
            channels,
        });
        plugin.install_buffers(48000, 4, count, 1, aux);
        assert_eq!(plugin.has_sidechain(), channels != 0);
        let (mut l, mut r) = ([1.; 4], [-1.; 4]);
        ALLOCS.set(Some(0));
        plugin.process_with_sidechain(&mut l, &mut r, Some((&[1.; 4], &[3.; 4])));
        let first = (l, r);
        l.fill(1.);
        r.fill(-1.);
        plugin.process(&mut l, &mut r);
        let allocations = ALLOCS.replace(None);
        assert_eq!(allocations, Some(0));
        assert!(!plugin.failed.load(Ordering::Relaxed));
        assert_eq!(first, ([expected.0; 4], [expected.1; 4]));
        assert_eq!((l, r), ([2.; 4], [-2.; 4]));
    }
}

#[test]
fn mixer_to_vst3_does_not_allocate() -> std::result::Result<(), Box<dyn std::error::Error>> {
    use astral_engine::{
        FxChain, FxSlot,
        mixer::{BusId, ChannelId, MixerGraph, SidechainRoute},
    };
    let mut plugin = probe();
    plugin.install_buffers(
        48000,
        4,
        2,
        1,
        Some(AuxInput {
            index: 1,
            channels: 2,
        }),
    );
    let input = FxChain::new(vec![], 48000, 4)?;
    let output = FxChain::new(vec![FxSlot::new(plugin)], 48000, 4)?;
    let (mut control, mut graph) = MixerGraph::new(vec![input], vec![output])?;
    control.route_with_sidechains(
        vec![],
        vec![SidechainRoute {
            source: ChannelId(0).into(),
            destination: BusId::Output(0).into(),
            slot: 0,
        }],
    )?;
    let (l, r) = graph.input(0).ok_or(Vst3Error::Missing)?;
    l.fill(0.125);
    r.fill(-0.25);
    ALLOCS.set(Some(0));
    let result = graph.process(4);
    let allocations = ALLOCS.replace(None);
    result?;
    assert_eq!(allocations, Some(0));
    assert_eq!(graph.output(0), Some((&[0.125; 4][..], &[-0.25; 4][..])));
    Ok(())
}
