//! Stereo sample-rate conversion with a shared fractional position.
use thiserror::Error;

#[derive(Debug, Error)]
#[error("sample rates must be nonzero")]
pub struct InvalidRate;

/// Pulls source frames on demand. Cubic interpolation delays the signal
/// by two source frames so playback never needs to peek into the ring.
pub struct StereoResampler {
    history: [[f32; 2]; 4],
    phase: f64,
    input: f64,
    output: f64,
    smoothing: f64,
    target: f64,
    correction: f64,
}

impl StereoResampler {
    pub fn new(input: u32, output: u32) -> Result<Self, InvalidRate> {
        if input == 0 || output == 0 {
            return Err(InvalidRate);
        }
        let output = f64::from(output);
        Ok(Self {
            history: [[0.; 2]; 4],
            // Rate units keep nominal integer-rate crossings exact.
            phase: output,
            input: f64::from(input),
            output,
            smoothing: 1. / (1. + 0.25 * output),
            target: 0.,
            correction: 0.,
        })
    }

    /// Clear filter history and steering state when resetting or changing sample rates.
    pub fn reset(&mut self) {
        self.history = [[0.; 2]; 4];
        self.phase = self.output;
        self.target = 0.;
        self.correction = 0.;
    }

    /// Reconfigure sample rates and reset internal state to avoid cross-rate artifacts.
    pub fn set_rates(&mut self, input: u32, output: u32) -> Result<(), InvalidRate> {
        if input == 0 || output == 0 {
            return Err(InvalidRate);
        }
        let output = f64::from(output);
        self.input = f64::from(input);
        self.output = output;
        self.smoothing = 1. / (1. + 0.25 * output);
        self.reset();
        Ok(())
    }

    /// Sample the ring once per output block. Full consumes 0.1% faster.
    pub fn update_fill(&mut self, fill: usize, capacity: usize) {
        let error = 2. * fill.min(capacity) as f64 - capacity as f64;
        self.target = 0.001 * error / capacity.max(1) as f64;
    }

    /// Positive ppm means more source frames consumed per output frame.
    pub fn drift_ppm(&self) -> f64 {
        self.correction * 1e6
    }

    /// Returns None on starvation, retaining any partially consumed step.
    pub fn next_frame(&mut self, mut pull: impl FnMut() -> Option<[f32; 2]>) -> Option<[f32; 2]> {
        while self.phase >= self.output {
            let next = pull()?;
            let [_, b, c, d] = self.history;
            self.history = [b, c, d, next];
            self.phase -= self.output;
        }
        let t = (self.phase / self.output) as f32;
        // Smooth per sample so callback size changes cannot step the pitch.
        self.correction += self.smoothing * (self.target - self.correction);
        self.phase += self.input * (1. + self.correction);
        let [a, b, c, d] = self.history;
        Some([
            cubic(a[0], b[0], c[0], d[0], t),
            cubic(a[1], b[1], c[1], d[1], t),
        ])
    }
}

fn cubic(a: f32, b: f32, c: f32, d: f32, t: f32) -> f32 {
    let slope = (c - a) * 0.5;
    let end = (d - b) * 0.5;
    let delta = c - b;
    let value =
        b + t * (slope + t * (3. * delta - 2. * slope - end + t * (slope + end - 2. * delta)));
    // Bound Catmull-Rom overshoot at sharp transients.
    value.clamp(b.min(c), b.max(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_second_in_common_rate_pairs() -> Result<(), InvalidRate> {
        for (input, output) in [(48000, 44100), (44100, 48000), (96000, 48000)] {
            let mut converter = StereoResampler::new(input, output)?;
            let mut source = (0..input).map(|i| {
                let x = (i as f32 * 0.1).sin();
                [x, -x]
            });
            let mut count = 0;
            let mut peak = 0_f32;
            while let Some([l, r]) = converter.next_frame(|| source.next()) {
                assert!(l.is_finite() && r.is_finite() && l.abs() <= 1.);
                assert_eq!(l, -r);
                peak = peak.max(l.abs());
                count += 1;
            }
            assert!(peak > 0.99);
            assert_eq!(count, output);
        }
        Ok(())
    }

    #[test]
    fn set_rates_clears_history_and_drift_state() -> Result<(), InvalidRate> {
        let mut converter = StereoResampler::new(44100, 48000)?;
        converter.update_fill(100, 100);
        for _ in 0..2400 {
            let _ = converter.next_frame(|| Some([0.75, -0.75]));
        }
        assert!(converter.drift_ppm() > 1.);

        assert!(converter.set_rates(0, 48000).is_err());
        assert!(converter.set_rates(96000, 0).is_err());

        converter.set_rates(96000, 48000)?;
        assert_eq!(converter.drift_ppm(), 0.);
        // After reset, the 2-frame cubic warmup yields silence before new 96 kHz samples arrive.
        let mut source = (0..96000).map(|_| [0.25_f32, -0.25_f32]);
        let first = converter.next_frame(|| source.next());
        assert_eq!(first, Some([0., 0.]));
        let mut count = 1;
        while let Some([l, r]) = converter.next_frame(|| source.next()) {
            assert!(l.is_finite() && r.is_finite());
            count += 1;
        }
        assert_eq!(count, 48000);
        Ok(())
    }

    #[test]
    fn fill_steers_consumption_smoothly() -> Result<(), InvalidRate> {
        for (fill, sign) in [(0, -1.), (50, 0.), (100, 1.)] {
            let mut converter = StereoResampler::new(48000, 48000)?;
            converter.update_fill(fill, 100);
            let mut consumed = 0;
            for i in 0..48000 {
                let _ = converter.next_frame(|| {
                    consumed += 1;
                    Some([0.; 2])
                });
                if i == 0 {
                    assert!(converter.drift_ppm().abs() < 1.);
                }
            }
            assert!((converter.drift_ppm() - sign * 1000.).abs() < 20.);
            assert_eq!((consumed - 48000_i32).signum(), sign as i32);
        }
        Ok(())
    }
}
