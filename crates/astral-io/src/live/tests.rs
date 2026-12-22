use super::*;

#[test]
fn mono_capture_chunked_stereo_playback_and_xruns() -> Result<(), LiveError> {
    let stats = Stats::default();
    let (mut tx, rx) = RingBuffer::new(3);
    let (mut ui, graph) = MixerGraph::new(
        vec![FxChain::new(vec![], 48000, 2)?],
        vec![FxChain::new(vec![], 48000, 2)?],
    )?;
    ui.strips[0].fader.set_gain(0.5);
    ui.route(vec![Route::new(0, 0)])?;
    let mut playback = Playback {
        cables: cables::pool(1).1,
        cues: crate::cues::CuePlayer::noop(),
        cue_scratch: vec![[0.; 2]; 2],
        virtual_asio: None,
        captures: vec![CaptureSlot {
            rx,
            converter: StereoResampler::new(48000, 48000)?,
            scratch: vec![[0.; 2]; 2],
        }],
        feeds: vec![StripFeed {
            target: FeedTarget::Input(0),
            capture: Some(0),
        }],
        graph,
        outputs: vec![0],
        sinks: vec![],
        channels: 2,
        block: 2,
    };
    capture(&[1., -0.5, 0.25, 0.75, 1.], 1, &mut tx, &stats);
    assert_eq!(stats.read(1.).fill, 3);
    let mut data = [9.; 10];
    playback.render(&mut data, &stats);
    // Two frames of interpolation latency precede captured audio.
    for (actual, expected) in data
        .iter()
        .zip([0., 0., 0., 0., 0.5, 0.5, -0.25, -0.25, 0.125, 0.125])
    {
        assert!((actual - expected).abs() < 1e-5);
    }
    let d = stats.read(1.);
    assert_eq!((d.fill, d.overruns, d.underruns), (0, 1, 1));
    assert!(d.input_us.is_some() && d.output_us.is_some());
    capture(&[0.5, -1., 0., 0., 0., 0.], 2, &mut tx, &stats);
    playback.render(&mut data[..6], &stats);
    assert!((data[4] - 0.25).abs() < 1e-5 && (data[5] + 0.5).abs() < 1e-5);
    assert_eq!(stats.read(1.).underruns, 1);
    Ok(())
}

#[test]
fn fixed_buffer_rejection_retries_default() -> Result<(), LiveError> {
    let mut attempts = 0;
    with_fallback(256, |buffer| {
        attempts += 1;
        match buffer {
            BufferSize::Fixed(n) => {
                assert_eq!(n, 256);
                Err(LiveError::Build(
                    cpal::BuildStreamError::StreamConfigNotSupported,
                ))
            }
            BufferSize::Default => Ok(()),
        }
    })?;
    assert_eq!(attempts, 2);
    Ok(())
}

#[test]
fn negotiation_accepts_independent_rates() {
    let select = |min, max| {
        configuration(std::iter::once(Range::new(
            2,
            cpal::SampleRate(min),
            cpal::SampleRate(max),
            cpal::SupportedBufferSize::Unknown,
            SampleFormat::F32,
        )))
        .map(|c| c.sample_rate.0)
    };
    assert_eq!(select(48000, 48000), Some(48000));
    assert_eq!(select(44100, 44100), Some(44100));
    assert_eq!(select(44100, 96000), Some(48000));
}

#[test]
fn mixed_rate_playback_tracks_a_fast_capture_clock() -> Result<(), LiveError> {
    let stats = Stats::default();
    let (mut tx, rx) = RingBuffer::new(2048);
    let (mut ui, graph) = MixerGraph::new(
        vec![FxChain::new(vec![], 44100, 128)?],
        vec![FxChain::new(vec![], 44100, 128)?],
    )?;
    ui.route(vec![Route::new(0, 0)])?;
    let mut playback = Playback {
        cables: cables::pool(1).1,
        cues: crate::cues::CuePlayer::noop(),
        cue_scratch: vec![[0.; 2]; 128],
        virtual_asio: None,
        captures: vec![CaptureSlot {
            rx,
            converter: StereoResampler::new(48000, 44100)?,
            scratch: vec![[0.; 2]; 128],
        }],
        feeds: vec![StripFeed {
            target: FeedTarget::Input(0),
            capture: Some(0),
        }],
        graph,
        outputs: vec![0],
        sinks: vec![],
        channels: 2,
        block: 128,
    };
    capture(&[0.5; 544], 1, &mut tx, &stats);
    let mut data = [0.; 882];
    for i in 0..2000 {
        // One extra frame every five periods is about +417 ppm.
        let frames = 480 + usize::from(i % 5 == 0);
        capture(&[0.5; 481][..frames], 1, &mut tx, &stats);
        playback.render(&mut data, &stats);
    }
    let d = stats.read(1.);
    assert_eq!((d.underruns, d.overruns), (0, 0));
    assert!((200..=450).contains(&d.drift_ppm));
    assert_eq!(data, [0.5; 882]);
    Ok(())
}

