# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.11.1](https://github.com/sunsided/synthie/compare/synthie-wasm-v0.11.0...synthie-wasm-v0.11.1) - 2026-12-06

### Changed

- Offer the project under EUPL-1.2, MIT or Apache-2.0

## [0.11.0](https://github.com/sunsided/synthie/compare/synthie-wasm-v0.10.1...synthie-wasm-v0.11.0) - 2026-12-06

### Breaking

- `SynthParams` (TypeScript) no longer has `arp.notes` and `arp.count`; they were playing state, not settings. Patches that still carry them load as before.
- `drum()` throws for an unknown drum name (e.g. `"kik"`) instead of doing nothing.
- The crate now declares a minimum supported Rust version: 1.95.

### Added

- License texts and REUSE annotations.

### Fixed

- `loadParams` and `loadPreset` no longer drop the notes the arpeggiator is holding.
- Switching the arpeggiator off (`setParam("arp.enabled", false)`) releases its sounding note and forgets its held keys.
