---
title: WebAssembly and browser builds
applyTo: "crates/synthie-wasm/**,crates/synth-tui/src/midi/web.rs,crates/synth-tui/src/web.rs,crates/synthie-tracker/src/web.rs,crates/synthie-ui/src/web.rs,crates/*/index.html,web/**,.github/workflows/pages.yml"
summary: npm package API and types, AudioWorklet constraints, browser builds for the TUIs.
---

# WebAssembly and browser builds

- `crates/synthie-wasm` is the npm package `@sunsided/synthie`. Changes to its exported API
  update `npm/client.d.ts`, the package README and the Node tests in `test/`
  (`task test:npm` type-checks the declarations against the built package).
- Code running in the AudioWorklet (`npm/worklet.js`, the Rust it calls) allocates nothing
  per render quantum and never awaits.
- Browser builds of `synth-tui` and `synthie-tracker` (ratzilla, trunk) are built in release
  mode only; debug DSP is too slow for real-time audio in wasm.
- Native-only code (cpal device setup, midir, filesystem presets) is behind
  `cfg(not(target_arch = "wasm32"))` or a feature, and the `wasm` CI job (`task check:wasm`)
  keeps the wasm32 build clippy-clean.
- Browser APIs that may be missing (Web MIDI in Safari and Firefox, audio before a user
  gesture) degrade gracefully: the app keeps working without them.
- JS closures handed to the browser for the page's lifetime are `forget()`-ed deliberately
  and say so in a comment; anything shorter-lived is kept and dropped.