#[test]
fn missing_and_independent_strip_feeds_render_cleanly() -> Result<(), LiveError> {
    let stats = Stats::default();
    let (mut tx_a, rx_a) = RingBuffer::new(16);
    let (mut ui, graph) = MixerGraph::new(
        vec![
            FxChain::new(vec![], 48000, 4)?,
            FxChain::new(vec![], 48000, 4)?,
        ],
        vec![FxChain::new(vec![], 48000, 4)?],
    )?;
    ui.route(vec![Route::new(0, 0), Route::new(1, 0)])?;
    let mut playback = Playback {
        cables: cables::pool(1).1,
        cues: crate::cues::CuePlayer::noop(),
        cue_scratch: vec![[0.; 2]; 4],
        virtual_asio: None,
        captures: vec![CaptureSlot {
            rx: rx_a,
            converter: StereoResampler::new(48000, 48000)?,
            scratch: vec![[0.; 2]; 4],
        }],
        // Strip 0 uses a missing/unassigned device (silence); strip 1 reads capture 0.
        feeds: vec![
            StripFeed {
                target: FeedTarget::Input(0),
                capture: None,
            },
            StripFeed {
                target: FeedTarget::Input(1),
                capture: Some(0),
            },
        ],
        graph,
        outputs: vec![0],
        sinks: vec![],
        channels: 2,
        block: 4,
    };
    capture(
        &[0.25, -0.5, 0.25, -0.5, 0.25, -0.5, 0.25, -0.5],
        2,
        &mut tx_a,
        &stats,
    );
    let mut out = [9.; 8];
    playback.render(&mut out, &stats);
    // First two frames are resampler warmup zeros; subsequent frames match strip 1 only.
    assert_eq!(&out[..4], &[0., 0., 0., 0.]);
    assert!((out[4] - 0.25).abs() < 1e-5 && (out[5] + 0.5).abs() < 1e-5);
    assert_eq!(stats.read(1.).underruns, 0);
    // When all strips are missing/unassigned, playback outputs pure silence without panicking.
    playback.feeds = vec![
        StripFeed {
            target: FeedTarget::Input(0),
            capture: None,
        },
        StripFeed {
            target: FeedTarget::Input(1),
            capture: None,
        },
    ];
    playback.render(&mut out, &stats);
    assert_eq!(out, [0.; 8]);
    Ok(())
}

