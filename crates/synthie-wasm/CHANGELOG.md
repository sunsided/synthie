# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.11.0](https://github.com/sunsided/synthie/compare/synthie-wasm-v0.10.1...synthie-wasm-v0.11.0) - 2026-12-06

### Added

- Add the workspace lint table, clippy and rustfmt configuration, and MSRV
- Add license texts and REUSE annotations

### Changed

- Move the held arp notes from ArpParams into Arpeggiator
- Reject unknown drum names in the wasm drum() call
- Document and lint-clean the apps, synthie-ui and synthie-wasm
