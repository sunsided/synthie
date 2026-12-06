---
title: Audio engine (DSP and real-time path)
applyTo: "crates/synthie/src/**,crates/synthie/tests/**,crates/synthie/benches/**,crates/synthie/fuzz/**"
summary: No allocation or blocking on the audio thread, finite output, sanitized patches, no_std builds.
---

# Audio engine

- The audio path (`SynthProcessor::process_block`, voices, FX, drums, sequencers) never
  allocates, frees, locks or blocks once running. Buffers are sized at construction.
  `tests/realtime_alloc.rs` checks this; new events or effects get a case there.
- Output is finite and within `[-1, 1]`. New DSP code clamps or sanitizes its parameters so
  NaN or infinity cannot enter feedback paths (filters, delay, reverb, chorus).
- Patches loaded from outside (JSON, presets, the npm API) go through sanitizing before they
  reach a voice. New parameters get a range there and a case in `tests/patch_sanitizing.rs`.
- Parameters have units in their docs (Hz, seconds, semitones, `0.0..=1.0`). Time-based
  effects work at any sample rate, not just 44.1 or 48 kHz.
- The crate builds without `std` (`--no-default-features --features libm`); math goes
  through the `math` shim, not `f32` methods that need `std`.
- Untrusted input parsers (patterns, patches, `midi::MidiMessage::parse`) have a fuzz target
  in `crates/synthie/fuzz` and never panic.
- Performance-sensitive changes to the per-sample loop come with a `task bench` comparison
  in the PR description.
- Sample-accurate events: sequencers report frame offsets; do not quantize events to block
  boundaries.
