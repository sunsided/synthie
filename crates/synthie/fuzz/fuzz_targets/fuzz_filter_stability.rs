//! Fuzz target: `SvFilter` numerical stability.
//!
//! Verifies that `SvFilter::process` never produces `NaN` or `±Inf` output
//! for any combination of inputs that can arise in practice, including extreme
//! parameter values that reach (but stay within) the internal clamping logic.
//!
//! The harness decodes the fuzz bytes into a struct of parameter fields with
//! `arbitrary`, which lets the fuzzer explore the full parameter space.
//!
//! # Invariant
//! `SvFilter::process` output **must** be finite for all finite inputs when
//! the filter mode is any valid `FilterMode` variant.

#![no_main]

use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use synthie::audio::filter::SvFilter;
use synthie::params::FilterMode;

/// Fuzz input for one `SvFilter::process` call.
#[derive(Clone, Copy, Debug, Arbitrary)]
struct FuzzInput {
    /// Input sample value (arbitrary — we test all float ranges).
    input: f32,
    /// Cutoff frequency in Hz.  Internal clamping handles out-of-range values.
    cutoff: f32,
    /// Resonance (0.0 – 0.999 expected; fully exercising the clamp path).
    resonance: f32,
    /// Drive (0.0 – 1.0 expected).
    drive: f32,
    /// Sample rate in Hz (positive non-zero values make sense).
    sample_rate: f32,
    /// Filter mode index (0 → LP, 1 → BP, 2 → HP; treated modulo 3).
    mode_idx: u8,
}

/// All valid `FilterMode` variants in index order.
const MODES: [FilterMode; 3] = [
    FilterMode::LowPass,
    FilterMode::BandPass,
    FilterMode::HighPass,
];

fuzz_target!(|fi: FuzzInput| {
    // Skip inputs with non-finite floats: library pre-condition is finite input.
    // These are valid edges for a real caller, but the filter contract requires
    // callers to supply finite values; our fuzz postcondition is output finiteness.
    if !fi.input.is_finite()
        || !fi.cutoff.is_finite()
        || !fi.resonance.is_finite()
        || !fi.drive.is_finite()
        || !fi.sample_rate.is_finite()
        // Require a physically plausible (non-subnormal) sample rate.
        // sr < 1.0 Hz is nonsensical for audio and triggers overflow paths
        // in the bilinear warp coefficient that are outside the filter's
        // intended operating envelope.
        || fi.sample_rate < 1.0
    {
        return;
    }

    let mode = MODES[(fi.mode_idx as usize) % MODES.len()];

    let mut filter = SvFilter::default();

    // Run a short burst of samples so accumulated integrator state is exercised.
    for _ in 0..16 {
        let out = filter.process(
            fi.input,
            mode,
            fi.cutoff,
            fi.resonance,
            fi.drive,
            fi.sample_rate,
        );

        // Core invariant: output must always be finite.
        assert!(
            out.is_finite(),
            "SvFilter produced non-finite output {out} \
             (input={}, cutoff={}, res={}, drive={}, sr={}, mode={mode:?})",
            fi.input,
            fi.cutoff,
            fi.resonance,
            fi.drive,
            fi.sample_rate,
        );
    }
});