#[test]
fn group_bus_hybrid_capture_sums_with_sends_before_mode_and_fx() -> Result<(), LiveError> {
    use astral_engine::mixer::{BusId, ChannelId, ChannelMode, SendTap};
    let stats = Stats::default();
    let (mut tx_in, rx_in) = RingBuffer::new(16);
    let (mut tx_bus, rx_bus) = RingBuffer::new(16);
    let (mut ui, graph) = MixerGraph::with_groups(
        vec![FxChain::new(vec![], 48000, 4)?],
        vec![FxChain::new(vec![], 48000, 4)?],
        vec![FxChain::new(vec![], 48000, 4)?],
        128,
    )?;
    // Send Input 0 -> Group 0 -> Output 0; apply Left->Mono on Group 0 so we prove
    // signal_mode runs after summing hardware input + incoming send.
    ui.groups[0].set_mode(ChannelMode::Left);
    ui.route(vec![
        Route::between(ChannelId(0), BusId::Group(0), SendTap::PostFader),
        Route::between(BusId::Group(0), BusId::Output(0), SendTap::PostFader),
    ])?;
    let mut playback = Playback {
        cables: cables::pool(1).1,
        cues: crate::cues::CuePlayer::noop(),
        cue_scratch: vec![[0.; 2]; 4],
        virtual_asio: None,
        captures: vec![
            CaptureSlot {
                rx: rx_in,
                converter: StereoResampler::new(48000, 48000)?,
                scratch: vec![[0.; 2]; 4],
            },
            CaptureSlot {
                rx: rx_bus,
                converter: StereoResampler::new(48000, 48000)?,
                scratch: vec![[0.; 2]; 4],
            },
        ],
        feeds: vec![
            StripFeed {
                target: FeedTarget::Input(0),
                capture: Some(0),
            },
            StripFeed {
                target: FeedTarget::Group(0),
                capture: Some(1),
            },
        ],
        graph,
        outputs: vec![0],
        sinks: vec![],
        channels: 2,
        block: 4,
    };
    // Input sends (L=0.2, R=0.9), Bus hardware input is (L=0.3, R=0.1).
    // Summed before mode: (L=0.5, R=1.0). Left->Mono mode produces (L=0.5, R=0.5).
    capture(
        &[0.2, 0.9, 0.2, 0.9, 0.2, 0.9, 0.2, 0.9],
        2,
        &mut tx_in,
        &stats,
    );
    capture(
        &[0.3, 0.1, 0.3, 0.1, 0.3, 0.1, 0.3, 0.1],
        2,
        &mut tx_bus,
        &stats,
    );
    let mut out = [0.; 8];
    playback.render(&mut out, &stats);
    assert!((out[4] - 0.5).abs() < 1e-5 && (out[5] - 0.5).abs() < 1e-5);

    // Unassigned bus (capture: None) behaves purely as a send-summing bus.
    playback.feeds = vec![
        StripFeed {
            target: FeedTarget::Input(0),
            capture: Some(0),
        },
        StripFeed {
            target: FeedTarget::Group(0),
            capture: None,
        },
    ];
    capture(
        &[0.4, 0.0, 0.4, 0.0, 0.4, 0.0, 0.4, 0.0],
        2,
        &mut tx_in,
        &stats,
    );
    playback.render(&mut out, &stats);
    assert!((out[4] - 0.4).abs() < 1e-5 && (out[5] - 0.4).abs() < 1e-5);
    Ok(())
}

#[test]
fn output_plan_dedupes_shared_devices_and_flags_missing_default() {
    let sources = [
        OutputSource::Default,
        OutputSource::Device("Speakers".into()),
        OutputSource::None,
        OutputSource::Device("Headphones".into()),
        OutputSource::Device("Headphones".into()),
    ];
    let plan = plan_outputs(&sources, Some("Speakers"));
    assert_eq!(plan.devices, ["Speakers", "Headphones"]);
    assert_eq!(plan.targets, [Some(0), Some(0), None, Some(1), Some(1)]);
    assert!(plan.missing.is_empty());

    // Without a system default, only buses following the default go missing.
    let plan = plan_outputs(&sources, None);
    assert_eq!(plan.devices, ["Speakers", "Headphones"]);
    assert_eq!(plan.targets, [None, Some(0), None, Some(1), Some(1)]);
    assert_eq!(plan.missing, [0]);
}

#[test]
fn multi_output_render_feeds_primary_and_sinks_and_skips_missing() -> Result<(), LiveError> {
    use astral_engine::mixer::{BusId, ChannelId, SendTap};
    let stats = Stats::default();
    let (mut tx_in, rx_in) = RingBuffer::new(16);
    let bus = || FxChain::new(vec![], 48000, 4);
    let (mut ui, graph) = MixerGraph::with_groups(
        vec![FxChain::new(vec![], 48000, 4)?],
        vec![],
        vec![bus()?, bus()?, bus()?, bus()?],
        128,
    )?;
    ui.buses[2].fader.set_gain(0.5);
    ui.buses[3].fader.set_gain(0.25);
    ui.route(
        (0..4)
            .map(|b| Route::between(ChannelId(0), BusId::Output(b), SendTap::PostFader))
            .collect(),
    )?;
    let (sink_tx, mut sink_rx) = RingBuffer::new(4);
    let mut playback = Playback {
        cables: cables::pool(1).1,
        cues: crate::cues::CuePlayer::noop(),
        cue_scratch: vec![[0.; 2]; 4],
        virtual_asio: None,
        captures: vec![CaptureSlot {
            rx: rx_in,
            converter: StereoResampler::new(48000, 48000)?,
            scratch: vec![[0.; 2]; 4],
        }],
        feeds: vec![StripFeed {
            target: FeedTarget::Input(0),
            capture: Some(0),
        }],
        graph,
        // Bus 0 drives the clock device; bus 1 is missing (no sink); buses 2+3 share a sink.
        outputs: vec![0],
        sinks: vec![OutputSink {
            buses: vec![2, 3],
            tx: sink_tx,
            scratch: vec![[0.; 2]; 4],
        }],
        channels: 2,
        block: 4,
    };
    capture(
        &[0.4, -0.4, 0.4, -0.4, 0.4, -0.4, 0.4, -0.4],
        2,
        &mut tx_in,
        &stats,
    );
    let mut out = [9.; 8];
    playback.render(&mut out, &stats);
    assert!((out[4] - 0.4).abs() < 1e-5 && (out[5] + 0.4).abs() < 1e-5);
    let sunk: Vec<Frame> = std::iter::from_fn(|| sink_rx.pop().ok()).collect();
    assert_eq!(sunk.len(), 4);
    assert!((sunk[2][0] - 0.3).abs() < 1e-5 && (sunk[2][1] + 0.3).abs() < 1e-5);

    // A stalled or disconnected sink (full ring) drops frames without disturbing the clock device.
    capture(
        &[0.2, 0.2, 0.2, 0.2, 0.2, 0.2, 0.2, 0.2],
        2,
        &mut tx_in,
        &stats,
    );
    playback.render(&mut out, &stats);
    playback.render(&mut out, &stats);
    assert!(out.iter().all(|s| s.is_finite()));
    assert_eq!(sink_rx.slots(), 4);
    Ok(())
}

