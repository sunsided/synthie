# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.11.1](https://github.com/sunsided/synthie/compare/v0.11.0...v0.11.1) - 2026-12-06

### Changed

- Offer the project under EUPL-1.2, MIT or Apache-2.0

## [0.11.0](https://github.com/sunsided/synthie/compare/v0.10.1...v0.11.0) - 2026-12-06

### Breaking

- `AudioEvent` has three new variants, `PitchBend`, `DrumVelocity` and `Vibrato`; exhaustive matches need new arms.
- The arpeggiator's held notes moved from the patch into the arpeggiator: `ArpParams` loses `notes` and `count`, `Arpeggiator::notes()` returns them, and `add_note`, `remove_note`, `set_notes` and `panic` no longer take the params. Patch JSON that still has `arp.notes` / `arp.count` loads as before; the fields are ignored.
- The `setup_audio*` functions return the new `engine::EventSender` instead of crossbeam's `Sender<AudioEvent>`. Code that only calls `send` or `try_send` compiles unchanged.
- The crate now declares a minimum supported Rust version: 1.95.

### Added

- `synthie::midi` reads raw MIDI messages (note on/off, control change, pitch bend) into `MidiMessage`, with a fuzz target and property tests.
- Pitch bend, vibrato and velocity-sensitive drum hits through `AudioEvent::PitchBend`, `AudioEvent::Vibrato` and `AudioEvent::DrumVelocity`.
- `EventSender::try_send_at` sends an event with the time it happened; the cpal engine plays it at the matching frame of the next buffer, so fast MIDI runs keep their rhythm and short notes no longer vanish.
- Mermaid diagrams render on docs.rs; the README examples are doctested.
- License texts and REUSE annotations; the examples are CC0.

### Fixed

- Loading a patch no longer drops the notes the arpeggiator is holding, so editing a sound while holding a chord keeps the arp running.
- Switching the arpeggiator off releases its sounding note and forgets its held keys, so stale notes no longer play when it is switched back on.
- The arpeggiator only picks from the notes actually held.
