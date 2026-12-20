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
        rx,
        converter: StereoResampler::new(48000, 48000)?,
        graph,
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
        rx,
        graph,
        channels: 2,
        block: 128,
        converter: StereoResampler::new(48000, 44100)?,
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