#[test]
fn sink_playback_resamples_and_silences_on_starvation() -> Result<(), LiveError> {
    let (mut tx, rx) = RingBuffer::new(64);
    for _ in 0..32 {
        let _ = tx.push([0.5, -0.5]);
    }
    let mut sink = SinkPlayback {
        rx,
        converter: StereoResampler::new(48000, 44100)?,
        channels: 1,
    };
    let mut data = [9.; 128];
    sink.render(&mut data);
    assert!(data.iter().all(|s| s.is_finite() && s.abs() <= 0.5));
    // Empty ring renders silence instead of stale or garbage samples.
    let mut tail = [9.; 64];
    sink.render(&mut tail);
    assert_eq!(tail[63], 0.);
    Ok(())
}

#[test]
fn select_clock_falls_back_to_timer_without_48k_endpoint() {
    assert_eq!(
        select_clock(&[Some(44100)], Some(44100), false, true),
        ClockChoice::Timer(48000)
    );
    assert_eq!(
        select_clock(&[Some(96000)], Some(96000), false, true),
        ClockChoice::Timer(48000)
    );
    assert_eq!(
        select_clock(&[], None, false, true),
        ClockChoice::Timer(48000)
    );
    assert_eq!(
        select_clock(&[Some(44100)], Some(44100), true, true),
        ClockChoice::VirtualDevice
    );
    assert_eq!(
        select_clock(&[Some(44100)], Some(48000), true, true),
        ClockChoice::Default
    );
    assert_eq!(
        select_clock(&[Some(44100), Some(48000)], Some(44100), false, true),
        ClockChoice::Bound(1)
    );
    assert_eq!(
        select_clock(&[Some(44100)], Some(48000), false, false),
        ClockChoice::Bound(0)
    );
    assert_eq!(
        select_clock(&[None], Some(96000), false, false),
        ClockChoice::Default
    );
    assert_eq!(
        select_clock(&[], None, false, false),
        ClockChoice::Timer(48000)
    );
}

