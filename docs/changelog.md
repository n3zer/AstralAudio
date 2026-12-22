# Changelog

All notable changes to AstralAudio are documented here.

## [0.5.2] - 2026-12-22

> [!NOTE]
> **No driver reinstall or re-sign required.** No kernel driver files (`driver/*`) were modified in `v0.5.2`. Existing `AstralAudioVad` installations remain compatible as-is; only the user-space app/workspace version changed.

### Fixed

- **High-frequency distortion during virtual-cable sample-rate conversion (`crates/astral-engine/src/resample.rs`)**:
  - **Root cause**: In the prior revision, the Catmull-Rom cubic interpolator (`cubic()` at line 90) clamped every interpolated sample to the range of its two adjacent samples (`value.clamp(b.min(c), b.max(c))`). Whenever a waveform peak fell between discrete input samples, clamping flattened the peak and introduced high-frequency harmonics even with an empty FX chain—most noticeably when resampling 44.1 kHz hardware inputs (e.g., Komplete Audio 2) to 48 kHz virtual cables.
  - **Change**: Updated `cubic()` to preserve legitimate inter-sample peaks, bound only new overshoot beyond full scale (`value.clamp(b.min(c).min(-1.), b.max(c).max(1.))`), and keep exact silence during warmup and silent gaps (`b == 0. && c == 0.`). Added two regression tests (`mic_to_cable_preserves_sine_peaks_without_third_harmonic` and `cubic_limits_new_overshoot_but_preserves_existing_headroom`). No new heap allocations, locks, or dependencies were introduced.
  - **Measured result**: For a half-scale 5 kHz sine resampled from 44.1 kHz to 48 kHz, the unwanted 15 kHz third harmonic dropped from **−48.5 dB** (`0.001860`) to **−172.4 dB** (`0.0000000012`).
