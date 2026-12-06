# synthie

[![crates.io](https://img.shields.io/crates/v/synthie.svg)](https://crates.io/crates/synthie)
[![docs.rs](https://docs.rs/synthie/badge.svg)](https://docs.rs/synthie)
[![npm](https://img.shields.io/npm/v/@sunsided/synthie.svg)](https://www.npmjs.com/package/@sunsided/synthie)
[![Live demo](https://img.shields.io/badge/demo-sunsided.github.io%2Fsynthie-ff2eaa.svg)](https://sunsided.github.io/synthie/)
[![CI](https://github.com/sunsided/synthie/actions/workflows/ci.yml/badge.svg)](https://github.com/sunsided/synthie/actions/workflows/ci.yml)
[![Fuzz](https://github.com/sunsided/synthie/actions/workflows/fuzz-check.yml/badge.svg)](https://github.com/sunsided/synthie/actions/workflows/fuzz-check.yml)

A polyphonic DSP engine library for Rust. Ships with a terminal synthesizer as its primary demo.

**Try it in the browser:** [sunsided.github.io/synthie](https://sunsided.github.io/synthie/). Both terminal front-ends, the synth and the tracker, are compiled to WebAssembly and run there unchanged.

## Workspace

| Crate | Type | Description |
|---|---|---|
| [`synthie`](https://github.com/sunsided/synthie/tree/main/crates/synthie/) | library | DSP engine: oscillators, envelopes, filter, LFO, reverb, preset system |
| [`synth-tui`](https://github.com/sunsided/synthie/tree/main/crates/synth-tui/) | binary | Terminal synthesizer — interactive demo of the engine |
| [`synthie-tracker`](https://github.com/sunsided/synthie/tree/main/crates/synthie-tracker/) | binary | **Step-sequencer tracker TUI** — 4-channel pattern editor with drum track |
| [`synthie-ui`](https://github.com/sunsided/synthie/tree/main/crates/synthie-ui/) | library | Shared neon look for both TUIs — palette, panels, meters, piano strip, scope |
| [`synthie-wasm`](https://github.com/sunsided/synthie/tree/main/crates/synthie-wasm/) | npm package | WebAssembly bindings, published as [`@sunsided/synthie`](https://github.com/sunsided/synthie/blob/main/crates/synthie-wasm/npm/README.md) for browsers (AudioWorklet) and Node.js |

## Library

### Features

- **Five waveforms:** Pulse, Sawtooth, Triangle, Noise, Pulse+Saw
- **ADSR amplitude envelope** with optional reverse (swell/duck) mode
- **State-variable filter** — Low-pass, Band-pass, and High-pass modes with cutoff, resonance, and pre-filter drive
- **LFO** with selectable targets: pitch (vibrato), pulse width, filter cutoff, or volume (tremolo)
- **Reverb FX** with room size and high-frequency damping controls
- **Sound-effect modulation:** pitch slide with acceleration and a cutoff frequency, one-shot pitch jump, pulse-width sweep, and repeat
- **Sound-effect generators** (pickup, laser, explosion, power-up, hit, jump, blip) plus randomize and mutate, in `synthie::sfx`
- **Offline rendering and WAV export** in `synthie::render` (`Ctrl+E` in the TUI)
- **Global controls:** master volume and portamento (glide) time
- **Preset system** with built-in SID-style patches (typed as `Preset`) and save/load support
- **Optional `serde` support** for patch serialisation (enabled by default)

### Quick Start

Add as a path or git dependency, then:

```rust
use synthie::prelude::*; // SynthParams, Preset, AudioEvent, MidiNote, setup_audio, …

fn main() -> anyhow::Result<()> {
    let (_stream, tx, _rx) = setup_audio()?;

    // Load a built-in preset on channel 0
    tx.send(AudioEvent::LoadPatch(Box::new(Preset::C64Bass.params())))?;

    // Play middle C on channel 0
    tx.send(AudioEvent::NoteOn(MidiNote(60)))?;
    std::thread::sleep(std::time::Duration::from_secs(1));
    tx.send(AudioEvent::NoteOff(MidiNote(60)))?;
    Ok(())
}
```

### Examples

Run any example with `cargo run -p synth --example <name> --release`.

| Example | Description |
|---|---|
| `tune` | Multi-channel chords, melody, and drums — general engine showcase |
| `drums` | Rock beat on the drum machine: kick, snare, hats, crash, tom fill and claps |
| `pattern` | Short chiptune song in the tracker-style pattern notation (`synthie::pattern`) |
| `power_chords` | A power-chord riff played from a single lane with chord cells (`E2+B2+E3`, `E2^07c!`) |
| `rock` | A rock riff on the Drive Guitar, Rock Lead and Tri Bass presets: power chords, lead, bass and drums |
| `kira` | A sequenced loop played as a kira sound, with live hits, volume fades, pause and stop (needs `--features kira`) |
| `lazy_jones` | Lazy Jones (David Whittaker, 1984) — the C64 hook that became Kernkraft 400; the same song the tracker opens with (`task example`) |
| `kernkraft` | Kernkraft 400 (Zombie Nation, 1999) — the whole song in pattern notation: hook, breakdown, builds, six lanes plus drums |

## Synthie Tracker

A step sequencer with up to 128 steps (eight bars of 16ths), 4 independent synth channels and a drum track (kick, snare, closed/open hi-hat, crash, three toms, clap), powered by the same `synthie` DSP engine. Notes sustain until the next note or a note-off (`===`) on the same track.

It starts with the Lazy Jones / Kernkraft 400 hook loaded: the line's melody and bass split across two tracks, the off-beat sub-bass on the second pass, and four-on-the-floor drums. It is the same song as `synthie::songs::lazy_jones` and the `lazy_jones` example (`task example`). Press `Space` to play.

![Tracker screenshot](https://raw.githubusercontent.com/sunsided/synthie/main/docs/screenshot-tracker.png)

```sh
task tracker          # or: cargo run -p synthie-tracker --release
task tracker:web      # browser build with live reload (needs trunk)
```

For testing against real music, pass a 4-channel ProTracker module: `cargo run -p synthie-tracker --release -- song.mod [order-position]`. Its notes are imported onto the four synth tracks (up to 128 rows, from the given order position), drum samples go to the drum track, and each track gets a bass, pad or lead preset matching what it plays. Samples, volumes and most effects are dropped, so it only approximates the original; `F2` plays the original module with its samples for A/B comparison. Terminal build only, behind the default `mod-import` feature (`--no-default-features` drops it and its `xmrs` dependencies).

### Controls

| Key | Action |
|---|---|
| `Space` | Play / Stop |
| `F2` | Play / Stop the loaded MOD's original sound (terminal build) |
| `Esc` | Stop playback, silence all voices, then ask whether to quit (in the browser: stop only) |
| `:q` `Enter` | Quit right away (also `:wq`, `:x`) |
| `↑` / `↓` / `←` / `→` | Move cursor |
| `Tab` / `Shift+Tab` | Next / previous preset on current track |
| `Z`–`M`, `Q`–`U` | Enter note (lower / upper octave row, same layout as synth-tui) |
| `1` / `` ` `` | Note off (`===`) |
| `Del` / `Bksp` | Clear step |
| `k` `s` `h` `o` `c` `x` | Toggle kick / snare / closed hi-hat / open hi-hat / crash / clap (drum track) |
| `1` / `2` / `3` | Toggle low / mid / high tom (drum track) |
| `+` / `-` | BPM up / down |
| `[` / `]` | Octave down / up |
| `PgUp` / `PgDn` | Extend / shorten pattern |

The key hints in the footer are clickable, in the terminal and in the browser: a click does what the key does, and on a two-key cap such as `↑↓` it presses the key you click. The quit dialog's `Y` / `N` buttons are clickable too.
| `F1` | Toggle key-reference overlay |
| `Ctrl+C` / `Ctrl+Q` / `F12` | Quit |

> **Terminal compatibility:** Note-off on note entry requires keyboard enhancement support (kitty protocol, WezTerm). In terminals without it, each note entry is still correctly gated per step.

## TUI Demo (synth-tui)

![synth-tui screenshot](https://raw.githubusercontent.com/sunsided/synthie/main/docs/screenshot.png)

### Build and Run

```sh
cargo run -p synth-tui --release
task synth:web        # browser build with live reload (needs trunk)
```

Or build first, then run directly:

```sh
cargo build --release
./target/release/synth-tui
```

> **Note:** The synthesizer runs in the terminal's alternate screen with raw mode enabled. Your normal terminal session is fully restored on exit.

### Controls

#### Piano Keyboard

The keyboard is split into two chromatic octave rows. The lower row plays octave **N**; the upper row plays octave **N+1**.

| Lower row key | `Z` | `S` | `X` | `D` | `C` | `V` | `G` | `B` | `H` | `N` | `J` | `M` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Note | C | C# | D | D# | E | F | F# | G | G# | A | A# | B |

| Upper row key | `Q` | `2` | `W` | `3` | `E` | `R` | `5` | `T` | `6` | `Y` | `7` | `U` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Note | C | C# | D | D# | E | F | F# | G | G# | A | A# | B |

> **Terminal compatibility:** Note-off (key release) events require keyboard enhancement support (e.g. kitty protocol or WezTerm). In terminals that do not report key release, a note will sustain until another key is pressed.

#### MIDI Keyboard

The TUI plays from MIDI controllers (feature `midi`, on by default). The terminal build connects every MIDI input port found at startup. The browser build uses Web MIDI: it asks for permission, connects every input and picks up ports plugged in later. Chrome and Edge support it; Firefox needs a site permission add-on; Safari has no Web MIDI. Notes only sound once a key press has started the audio. The connected ports are listed in the status bar. Build without MIDI via `cargo build -p synth-tui --no-default-features`.

- **Keys** on any channel but 10 play the current patch; velocity is ignored. Notes off the piano strip shift the keyboard octave so the strip shows them.
- **Sustain pedal** (CC 64) holds released notes until it comes up.
- **Pitch bend** bends every note by up to 2 semitones; the **mod wheel** (CC 1) adds vibrato, up to ±1 semitone at 5.5 Hz. On the MPK mini Play the joystick sends both. While no note sounds, the stick navigates instead: flick it all the way left or right for the previous or next section, up or down for the next row (in the preset list: load the next preset). Up and down send the same MIDI, so rows only step one way, wrapping around. Let it back to the centre before the next flick.
- **Drum pads** on channel 10 play the drum kit by position, as loud as they are hit: from note 36 up, kick, snare, closed hat, open hat, crash, low, mid and high tom, then clap, wrapping around. The MPK mini's pad bank A (36–43) holds the whole kit but the clap.
- **Knobs 1–4** (CC 70–73, MPK mini bank A) set the focused parameter and the ones below it, across their whole range. Once turned, each knob's number marks its row.
- **Knobs 5–8** (CC 74–77, MPK mini bank B) pick the preset, the OSC waveform, the filter cutoff and the volume.

The MPK mini Play's sound selector, volume knob and joystick button only drive its built-in sounds and send no MIDI; use knob 8 (bank B) for the synth's volume. Its arpeggiator sends plain notes, so it plays the synth too.

#### Navigation

| Key | Action |
|---|---|
| `Tab` | Next parameter section |
| `Shift+Tab` | Previous parameter section |
| `P` | Jump to the preset list, press again to return |
| `←` / `→` | Select previous / next parameter within the section |
| `↑` / `↓` | Increase / decrease the selected parameter value (move up / down in the preset list) |
| `Enter` | Load the selected preset (in the Presets section) |
| `1` – `8` | Quick-load preset slot 1–8 (in the Presets section) |

#### Utility

| Key | Action |
|---|---|
| `F1` | Toggle help overlay |
| `Esc` | Panic — silence all active notes immediately, then ask whether to quit |
| `:q` `Enter` | Quit right away (also `:wq`, `:x`) |
| `Ctrl+S` | Save current parameters as a new user patch |
| `Ctrl+C` / `Ctrl+Q` | Quit |
| `F12` | Quit |

#### Octave and Volume

| Key | Action |
|---|---|
| `[` or `,` | Octave down |
| `]` or `.` | Octave up |
| `+` or `=` | Volume up |
| `-` or `_` | Volume down |

## Development

### Browser builds

Both front-ends also build for `wasm32-unknown-unknown`: [Ratzilla](https://github.com/ratatui/ratzilla) renders the ratatui UI into a WebGL2 canvas and cpal plays through Web Audio. You need [trunk](https://trunkrs.dev/) (`cargo install trunk --locked`) and the target (`rustup target add wasm32-unknown-unknown`).

```sh
task synth:web        # serve one app with live reload (also: task tracker:web)
task build:web        # landing page + both apps into target/site, as deployed to Pages
task serve:web        # build the site and serve it on http://127.0.0.1:8000
```

The browser builds are always release builds: debug-built DSP is too slow for real-time audio in wasm. The `Deploy Pages` workflow publishes `target/site` on every push to `main`.

### npm package

`crates/synthie-wasm` wraps the engine for JavaScript; see its [package README](https://github.com/sunsided/synthie/blob/main/crates/synthie-wasm/npm/README.md) for usage. `task build:npm` (needs [wasm-pack](https://rustwasm.github.io/wasm-pack/)) builds it into `target/npm`, with one build for browsers and one for Node.js behind conditional exports. Pushing a version tag (`v1.2.3`, or `v1.2.3-rc.1` for a prerelease) runs the `Release` workflow: CI, a GitHub release with the package attached, and publishing to npmjs.com (trusted publishing) and GitHub Packages. The tag must match the workspace version in `Cargo.toml`.

### Pre-commit hooks

This repository uses [`prek`](https://github.com/j178/prek) (a Rust-native pre-commit manager) to enforce hygiene checks before each commit.

**One-time setup:**

```sh
cargo install prek
prek install
```

| Hook | Command | Trigger |
|---|---|---|
| `fmt-check` | `cargo fmt --all -- --check` | Any `.rs` change |
| `clippy` | `cargo clippy --all-targets -- -D warnings` | Any `.rs` or `Cargo.toml` change |
| `fuzz-build` | `task fuzz:build` | Any `.rs`, `Cargo.toml`, or `Cargo.lock` change |

The `fuzz-build` hook requires `cargo-fuzz` and the nightly toolchain (see [Fuzzing](#fuzzing) below).

Run all hooks manually without committing:

```sh
prek run --all-files
```

### Benchmarks

`crates/synthie/benches/audio.rs` measures the audio path the way a game uses it: one block in typical situations (idle, one note, all 16 voices, with and without FX, drums), callback sizes from 64 to 2048 frames, every built-in preset, a sequenced song, and offline sound-effect rendering. Throughput is in frames, so `elem/s ÷ 48 000` is the real-time factor.

```bash
task bench                                         # all benches; criterion flags after --
cargo bench -p synthie -- --save-baseline main     # before a change
cargo bench -p synthie -- --baseline main          # after it: compare
```

`crates/synthie/tests/realtime_alloc.rs` checks that rendering, sequencing and live events never allocate or free memory on the audio thread.

### Fuzzing

The DSP core (`SvFilter`, `Oscillator`), patch and pattern parsing, `SynthParams` serialisation and the MIDI parser are covered by
[`cargo-fuzz`](https://github.com/rust-fuzz/cargo-fuzz) harnesses in `crates/synthie/fuzz/fuzz_targets/`, a separate cargo workspace with its own tasks under `fuzz:`.

**One-time setup:**

```sh
cargo install cargo-fuzz
rustup toolchain install nightly
```

**List, build and run targets:**

```sh
task fuzz:list                                     # all targets
task fuzz:build                                    # compile check, as in CI
task fuzz:run TARGET=fuzz_filter_stability         # run one target with AddressSanitizer
task fuzz:run TARGET=fuzz_midi_parse -- -max_total_time=60
task fuzz:smoke                                    # every target for MAX_TIME seconds (default 10)
```

Flags after `--` go to libFuzzer.

**Harness summary:**

| Target | What it tests | Invariant |
|---|---|---|
| `fuzz_filter_stability` | `SvFilter::process` across all modes/params | Output always finite |
| `fuzz_osc_safety` | `Oscillator::next_sample` for all waveforms | Output always finite |
| `fuzz_params_serde` | `SynthParams` JSON deserialise + round-trip | No panic; round-trip consistent |
| `fuzz_midi_parse` | `MidiMessage::parse` on raw MIDI bytes | No panic; values in range; re-encoded message parses back equal |

## License

Licensed under the [European Union Public Licence v1.2](https://github.com/sunsided/synthie/blob/main/LICENSE-EUPL-1.2) (`EUPL-1.2`).

The example programs in `crates/synthie/examples` are public domain ([CC0-1.0](https://github.com/sunsided/synthie/blob/main/LICENSES/CC0-1.0.txt)): copy them into anything, no attribution needed.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work by you shall be licensed as above, without any additional terms or conditions.