#[test]
fn capture_and_sink_resample_96k_and_44k_through_48k_mixer() -> Result<(), LiveError> {
    let stats = Stats::default();
    let (mut in_tx, in_rx) = RingBuffer::new(4096);
    let (sink_tx, sink_rx) = RingBuffer::new(4096);
    let (mut ui, graph) = MixerGraph::new(
        vec![FxChain::new(vec![], 48000, 256)?],
        vec![FxChain::new(vec![], 48000, 256)?],
    )?;
    ui.route(vec![Route::new(0, 0)])?;
    let mut playback = Playback {
        cables: cables::pool(256).1,
        cues: crate::cues::CuePlayer::noop(),
        cue_scratch: vec![[0.; 2]; 256],
        virtual_asio: None,
        captures: vec![CaptureSlot {
            rx: in_rx,
            converter: StereoResampler::new(96000, 48000)?,
            scratch: vec![[0.; 2]; 256],
        }],
        feeds: vec![StripFeed {
            target: FeedTarget::Input(0),
            capture: Some(0),
        }],
        graph,
        outputs: vec![],
        sinks: vec![OutputSink {
            buses: vec![0],
            tx: sink_tx,
            scratch: vec![[0.; 2]; 256],
        }],
        channels: 2,
        block: 256,
    };
    let mut sink = SinkPlayback {
        rx: sink_rx,
        converter: StereoResampler::new(48000, 44100)?,
        channels: 2,
    };
    // Feed 10 blocks of 96 kHz stereo sine (512 input frames = 256 mixer frames per block).
    let mut silent = [0.; 512];
    let mut rendered = [0.; 470];
    let mut peak = 0_f32;
    for block in 0..10 {
        let mut samples = Vec::with_capacity(1024);
        for i in 0..512 {
            let phase = (block * 512 + i) as f32 * 0.05;
            let x = 0.5 * phase.sin();
            samples.push(x);
            samples.push(-x);
        }
        capture(&samples, 2, &mut in_tx, &stats);
        playback.render(&mut silent, &stats);
        sink.render(&mut rendered);
        for &s in &rendered {
            assert!(s.is_finite() && s.abs() <= 0.51);
            peak = peak.max(s.abs());
        }
    }
    assert!(peak > 0.45);
    assert_eq!(stats.read(1.).underruns, 0);
    assert_eq!(stats.read(1.).overruns, 0);
    Ok(())
}

#[test]
fn clock_thread_renders_at_48k_and_stops_cleanly() -> Result<(), LiveError> {
    let stats = Arc::new(Stats::default());
    let (mut ui, graph) = MixerGraph::new(
        vec![FxChain::new(vec![], 48000, 256)?],
        vec![FxChain::new(vec![], 48000, 256)?],
    )?;
    ui.route(vec![Route::new(0, 0)])?;
    let playback = Playback {
        cables: cables::pool(256).1,
        cues: crate::cues::CuePlayer::noop(),
        cue_scratch: vec![[0.; 2]; 256],
        virtual_asio: None,
        captures: vec![],
        feeds: vec![],
        graph,
        outputs: vec![],
        sinks: vec![],
        channels: 2,
        block: 256,
    };
    let clock = ClockThread::start(playback, Arc::clone(&stats), 48000, 256, 2)?;
    std::thread::sleep(std::time::Duration::from_millis(30));
    clock.stop();
    let diag = stats.read(diagnostics::calibrate());
    assert!(diag.output_us.is_some());
    Ok(())
}

#[test]
fn playback_mixes_cue_into_monitor_outputs_and_stops_cleanly() -> Result<(), LiveError> {
    let stats = Stats::default();
    let (mut cue_ctrl, cue_player) = crate::cues::pair(48000)?;
    cue_ctrl.set_config(true, 0.0);
    let (_ui, graph) = MixerGraph::new(
        vec![FxChain::new(vec![], 48000, 4)?],
        vec![FxChain::new(vec![], 48000, 4)?],
    )?;
    let (sink_tx, mut sink_rx) = RingBuffer::new(8);
    let mut playback = Playback {
        cables: cables::pool(4).1,
        cues: cue_player,
        cue_scratch: vec![[0.; 2]; 4],
        virtual_asio: None,
        captures: vec![],
        feeds: vec![],
        graph,
        outputs: vec![0],
        sinks: vec![OutputSink {
            buses: vec![0],
            tx: sink_tx,
            scratch: vec![[0.; 2]; 4],
        }],
        channels: 2,
        block: 4,
    };
    let clip: crate::cues::CueClip = Arc::from(vec![[0.25, -0.25]; 3]);
    cue_ctrl
        .trigger(clip)
        .map_err(|e| LiveError::Asio(e.to_string()))?;

    let mut out = [0.; 8];
    playback.render(&mut out, &stats);
    assert_eq!(out, [0.25, -0.25, 0.25, -0.25, 0.25, -0.25, 0., 0.]);
    let sunk: Vec<Frame> = std::iter::from_fn(|| sink_rx.pop().ok()).collect();
    assert_eq!(
        sunk,
        vec![[0.25, -0.25], [0.25, -0.25], [0.25, -0.25], [0., 0.]]
    );
    // Graph output bus itself remains pure silence (no leakage into cables/sends).
    assert_eq!(
        playback.graph.output(0),
        Some(([0.; 4].as_slice(), [0.; 4].as_slice()))
    );

    // Next block returns pure silence with no looping.
    playback.render(&mut out, &stats);
    assert_eq!(out, [0.; 8]);
    cue_ctrl.service();
    Ok(())
}
