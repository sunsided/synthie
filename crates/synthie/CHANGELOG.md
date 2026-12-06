# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.11.0](https://github.com/sunsided/synthie/compare/v0.10.1...v0.11.0) - 2026-12-06

### Added

- Add the workspace lint table, clippy and rustfmt configuration, and MSRV
- Add fuzz target and property tests for the MIDI parser
- Add license texts and REUSE annotations

### Changed

- Keep the timing of MIDI input in the terminal synth
- Stop the arpeggiator when it is switched off
- Pick arp notes only from the held ones
- Move the held arp notes from ArpParams into Arpeggiator
- Share one LFSR type across noise, S&H and the arpeggiator
- Keep held arp notes when a patch is loaded
- Document and lint-clean synthie's audio modules
- Document and lint-clean synthie's core modules
- Document and lint-clean synthie's examples, benches and tests
- Render mermaid diagrams on docs.rs and doctest the synthie README
- *(synthie)* parse live MIDI messages
- *(voice)* keep the cast allowance on the test helper that casts
- *(synth-tui)* velocity-sensitive pads and mod-wheel vibrato
- *(synth-tui)* play from MIDI controllers

### Removed

- Remove a stale lockfile and unneeded .gitkeep files
